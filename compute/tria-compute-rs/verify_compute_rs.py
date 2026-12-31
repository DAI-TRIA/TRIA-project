#!/usr/bin/env python3
"""Independent parity & contract verifier for TRIA Compute RS v0.3.2.

Usage:
    python3 verify_compute_rs.py ./tria_compute
"""
import base64
import hashlib
import json
import struct
import xml.etree.ElementTree as ET
import zlib
import math
import subprocess
import sys
import tempfile
from pathlib import Path
from datetime import date, timedelta
from fractions import Fraction


def run_cli(bin_path, args, stdin_data=None):
    p = subprocess.run(
        [bin_path] + args,
        input=stdin_data,
        text=True,
        capture_output=True,
        timeout=30,
    )
    return p.returncode, p.stdout.strip(), p.stderr.strip()


def run_op(bin_path, op, payload):
    rc, out, err = run_cli(bin_path, ["run", op, "--json", json.dumps(payload)])
    if rc != 0:
        raise AssertionError(f"op {op} failed (rc={rc}): stderr={err}")
    return json.loads(out)


def expect_fail(bin_path, op, payload, must_contain):
    rc, out, err = run_cli(bin_path, ["run", op, "--json", json.dumps(payload)])
    assert rc != 0, f"expected failure for {op} {payload}, got rc=0 out={out}"
    assert must_contain in err, f"expected '{must_contain}' in stderr, got: {err}"



def verify_png_bytes(data: bytes, expected_w: int, expected_h: int):
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "bad PNG signature"
    pos = 8
    idat = bytearray()
    ihdr_seen = False
    iend_seen = False
    while pos < len(data):
        length = struct.unpack(">I", data[pos:pos+4])[0]
        ctype = data[pos+4:pos+8]
        cdata = data[pos+8:pos+8+length]
        crc_got = struct.unpack(">I", data[pos+8+length:pos+12+length])[0]
        crc_exp = zlib.crc32(ctype + cdata) & 0xFFFFFFFF
        assert crc_got == crc_exp, f"CRC mismatch in chunk {ctype}: {crc_got:#x} != {crc_exp:#x}"
        if ctype == b"IHDR":
            w, h, bd, ct = struct.unpack(">IIBB", cdata[:10])
            assert (w, h, bd, ct) == (expected_w, expected_h, 8, 6), (w, h, bd, ct)
            ihdr_seen = True
        elif ctype == b"IDAT":
            idat.extend(cdata)
        elif ctype == b"IEND":
            iend_seen = True
        pos += 12 + length
    assert ihdr_seen and iend_seen
    raw = zlib.decompress(bytes(idat))
    assert len(raw) == (1 + expected_w * 4) * expected_h, f"bad raw scanlines len {len(raw)}"

def main():
    if len(sys.argv) < 2:
        print("Usage: python3 verify_compute_rs.py <path_to_tria_compute>")
        sys.exit(1)
    bin_path = sys.argv[1]

    # 1. Self-test
    rc, out, err = run_cli(bin_path, ["--self-test"])
    assert rc == 0, f"--self-test failed: {err}"
    st = json.loads(out)
    assert st["status"] == "PASS" and st["ops_count"] == 39, st
    assert st["skill_entries"] == 59 and st["skill_macros"] == 12, st

    # 2. Catalog list & schema
    rc, out, err = run_cli(bin_path, ["list"])
    assert rc == 0, err
    lst = json.loads(out)
    assert lst["count"] == 39 and len(lst["ops"]) == 39
    for item in lst["ops"]:
        rc2, out2, err2 = run_cli(bin_path, ["schema", item["name"]])
        assert rc2 == 0, f"schema failed for {item['name']}: {err2}"
        sc = json.loads(out2)
        assert sc["name"] == item["name"]

    # 3. Exact rational & expr
    r = run_op(bin_path, "calc.expr_exact", {"expr": "(1/3 + 2/7) * (5/11)^2 - 1", "digits": 25})
    expected = (Fraction(1, 3) + Fraction(2, 7)) * (Fraction(5, 11) ** 2) - 1
    assert r["exact"] == f"{expected.numerator}/{expected.denominator}", (r, expected)

    r = run_op(bin_path, "calc.expr_float", {"expr": "sin(pi/6) + cos(pi/3) + log10(1000)"})
    assert abs(r["value"] - 4.0) < 1e-12, r

    r = run_op(bin_path, "calc.rat_arith", {"a": "123456789012345678901234567890/7", "op": "+", "b": "1/14"})
    exp_big = Fraction(123456789012345678901234567890, 7) + Fraction(1, 14)
    assert r["exact"] == f"{exp_big.numerator}/{exp_big.denominator}", (r, exp_big)

    r = run_op(bin_path, "calc.rat_decimal", {"value": "1/7", "digits": 18})
    assert r["decimal"] == "0.142857142857142857", r

    # 4. Interval & tolerance
    r = run_op(bin_path, "calc.interval_arith", {"a": [1.0, 2.0], "op": "*", "b": [-3.0, 4.0]})
    assert r["lo"] <= -6.0 and r["hi"] >= 8.0 and r["contains_zero"] is True, r
    expect_fail(bin_path, "calc.interval_arith", {"a": [1.0, 2.0], "op": "/", "b": [-0.5, 0.5]}, "ZERO_CROSSING")

    r = run_op(bin_path, "calc.tolerance_eval", {"center": 1000.0, "pct_tol": 5.0})
    assert r["lo"] <= 950.0 and r["hi"] >= 1050.0 and r["bound_kind"] == "ENCLOSED", r

    # 5. Units
    r = run_op(bin_path, "calc.unit_convert", {"value": 100.0, "from": "C", "to": "F"})
    assert abs(r["value"] - 212.0) < 1e-12, r
    r = run_op(bin_path, "calc.unit_convert", {"value": 1.0, "from": "GiB", "to": "MiB"})
    assert abs(r["value"] - 1024.0) < 1e-12, r
    expect_fail(bin_path, "calc.unit_convert", {"value": 1.0, "from": "V", "to": "kg"}, "DIM_MISMATCH")

    # 6. N6 universal ternary element
    r = run_op(bin_path, "calc.n6_eval", {"w": [1, 0, 0, 0], "a": 0, "b": 0})
    assert r["output"] == 1, r
    r = run_op(bin_path, "calc.n6_truth_table", {"w": [0, 1, 0, 0]})
    assert len(r["table"]) == 9 and r["table"][0]["y"] == 0 and r["table"][2]["y"] == -1, r
    r = run_op(bin_path, "calc.n6_complete_bases", {})
    assert r["complete_basis_count"] == 16 and len(r["bases"]) == 16, r
    # 2-gate strict greater-than witness from P01/06: u = F_{(-1,0,0,1)}(a,b), G = F_{(-1,-1,1,0)}(b,u)
    for a in (-1, 0, 1):
        for b in (-1, 0, 1):
            r = run_op(
                bin_path,
                "calc.n6_circuit",
                {
                    "inputs": [a, b],
                    "gates": [
                        {"w": [-1, 0, 0, 1], "in0": 0, "in1": 1},
                        {"w": [-1, -1, 1, 0], "in0": 1, "in1": 2},
                    ],
                },
            )
            assert r["output"] == (1 if a > b else -1), (a, b, r)

    # 7. Number theory & combinatorics
    r = run_op(bin_path, "calc.gcd_lcm", {"a": "48", "b": "180"})
    assert r["gcd"] == "12" and r["lcm"] == "720", r
    r = run_op(bin_path, "calc.prime_factors", {"n": 360})
    assert r["factors"] == [{"exp": 3, "prime": 2}, {"exp": 2, "prime": 3}, {"exp": 1, "prime": 5}], r
    assert run_op(bin_path, "calc.is_prime", {"n": 104729})["is_prime"] is True
    assert run_op(bin_path, "calc.is_prime", {"n": 104730})["is_prime"] is False
    assert run_op(bin_path, "calc.mod_pow", {"base": 2, "exp": 100, "mod": 1000000007})["result"] == pow(2, 100, 1000000007)
    r = run_op(bin_path, "calc.comb_perm", {"n": 52, "k": 5})
    assert r["nCr"] == str(math.comb(52, 5)) and r["nPr"] == str(math.perm(52, 5)), r
    assert run_op(bin_path, "calc.factorial", {"n": 100})["value"] == str(math.factorial(100))

    # 8. Exact Linear Algebra
    r = run_op(bin_path, "calc.mat_mul_exact", {"a": [["1/2", "1"], ["0", "2"]], "b": [["2", "0"], ["1/3", "3"]]})
    assert r["matrix"] == [["4/3", "3"], ["2/3", "6"]], r
    r = run_op(bin_path, "calc.mat_det_exact", {"m": [[1, 2, 3], [0, 4, 5], [1, 0, 6]]})
    assert r["exact"] == "22", r
    r = run_op(bin_path, "calc.mat_solve_exact", {"a": [[2, 1], [1, 3]], "b": [5, 7]})
    assert r["x_exact"] == ["8/5", "9/5"], r
    expect_fail(bin_path, "calc.mat_solve_exact", {"a": [[1, 2], [2, 4]], "b": [3, 6]}, "SINGULAR_MATRIX")

    # 9. Statistics
    r = run_op(bin_path, "calc.stats_summary", {"values": [2, 4, 4, 4, 5, 5, 7, 9]})
    assert abs(r["mean"] - 5.0) < 1e-12 and abs(r["var_pop"] - 4.0) < 1e-12 and abs(r["stdev_pop"] - 2.0) < 1e-12, r
    r = run_op(bin_path, "calc.linear_regression", {"x": [1, 2, 3, 4], "y": [3, 5, 7, 9]})
    assert abs(r["slope"] - 2.0) < 1e-12 and abs(r["intercept"] - 1.0) < 1e-12 and abs(r["r2"] - 1.0) < 1e-12, r

    # 10. Circuits
    r = run_op(bin_path, "calc.ohm_power", {"v": 12.0, "r": 1000.0})
    assert abs(r["i"] - 0.012) < 1e-12 and abs(r["p"] - 0.144) < 1e-12, r
    r = run_op(bin_path, "calc.resistors_parallel", {"r": ["1000", "2000", "2000"]})
    assert r["exact"] == "500", r
    r = run_op(bin_path, "calc.voltage_divider", {"vin": "12", "r1": "10000", "r2": "5000"})
    assert r["vout_exact"] == "4" and r["ratio_exact"] == "1/3", r
    r = run_op(bin_path, "calc.rc_filter", {"r": 10000.0, "c": 1e-8, "f": 1000.0})
    fc_exp = 1.0 / (2.0 * math.pi * 10000.0 * 1e-8)
    assert abs(r["fc_hz"] - fc_exp) < 1e-9, r
    r = run_op(bin_path, "calc.db_convert", {"mode": "amp_to_db", "value": 10.0})
    assert abs(r["result"] - 20.0) < 1e-12, r
    r = run_op(bin_path, "calc.triode_gain", {"mu": "100", "rp": "62500", "rl": "50000", "rk": "1500"})
    assert r["exact"] == "-625/33", r

    # 11. Calendar
    r = run_op(bin_path, "calc.date_diff", {"from": "2024-02-28", "to": "2024-03-01"})
    assert r["days"] == (date(2024, 3, 1) - date(2024, 2, 28)).days, r
    r = run_op(bin_path, "calc.date_add", {"date": "2026-12-30", "days": 45})
    assert r["date"] == (date(2026, 12, 30) + timedelta(days=45)).isoformat(), r

    # 12. Deterministic Rendering (PNG / SVG / N6 Schematic)
    r = run_op(bin_path, "draw.canvas_png", {
        "width": 120, "height": 80, "bg": "#ffffff",
        "shapes": [
            {"type": "rect", "x": 10, "y": 10, "w": 40, "h": 30, "color": "#2563eb", "fill": True},
            {"type": "circle", "cx": 80, "cy": 40, "r": 18, "color": "orange", "fill": False},
            {"type": "line", "x0": 0, "y0": 0, "x1": 119, "y1": 79, "color": "red", "thickness": 2},
            {"type": "gradient", "mode": "linear", "stops": [{"offset": 0.0, "color": "#dbeafe"}, {"offset": 1.0, "color": "#fef3c7"}]},
            {"type": "ellipse", "cx": 60, "cy": 40, "rx": 36, "ry": 22, "color": "#2563eb", "alpha": 0.65, "fill": True},
            {"type": "polygon", "points": [[20, 65], [60, 15], [100, 65]], "fill": True, "gradient": {"type": "radial", "cx": 60, "cy": 48, "r": 40, "stops": [{"offset": 0.0, "color": "#f97316"}, {"offset": 1.0, "color": "#dc2626"}]}, "alpha": 0.75},
            {"type": "bezier", "points": [[10, 70], [40, 5], [80, 5], [110, 70]], "color": "#111827", "thickness": 2, "segments": 40},
            {"type": "bezier", "points": [[30, 50], [60, 10], [90, 50]], "closed": True, "fill": True, "color": "#16a34a", "alpha": 0.5},
            {"type": "text", "x": 8, "y": 56, "text": "TRIA 0.2.1", "color": "black", "scale": 2},
        ],
    })
    assert r["mime_type"] == "image/png" and r["width"] == 120 and r["height"] == 80
    verify_png_bytes(base64.b64decode(r["png_base64"]), 120, 80)

    r = run_op(bin_path, "draw.plot_svg", {"expr": "sin(x)", "x_min": -3.14, "x_max": 3.14, "title": "Sine"})
    assert r["mime_type"] == "image/svg+xml"
    root_el = ET.fromstring(r["svg"])
    assert root_el.tag.endswith("svg")

    r = run_op(bin_path, "draw.plot_png", {"expr": "cos(x)", "x_min": 0.0, "x_max": 6.28, "width": 320, "height": 200})
    assert r["mime_type"] == "image/png"
    verify_png_bytes(base64.b64decode(r["png_base64"]), 320, 200)

    r = run_op(bin_path, "draw.n6_circuit_svg", {
        "inputs": [1, -1],
        "gates": [{"w": [-1, 0, 0, 1], "in0": 0, "in1": 1}],
    })
    assert r["mime_type"] == "image/svg+xml" and r["output"] in (-1, 0, 1)
    n6_el = ET.fromstring(r["svg"])
    assert n6_el.tag.endswith("svg")

    # 13. MCP stdio JSON-RPC 2.0 round-trip (text tool + native image tool)
    mcp_in = "\n".join([
        json.dumps({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}),
        json.dumps({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
        json.dumps({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {"name": "calc.triode_gain", "arguments": {"mu": "100", "rp": "62500", "rl": "50000", "rk": "1500"}},
        }),
        json.dumps({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {"name": "draw.plot_png", "arguments": {"expr": "sin(x)", "x_min": -3.14, "x_max": 3.14, "width": 240, "height": 160}},
        }),
        json.dumps({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": {"name": "skill.search", "arguments": {"query": "n6 回路", "limit": 5}},
        }),
        json.dumps({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {"name": "skill.expand", "arguments": {"name": "macro.n6_full_audit"}},
        }),
    ]) + "\n"
    rc, out, err = run_cli(bin_path, ["mcp"], stdin_data=mcp_in)
    assert rc == 0, f"mcp failed: {err}"
    lines = [json.loads(x) for x in out.splitlines() if x.strip()]
    assert len(lines) == 6, lines
    assert lines[0]["result"]["serverInfo"]["name"] == "tria-compute-rs"
    assert len(lines[1]["result"]["tools"]) == 42
    call_res = json.loads(lines[2]["result"]["content"][0]["text"])
    assert call_res["exact"] == "-625/33"
    img_block = lines[3]["result"]["content"][0]
    assert img_block["type"] == "image" and img_block["mimeType"] == "image/png"
    verify_png_bytes(base64.b64decode(img_block["data"]), 240, 160)
    skill_found = json.loads(lines[4]["result"]["content"][0]["text"])
    assert skill_found["count"] > 0
    assert any(item["name"] == "calc.n6_circuit" for item in skill_found["results"])
    skill_macro = json.loads(lines[5]["result"]["content"][0]["text"])
    assert skill_macro["name"] == "macro.n6_full_audit"
    assert [step["op"] for step in skill_macro["steps"]] == [
        "calc.n6_truth_table",
        "calc.n6_complete_bases",
        "calc.n6_circuit",
        "draw.n6_circuit_svg",
    ]

    # v0.3.0 audio ops (39/39)
    a_info = run_op(bin_path, "audio.info", {})
    assert a_info["sample_rate_default"] == 44100, "audio.info sr mismatch"
    a_synth = run_op(bin_path, "audio.synth_graph", {
        "duration_s": 0.3, "sample_rate": 16000, "room": "small_club_1932",
        "layers": [{"type": "sine", "freq_hz": 440.0, "gain": 0.7}]
    })
    wav_raw = base64.b64decode(a_synth["wav_base64"])
    assert wav_raw[:4] == b"RIFF" and wav_raw[8:12] == b"WAVE", "invalid WAV header"
    a_an = run_op(bin_path, "audio.analyze", {"wav_base64": a_synth["wav_base64"]})
    assert abs(a_an["f0_estimate_hz"] - 440.0) < 15.0, f"bad F0: {a_an}"
    a_score = run_op(bin_path, "audio.render_score", {
        "sample_rate": 16000, "vinyl_crackle": True,
        "notes": [
            {"inst": "piano", "midi": 60, "start_s": 0.0, "dur_s": 0.25},
            {"inst": "kick", "start_s": 0.0, "dur_s": 0.1}
        ]
    })
    assert a_score["note_count"] == 2 and base64.b64decode(a_score["wav_base64"])[:4] == b"RIFF"
    a_tts = run_op(bin_path, "audio.tts_formant", {
        "text": "トリアです", "voice": "female", "sample_rate": 16000
    })
    assert a_tts["romaji"] == "toriadesu", f"katakana romaji mismatch: {a_tts}"
    assert base64.b64decode(a_tts["wav_base64"])[:4] == b"RIFF"
    a_tts_en = run_op(bin_path, "audio.tts_formant", {"text": "hh ae ow", "lang": "en", "voice": "female", "sample_rate": 16000})
    assert a_tts_en["lang"] == "en" and base64.b64decode(a_tts_en["wav_base64"])[:4] == b"RIFF"

    # Skill ROM files, CLI, exact binary/base64 agreement, deterministic rebuild
    rc, out, err = run_cli(bin_path, ["skill-list"])
    assert rc == 0, err
    skill_list = json.loads(out)
    assert skill_list["count"] == 59, skill_list
    kinds = {}
    for item in skill_list["entries"]:
        kinds[item["kind"]] = kinds.get(item["kind"], 0) + 1
    assert kinds == {"control": 8, "op": 39, "macro": 12}, kinds
    rc, out, err = run_cli(bin_path, ["skill-search", "単位 換算"])
    assert rc == 0, err
    assert json.loads(out)["results"][0]["name"] == "calc.unit_convert"
    rc, out, err = run_cli(bin_path, ["skill-expand", "204"])
    assert rc == 0, err
    assert json.loads(out)["name"] == "macro.n6_full_audit"

    root = Path(__file__).resolve().parent
    for stem in ("skills_rom_rs", "macro_steps_rs"):
        rom_dir = root / "skill-rom"
        encoded = (rom_dir / f"{stem}.bin.b64").read_text(encoding="ascii")
        binary = base64.b64decode(encoded)
        local_binary = rom_dir / f"{stem}.bin"
        if local_binary.exists():
            assert local_binary.read_bytes() == binary, stem
        manifest = json.loads((rom_dir / f"{stem}.manifest.json").read_text(encoding="utf-8"))
        assert hashlib.sha256(binary).hexdigest() == manifest["sha256"], stem
    with tempfile.TemporaryDirectory() as tmp:
        rebuilt = Path(tmp) / "skill-rom"
        proc = subprocess.run(
            [sys.executable, str(root / "tools" / "build_skill_rom.py"), "--out-dir", str(rebuilt)],
            text=True,
            capture_output=True,
            timeout=30,
        )
        assert proc.returncode == 0, proc.stderr
        for name in (
            "skills_rom_rs.bin",
            "skills_rom_rs.bin.b64",
            "skills_rom_rs.manifest.json",
            "macro_steps_rs.bin",
            "macro_steps_rs.bin.b64",
            "macro_steps_rs.manifest.json",
        ):
            expected_path = root / "skill-rom" / name
            if name.endswith(".bin") and not expected_path.exists():
                expected = base64.b64decode(
                    (root / "skill-rom" / f"{name}.b64").read_text(encoding="ascii")
                )
                assert (rebuilt / name).read_bytes() == expected, name
            else:
                assert (rebuilt / name).read_bytes() == expected_path.read_bytes(), name

    print("ALL_PASS: 39/39 ops + Skill ROM 59 entries/12 macros + CLI + MCP image/skill tools + error-guards verified!")


if __name__ == "__main__":
    main()

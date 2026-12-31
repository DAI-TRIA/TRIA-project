#!/usr/bin/env python3
"""Build the TRIA Compute RS Skill ROM.

The ROM is a routing table for the 39 operations implemented by
TRIA Compute RS.  It intentionally contains no operation implementation,
model weight, or copied Skill ROM v1.4r2 entry.

Outputs, written to ../skill-rom by default:
  skills_rom_rs.bin / .bin.b64 / .manifest.json
  macro_steps_rs.bin / .bin.b64 / .manifest.json

Binary layout is compatible in shape with the earlier SROM/MSTP tables:
  SROM: 16-byte header + 24-byte fixed entries
  MSTP: 16-byte header + 8-byte fixed macro-step records
The .b64 files are the exact binary bytes in base64 so the complete ROM can
be stored in a text-only source snapshot.  The Rust binary embeds and
CRC-verifies those bytes; it does not need the files at runtime.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import struct
import zlib
from pathlib import Path

ROM_VERSION = 1
COMPUTE_TARGET = "TRIA-Compute-RS-0.3.2"
HEADER_FMT = "<4sHHI4x"
ENTRY_FMT = "<HHBBHBBIIH4x"
STEP_FMT = "<HHHH"

# action_kind / target_port values stored in each fixed entry.
ACTION_CONTROL = 0
ACTION_CALC = 1
ACTION_DRAW = 2
ACTION_AUDIO = 3
ACTION_MACRO = 4

PORT_CORE = 0
PORT_CALC = 1
PORT_DRAW = 2
PORT_AUDIO = 3
PORT_MACRO = 4

# trigger_mask bits: broad intent families a small model can match first.
TRIG_EXACT = 1 << 0
TRIG_FLOAT = 1 << 1
TRIG_INTERVAL = 1 << 2
TRIG_UNITS = 1 << 3
TRIG_N6 = 1 << 4
TRIG_NUMBER = 1 << 5
TRIG_LINALG = 1 << 6
TRIG_STATS = 1 << 7
TRIG_CIRCUITS = 1 << 8
TRIG_CALENDAR = 1 << 9
TRIG_RENDER = 1 << 10
TRIG_AUDIO = 1 << 11
TRIG_CONTROL = 1 << 12
TRIG_MACRO = 1 << 13

# ref_flags bits: properties of the result / handling contract.
REF_EXACT = 1 << 0
REF_APPROXIMATE = 1 << 1
REF_ENCLOSED = 1 << 2
REF_IMAGE = 1 << 3
REF_WAV = 1 << 4
REF_HOLD_ON_ERROR = 1 << 5
REF_EXPERIMENTAL = 1 << 6
REF_NOT_TTS = 1 << 7

CONTROL = [
    # name, category, summary, keywords
    ("ctrl.safety_block_hold", "control",
     "Hold instead of answering when a safety or validity guard blocks the request.",
     ["hold", "safety", "保留", "安全", "停止"]),
    ("ctrl.budget_or_cycle_hold", "control",
     "Hold when the operation budget or cycle limit would be exceeded.",
     ["hold", "budget", "cycle", "保留", "上限", "循環"]),
    ("ctrl.conflict_retract", "control",
     "Retract a candidate result when checked evidence conflicts with it.",
     ["conflict", "retract", "矛盾", "撤回", "再検討"]),
    ("ctrl.missing_input_hold", "control",
     "Hold and ask for the missing input instead of inventing an argument.",
     ["missing", "input", "hold", "不足", "入力", "保留"]),
    ("ctrl.unknown_term_query", "control",
     "Route an unknown term to context or warehouse lookup before judging it.",
     ["unknown", "term", "query", "未知語", "検索", "倉庫"]),
    ("ctrl.context_query", "control",
     "Fetch surrounding context before selecting an operation.",
     ["context", "query", "文脈", "確認", "検索"]),
    ("ctrl.verified_return", "control",
     "Return a result only after the selected operation verifies it.",
     ["verified", "return", "検証", "確定", "回答"]),
    ("ctrl.default_safe_hold", "control",
     "Default failure route: preserve the hold state and do not fabricate a result.",
     ["hold", "failure", "default", "保留", "失敗", "安全"]),
]

# name, category, trigger_mask, ref_flags, required_args, optional_args, keywords
OPS = [
    ("calc.expr_exact", "exact", TRIG_EXACT, REF_EXACT | REF_HOLD_ON_ERROR, 1, 2,
     ["expression", "exact", "rational", "数式", "厳密", "有理数", "計算"]),
    ("calc.expr_float", "float", TRIG_FLOAT, REF_APPROXIMATE | REF_HOLD_ON_ERROR, 1, 1,
     ["expression", "float", "trig", "sin", "cos", "log", "数式", "近似", "三角関数"]),
    ("calc.rat_arith", "exact", TRIG_EXACT, REF_EXACT | REF_HOLD_ON_ERROR, 3, 1,
     ["rational", "fraction", "arithmetic", "有理数", "分数", "四則演算"]),
    ("calc.rat_decimal", "exact", TRIG_EXACT, REF_EXACT, 1, 1,
     ["rational", "decimal", "expansion", "有理数", "小数", "展開"]),
    ("calc.interval_arith", "interval", TRIG_INTERVAL, REF_ENCLOSED | REF_HOLD_ON_ERROR, 3, 0,
     ["interval", "tolerance", "zero crossing", "区間", "公差", "誤差範囲"]),
    ("calc.tolerance_eval", "interval", TRIG_INTERVAL, REF_ENCLOSED | REF_HOLD_ON_ERROR, 1, 2,
     ["tolerance", "interval", "nominal", "公差", "区間", "中心値"]),
    ("calc.unit_convert", "units", TRIG_UNITS, REF_HOLD_ON_ERROR, 3, 0,
     ["unit", "convert", "si", "dimension", "単位", "換算", "次元"]),
    ("calc.n6_eval", "n6", TRIG_N6, REF_EXACT | REF_HOLD_ON_ERROR, 3, 0,
     ["n6", "ternary", "element", "三値", "素子", "評価"]),
    ("calc.n6_truth_table", "n6", TRIG_N6, REF_EXACT, 1, 0,
     ["n6", "truth table", "ternary", "真理値表", "三値"]),
    ("calc.n6_complete_bases", "n6", TRIG_N6, REF_EXACT, 0, 0,
     ["n6", "complete basis", "closure", "完全基底", "全数検証", "三値"]),
    ("calc.n6_circuit", "n6", TRIG_N6, REF_EXACT | REF_HOLD_ON_ERROR, 2, 0,
     ["n6", "circuit", "dag", "ternary", "回路", "三値"]),
    ("calc.gcd_lcm", "number_theory", TRIG_NUMBER | TRIG_EXACT, REF_EXACT, 2, 0,
     ["gcd", "lcm", "最大公約数", "最小公倍数"]),
    ("calc.prime_factors", "number_theory", TRIG_NUMBER | TRIG_EXACT, REF_EXACT, 1, 0,
     ["prime", "factorization", "素因数分解", "素数"]),
    ("calc.is_prime", "number_theory", TRIG_NUMBER | TRIG_EXACT, REF_EXACT, 1, 0,
     ["prime", "primality", "素数", "素数判定"]),
    ("calc.mod_pow", "number_theory", TRIG_NUMBER | TRIG_EXACT, REF_EXACT, 3, 0,
     ["modular", "exponentiation", "mod", "剰余", "べき乗"]),
    ("calc.comb_perm", "combinatorics", TRIG_NUMBER | TRIG_EXACT, REF_EXACT, 2, 0,
     ["combination", "permutation", "ncr", "npr", "組合せ", "順列"]),
    ("calc.factorial", "combinatorics", TRIG_NUMBER | TRIG_EXACT, REF_EXACT, 1, 0,
     ["factorial", "階乗"]),
    ("calc.mat_mul_exact", "linalg", TRIG_LINALG | TRIG_EXACT, REF_EXACT | REF_HOLD_ON_ERROR, 2, 0,
     ["matrix", "multiply", "exact", "行列", "行列積", "厳密"]),
    ("calc.mat_det_exact", "linalg", TRIG_LINALG | TRIG_EXACT, REF_EXACT | REF_HOLD_ON_ERROR, 1, 0,
     ["matrix", "determinant", "exact", "行列", "行列式", "厳密"]),
    ("calc.mat_solve_exact", "linalg", TRIG_LINALG | TRIG_EXACT, REF_EXACT | REF_HOLD_ON_ERROR, 2, 0,
     ["matrix", "linear system", "solve", "exact", "連立", "一次方程式", "行列", "厳密"]),
    ("calc.stats_summary", "stats", TRIG_STATS, REF_APPROXIMATE, 1, 0,
     ["statistics", "mean", "median", "variance", "統計", "平均", "中央値", "分散"]),
    ("calc.linear_regression", "stats", TRIG_STATS, REF_APPROXIMATE | REF_HOLD_ON_ERROR, 2, 0,
     ["regression", "least squares", "slope", "回帰", "最小二乗", "傾き"]),
    ("calc.ohm_power", "circuits", TRIG_CIRCUITS, REF_HOLD_ON_ERROR, 2, 2,
     ["ohm", "power", "voltage", "current", "resistance", "オーム", "電力", "電圧", "電流", "抵抗"]),
    ("calc.resistors_parallel", "circuits", TRIG_CIRCUITS | TRIG_EXACT, REF_EXACT, 1, 0,
     ["resistor", "parallel", "resistance", "抵抗", "並列", "合成抵抗"]),
    ("calc.voltage_divider", "circuits", TRIG_CIRCUITS | TRIG_EXACT, REF_EXACT, 3, 0,
     ["voltage divider", "resistor", "分圧", "抵抗", "電圧"]),
    ("calc.rc_filter", "circuits", TRIG_CIRCUITS | TRIG_FLOAT, REF_APPROXIMATE, 2, 1,
     ["rc", "filter", "cutoff", "phase", "フィルタ", "遮断周波数", "位相"]),
    ("calc.db_convert", "circuits", TRIG_CIRCUITS | TRIG_FLOAT, REF_APPROXIMATE, 2, 0,
     ["db", "decibel", "ratio", "デシベル", "利得"]),
    ("calc.triode_gain", "circuits", TRIG_CIRCUITS | TRIG_EXACT, REF_EXACT, 4, 0,
     ["triode", "tube", "gain", "三極管", "真空管", "増幅", "利得"]),
    ("calc.date_diff", "calendar", TRIG_CALENDAR | TRIG_EXACT, REF_EXACT, 2, 0,
     ["date", "difference", "days", "日付", "日数差", "暦"]),
    ("calc.date_add", "calendar", TRIG_CALENDAR | TRIG_EXACT, REF_EXACT, 2, 0,
     ["date", "add days", "calendar", "日付", "加算", "暦"]),
    ("draw.canvas_png", "render", TRIG_RENDER, REF_IMAGE, 3, 1,
     ["draw", "canvas", "png", "shape", "描画", "画像", "図形"]),
    ("draw.plot_svg", "render", TRIG_RENDER, REF_IMAGE, 1, 5,
     ["plot", "svg", "chart", "graph", "グラフ", "描画"]),
    ("draw.plot_png", "render", TRIG_RENDER, REF_IMAGE, 1, 6,
     ["plot", "png", "chart", "graph", "グラフ", "画像"]),
    ("draw.n6_circuit_svg", "render", TRIG_RENDER | TRIG_N6, REF_IMAGE | REF_EXACT, 2, 0,
     ["n6", "circuit", "svg", "schematic", "回路図", "描画", "三値"]),
    ("audio.info", "audio", TRIG_AUDIO, 0, 0, 0,
     ["audio", "catalog", "synthesis", "音声", "合成", "一覧"]),
    ("audio.synth_graph", "audio", TRIG_AUDIO, REF_WAV, 1, 3,
     ["audio", "synth", "wav", "sfx", "音声", "合成", "効果音"]),
    ("audio.render_score", "audio", TRIG_AUDIO, REF_WAV, 1, 4,
     ["audio", "score", "midi notes", "render", "楽譜", "演奏", "音声"]),
    ("audio.tts_formant", "audio", TRIG_AUDIO,
     REF_WAV | REF_EXPERIMENTAL | REF_NOT_TTS, 1, 5,
     ["formant", "voice-like", "experimental", "not tts", "フォルマント", "声らしい音", "TTS未実装"]),
    ("audio.analyze", "audio", TRIG_AUDIO, REF_APPROXIMATE, 1, 1,
     ["audio", "analyze", "fft", "f0", "wav", "音声解析", "周波数"]),
]

# name, category, summary, keywords, [(step_id, op_name), ...]
MACROS = [
    ("macro.exact_expression_check", "macro",
     "Evaluate an expression exactly, then expand the rational result as a decimal when needed.",
     ["exact", "expression", "check", "厳密", "数式", "検算"],
     [("evaluate", "calc.expr_exact"), ("expand", "calc.rat_decimal")]),
    ("macro.interval_tolerance_check", "macro",
     "Build a tolerance interval and continue with enclosed interval arithmetic.",
     ["interval", "tolerance", "check", "区間", "公差", "検算"],
     [("tolerance", "calc.tolerance_eval"), ("interval", "calc.interval_arith")]),
    ("macro.unit_checked_calculation", "macro",
     "Convert units with dimensional checking before a floating-point calculation.",
     ["unit", "calculation", "単位", "換算", "計算"],
     [("convert", "calc.unit_convert"), ("calculate", "calc.expr_float")]),
    ("macro.n6_full_audit", "macro",
     "Inspect one N6 table, verify the complete bases, evaluate a circuit, and draw its schematic.",
     ["n6", "audit", "circuit", "完全基底", "回路", "検証"],
     [("table", "calc.n6_truth_table"), ("bases", "calc.n6_complete_bases"),
      ("circuit", "calc.n6_circuit"), ("schematic", "draw.n6_circuit_svg")]),
    ("macro.number_theory_audit", "macro",
     "Factor an integer, test primality, and cross-check gcd/lcm and modular exponentiation.",
     ["number theory", "prime", "audit", "素数", "整数", "検証"],
     [("factors", "calc.prime_factors"), ("prime", "calc.is_prime"),
      ("gcd_lcm", "calc.gcd_lcm"), ("mod_pow", "calc.mod_pow")]),
    ("macro.exact_linear_system", "macro",
     "Check a determinant, solve a linear system exactly, and multiply matrices for verification.",
     ["linear system", "matrix", "exact", "連立", "行列", "厳密"],
     [("determinant", "calc.mat_det_exact"), ("solve", "calc.mat_solve_exact"),
      ("multiply", "calc.mat_mul_exact")]),
    ("macro.statistics_report", "macro",
     "Summarize data, fit a linear regression, and plot the result as SVG.",
     ["statistics", "regression", "plot", "統計", "回帰", "グラフ"],
     [("summary", "calc.stats_summary"), ("regression", "calc.linear_regression"),
      ("plot", "draw.plot_svg")]),
    ("macro.circuit_design_check", "macro",
     "Run the basic electrical checks: Ohm/power, parallel resistance, divider, RC, dB, and triode gain.",
     ["circuit", "design", "check", "回路", "設計", "検算"],
     [("ohm", "calc.ohm_power"), ("parallel", "calc.resistors_parallel"),
      ("divider", "calc.voltage_divider"), ("rc", "calc.rc_filter"),
      ("db", "calc.db_convert"), ("triode", "calc.triode_gain")]),
    ("macro.calendar_plan", "macro",
     "Measure a date interval and calculate a shifted date.",
     ["calendar", "date", "plan", "日付", "予定", "暦"],
     [("diff", "calc.date_diff"), ("add", "calc.date_add")]),
    ("macro.plot_and_render", "macro",
     "Evaluate a floating-point expression, plot it as PNG, and compose a canvas image.",
     ["plot", "render", "png", "グラフ", "描画", "画像"],
     [("evaluate", "calc.expr_float"), ("plot", "draw.plot_png"),
      ("canvas", "draw.canvas_png")]),
    ("macro.audio_synth_verify", "macro",
     "Inspect audio primitives, synthesize a WAV, and analyze the generated WAV.",
     ["audio", "synth", "verify", "音声", "合成", "解析"],
     [("info", "audio.info"), ("synth", "audio.synth_graph"),
      ("analyze", "audio.analyze")]),
    ("macro.score_render_verify", "macro",
     "Inspect audio primitives, render a score to WAV, and analyze the result.",
     ["audio", "score", "render", "verify", "楽譜", "演奏", "解析"],
     [("info", "audio.info"), ("render", "audio.render_score"),
      ("analyze", "audio.analyze")]),
]


def action_and_port(name: str) -> tuple[int, int]:
    if name.startswith("calc."):
        return ACTION_CALC, PORT_CALC
    if name.startswith("draw."):
        return ACTION_DRAW, PORT_DRAW
    if name.startswith("audio."):
        return ACTION_AUDIO, PORT_AUDIO
    if name.startswith("macro."):
        return ACTION_MACRO, PORT_MACRO
    return ACTION_CONTROL, PORT_CORE


def build_entries() -> list[dict]:
    entries: list[dict] = []

    for i, (name, category, summary, keywords) in enumerate(CONTROL, start=1):
        entries.append({
            "skill_id": i,
            "op_id": i,
            "name": name,
            "kind": "control",
            "category": category,
            "summary": summary,
            "keywords": keywords,
            "priority": 10,
            "action_kind": ACTION_CONTROL,
            "target_port": PORT_CORE,
            "req_args": 0,
            "opt_args": 0,
            "trigger_mask": TRIG_CONTROL,
            "ref_flags": REF_HOLD_ON_ERROR,
            "on_fail": 8,
            "on_fail_name": "ctrl.default_safe_hold",
        })

    for i, (name, category, trigger, flags, req, opt, keywords) in enumerate(OPS, start=1):
        action, port = action_and_port(name)
        entries.append({
            "skill_id": 100 + i,
            "op_id": i,
            "name": name,
            "kind": "op",
            "category": category,
            "keywords": keywords,
            "priority": 50,
            "action_kind": action,
            "target_port": port,
            "req_args": req,
            "opt_args": opt,
            "trigger_mask": trigger,
            "ref_flags": flags,
            "on_fail": 8,
            "on_fail_name": "ctrl.default_safe_hold",
        })

    for i, (name, category, summary, keywords, _steps) in enumerate(MACROS, start=1):
        entries.append({
            "skill_id": 200 + i,
            "op_id": 1000 + i,
            "name": name,
            "kind": "macro",
            "category": category,
            "summary": summary,
            "keywords": keywords,
            "priority": 40,
            "action_kind": ACTION_MACRO,
            "target_port": PORT_MACRO,
            "req_args": 0,
            "opt_args": 0,
            "trigger_mask": TRIG_MACRO,
            "ref_flags": REF_HOLD_ON_ERROR,
            "on_fail": 8,
            "on_fail_name": "ctrl.default_safe_hold",
        })

    return entries


def pack_srom(entries: list[dict]) -> bytes:
    payload = bytearray()
    for e in entries:
        payload += struct.pack(
            ENTRY_FMT,
            e["skill_id"], e["op_id"], e["priority"], e["action_kind"],
            e["target_port"], e["req_args"], e["opt_args"],
            e["trigger_mask"], e["ref_flags"], e["on_fail"],
        )
    crc = zlib.crc32(payload) & 0xFFFFFFFF
    return struct.pack(HEADER_FMT, b"SROM", ROM_VERSION, len(entries), crc) + bytes(payload)


def build_macro_steps(entries: list[dict]) -> tuple[bytes, dict]:
    by_name = {e["name"]: e for e in entries}
    records: list[tuple[int, int, int, int]] = []
    macros = []
    for i, (name, _category, _summary, _keywords, steps) in enumerate(MACROS, start=1):
        macro_id = 200 + i
        step_json = []
        for step_index, (step_id, op_name) in enumerate(steps):
            primitive = by_name[op_name]
            records.append((macro_id, step_index, primitive["skill_id"], 0))
            step_json.append({
                "step_index": step_index,
                "step_id": step_id,
                "op": op_name,
                "primitive_skill_id": primitive["skill_id"],
            })
        macros.append({
            "macro_skill_id": macro_id,
            "macro_op": name,
            "steps": step_json,
        })

    payload = b"".join(struct.pack(STEP_FMT, *r) for r in records)
    crc = zlib.crc32(payload) & 0xFFFFFFFF
    data = struct.pack(HEADER_FMT, b"MSTP", ROM_VERSION, len(records), crc) + payload
    manifest = {
        "version": ROM_VERSION,
        "compute_target": COMPUTE_TARGET,
        "macro_count": len(macros),
        "step_record_count": len(records),
        "bin_bytes": len(data),
        "crc32": f"{crc:08x}",
        "sha256": hashlib.sha256(data).hexdigest(),
        "macros": macros,
    }
    return data, manifest


def write_pair(out_dir: Path, stem: str, data: bytes, manifest: dict) -> None:
    (out_dir / f"{stem}.bin").write_bytes(data)
    (out_dir / f"{stem}.bin.b64").write_text(
        base64.encodebytes(data).decode("ascii"), encoding="ascii")
    (out_dir / f"{stem}.manifest.json").write_text(
        json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=Path(__file__).resolve().parent.parent / "skill-rom",
        help="output directory (default: ../skill-rom)",
    )
    args = parser.parse_args()
    out_dir = args.out_dir
    out_dir.mkdir(parents=True, exist_ok=True)

    entries = build_entries()
    assert len(OPS) == 39, len(OPS)
    assert len(entries) == 59, len(entries)
    assert len({e["skill_id"] for e in entries}) == len(entries)
    assert len({e["name"] for e in entries}) == len(entries)

    srom = pack_srom(entries)
    payload_crc = struct.unpack(HEADER_FMT, srom[:16])[3]
    srom_manifest = {
        "rom_version": ROM_VERSION,
        "compute_target": COMPUTE_TARGET,
        "entry_count": len(entries),
        "control_count": len(CONTROL),
        "op_count": len(OPS),
        "macro_count": len(MACROS),
        "rom_bytes": len(srom),
        "crc32": f"{payload_crc:08x}",
        "sha256": hashlib.sha256(srom).hexdigest(),
        "entries": entries,
    }
    write_pair(out_dir, "skills_rom_rs", srom, srom_manifest)

    mstp, mstp_manifest = build_macro_steps(entries)
    write_pair(out_dir, "macro_steps_rs", mstp, mstp_manifest)

    print(
        f"SKILL_ROM_RS_BUILT entries={len(entries)} ops={len(OPS)} "
        f"macros={len(MACROS)} srom_bytes={len(srom)} mstp_bytes={len(mstp)} "
        f"out={out_dir}"
    )


if __name__ == "__main__":
    main()

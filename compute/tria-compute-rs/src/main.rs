#![allow(dead_code)]

mod audio;
mod expr;
mod interval;
mod json;
mod n6;
mod ops;
mod rat;
mod render;
mod skill_rom;
mod units;

use std::collections::BTreeMap;
use std::env;
use std::io::{self, BufRead, Write};

use crate::expr::eval_expr_exact;
use crate::json::{obj, parse_json, JsonValue};
use crate::ops::{list_ops_json, run_op, schema_json, OP_CATALOG};
use crate::skill_rom::{skill_expand_json, skill_list_json, skill_search_json, verify_skill_rom};

const VERSION: &str = "0.3.2";

fn print_usage() {
    println!("TRIA Compute RS v{} (Zero-Dependency Apache-2.0 Deterministic Engine)", VERSION);
    println!("Usage:");
    println!("  tria_compute list");
    println!("  tria_compute schema <op_name>");
    println!("  tria_compute run <op_name> --json '<json_object>' [--out <file.png|file.svg|file.wav>]");
    println!("  tria_compute expr '<expression>'");
    println!("  tria_compute skill-list [control|op|macro]");
    println!("  tria_compute skill-search '<query>'");
    println!("  tria_compute skill-expand <skill_name|skill_id>");
    println!("  tria_compute mcp                  (JSON-RPC 2.0 stdio MCP server)");
    println!("  tria_compute --self-test");
    println!("  tria_compute --version");
}

fn run_self_test() -> Result<(), String> {
    // 1. Exact rational expression
    let r = eval_expr_exact("(1/3 + 1/6) * 2^10", &BTreeMap::new())?;
    if r.to_string() != "512" {
        return Err(format!("expr_exact failed: got {}", r));
    }

    // 2. Compute 2.22 regression benchmark: triode_gain(100, 62500, 50000, 1500) == -625/33
    let tg_args = parse_json("{\"mu\":\"100\",\"rp\":\"62500\",\"rl\":\"50000\",\"rk\":\"1500\"}")?;
    let tg = run_op("calc.triode_gain", &tg_args)?;
    if tg.get("exact").and_then(|v| v.as_str()) != Some("-625/33") {
        return Err(format!("triode_gain failed: {}", tg.to_json_string()));
    }

    // 3. Interval zero-crossing rejection
    let iv_bad = parse_json("{\"a\":[1.0,2.0],\"op\":\"/\",\"b\":[-1.0,1.0]}")?;
    if run_op("calc.interval_arith", &iv_bad).is_ok() {
        return Err("interval zero-crossing was not rejected".to_string());
    }

    // 4. Unit conversion & dimension mismatch rejection
    let u_ok = run_op("calc.unit_convert", &parse_json("{\"value\":36.0,\"from\":\"km/h\",\"to\":\"m/s\"}")?)?;
    let u_val = u_ok.get("value").and_then(|v| v.as_f64()).unwrap_or(0.0);
    if (u_val - 10.0).abs() > 1e-12 {
        return Err(format!("unit_convert failed: got {}", u_val));
    }
    if run_op("calc.unit_convert", &parse_json("{\"value\":1.0,\"from\":\"m\",\"to\":\"kg\"}")?).is_ok() {
        return Err("unit dimension mismatch was not rejected".to_string());
    }

    // 5. N6 universal element: 16 complete bases out of 81
    let n6_bases = run_op("calc.n6_complete_bases", &parse_json("{}")?)?;
    if n6_bases.get("complete_basis_count").and_then(|v| v.as_i64()) != Some(16) {
        return Err(format!("n6_complete_bases failed: {}", n6_bases.to_json_string()));
    }

    // 6. Exact linear system solve: 2x+y=5, x+3y=7 => x=8/5, y=9/5
    let sol = run_op("calc.mat_solve_exact", &parse_json("{\"a\":[[2,1],[1,3]],\"b\":[5,7]}")?)?;
    let xe = sol.get("x_exact").and_then(|v| v.as_array()).ok_or_else(|| "missing x_exact".to_string())?;
    if xe.len() != 2 || xe[0].as_str() != Some("8/5") || xe[1].as_str() != Some("9/5") {
        return Err(format!("mat_solve_exact failed: {}", sol.to_json_string()));
    }

    // 7. BigInt factorial(50) exact check
    let f50 = run_op("calc.factorial", &parse_json("{\"n\":50}")?)?;
    let expected_f50 = "30414093201713378043612608166064768844377641568960512000000000000";
    if f50.get("value").and_then(|v| v.as_str()) != Some(expected_f50) {
        return Err(format!("factorial(50) failed: {}", f50.to_json_string()));
    }

    // 8. Date diff across leap year 2024
    let dd = run_op("calc.date_diff", &parse_json("{\"from\":\"2024-02-28\",\"to\":\"2024-03-01\"}")?)?;
    if dd.get("days").and_then(|v| v.as_i64()) != Some(2) {
        return Err(format!("date_diff failed: {}", dd.to_json_string()));
    }

    // 9. Deterministic PNG rendering (signature base64 prefix iVBORw0KGgo)
    let png_res = run_op(
        "draw.canvas_png",
        &parse_json("{\"width\":32,\"height\":32,\"shapes\":[{\"type\":\"rect\",\"x\":4,\"y\":4,\"w\":24,\"h\":24,\"color\":\"#2563eb\"}]}")?,
    )?;
    let b64 = png_res.get("png_base64").and_then(|v| v.as_str()).unwrap_or("");
    if !b64.starts_with("iVBORw0KGgo") {
        return Err("draw.canvas_png did not produce valid PNG base64 header".to_string());
    }

    // 10. N6 circuit SVG schematic
    let n6_svg = run_op(
        "draw.n6_circuit_svg",
        &parse_json("{\"inputs\":[1,-1],\"gates\":[{\"w\":[-1,0,0,1],\"in0\":0,\"in1\":1}]}")?,
    )?;
    let svg_str = n6_svg.get("svg").and_then(|v| v.as_str()).unwrap_or("");
    if !svg_str.starts_with("<svg ") || !svg_str.contains("</svg>") {
        return Err("draw.n6_circuit_svg did not produce valid SVG".to_string());
    }

    // 11. Pure-math audio synthesis + WAV round-trip FFT analysis
    let au = run_op(
        "audio.synth_graph",
        &parse_json("{\"duration_s\":0.25,\"sample_rate\":16000,\"layers\":[{\"type\":\"sine\",\"freq_hz\":440.0,\"gain\":0.8}]}")?,
    )?;
    let wav_b64 = au.get("wav_base64").and_then(|v| v.as_str()).unwrap_or("");
    if wav_b64.is_empty() {
        return Err("audio.synth_graph did not return wav_base64".to_string());
    }
    let an = run_op("audio.analyze", &obj(vec![("wav_base64", JsonValue::Str(wav_b64.to_string()))]))?;
    let f0 = an.get("f0_estimate_hz").and_then(|v| v.as_f64()).unwrap_or(0.0);
    if (f0 - 440.0).abs() > 15.0 {
        return Err(format!("audio.analyze f0 failed: got {}", f0));
    }

    // 12. Formant TTS (MUSE Japanese vowel parameters)
    let tts = run_op("audio.tts_formant", &parse_json("{\"text\":\"トリアです\",\"voice\":\"female\",\"sample_rate\":16000}")?)?;
    if tts.get("wav_base64").and_then(|v| v.as_str()).unwrap_or("").is_empty() {
        return Err("audio.tts_formant did not return wav_base64".to_string());
    }
    if tts.get("romaji").and_then(|v| v.as_str()) != Some("toriadesu") {
        return Err(format!("audio.tts_formant katakana failed: {}", tts.to_json_string()));
    }

    // 13. Skill ROM: binary/manifest integrity, all 39 ops, macro expansion, search
    let (skill_entries, skill_macros) = verify_skill_rom()?;
    if skill_entries != 59 || skill_macros != 12 {
        return Err(format!(
            "skill ROM count failed: entries={} macros={}",
            skill_entries, skill_macros
        ));
    }
    let found = skill_search_json("n6 回路", 5)?;
    if found.get("count").and_then(|v| v.as_i64()).unwrap_or(0) == 0 {
        return Err("skill ROM search found no N6 circuit entry".to_string());
    }
    let expanded = skill_expand_json("macro.n6_full_audit")?;
    let steps = expanded
        .get("steps")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "skill ROM macro expansion missing steps".to_string())?;
    if steps.len() != 4 {
        return Err(format!("skill ROM macro expansion failed: {} steps", steps.len()));
    }

    Ok(())
}

// Minimal JSON-RPC 2.0 stdio MCP server (tools/list, tools/call, initialize)
fn run_mcp_stdio() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line_res in stdin.lock().lines() {
        let line = line_res.map_err(|e| format!("stdin error: {}", e))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req = match parse_json(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err_resp = obj(vec![
                    ("jsonrpc", JsonValue::Str("2.0".to_string())),
                    ("id", JsonValue::Null),
                    (
                        "error",
                        obj(vec![
                            ("code", JsonValue::Int(-32700)),
                            ("message", JsonValue::Str(format!("Parse error: {}", e))),
                        ]),
                    ),
                ]);
                let _ = writeln!(out, "{}", err_resp.to_json_string());
                let _ = out.flush();
                continue;
            }
        };

        let id = req.get("id").cloned().unwrap_or(JsonValue::Null);
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");

        // Notifications have no id -> no response
        if req.get("id").is_none() {
            continue;
        }

        let resp = match method {
            "initialize" => obj(vec![
                ("jsonrpc", JsonValue::Str("2.0".to_string())),
                ("id", id),
                (
                    "result",
                    obj(vec![
                        ("protocolVersion", JsonValue::Str("2024-11-05".to_string())),
                        (
                            "capabilities",
                            obj(vec![("tools", obj(vec![]))]),
                        ),
                        (
                            "serverInfo",
                            obj(vec![
                                ("name", JsonValue::Str("tria-compute-rs".to_string())),
                                ("version", JsonValue::Str(VERSION.to_string())),
                            ]),
                        ),
                    ]),
                ),
            ]),
            "tools/list" => {
                let mut tools = Vec::with_capacity(OP_CATALOG.len() + 3);
                for op in OP_CATALOG {
                    tools.push(obj(vec![
                        ("name", JsonValue::Str(op.name.to_string())),
                        (
                            "description",
                            JsonValue::Str(format!("{} | example: {}", op.summary, op.params_json)),
                        ),
                        (
                            "inputSchema",
                            obj(vec![
                                ("type", JsonValue::Str("object".to_string())),
                                ("additionalProperties", JsonValue::Bool(true)),
                            ]),
                        ),
                    ]));
                }
                for (name, description) in [
                    (
                        "skill.list",
                        "List Skill ROM entries. Optional arguments: {\"kind\":\"control|op|macro\"}",
                    ),
                    (
                        "skill.search",
                        "Search Skill ROM routing entries by name, category, summary, or English/Japanese keyword. Arguments: {\"query\":\"n6 circuit\",\"limit\":10}",
                    ),
                    (
                        "skill.expand",
                        "Expand one Skill ROM entry; macro entries include ordered operation steps. Arguments: {\"name\":\"macro.n6_full_audit\"} or {\"skill_id\":204}",
                    ),
                ] {
                    tools.push(obj(vec![
                        ("name", JsonValue::Str(name.to_string())),
                        ("description", JsonValue::Str(description.to_string())),
                        (
                            "inputSchema",
                            obj(vec![
                                ("type", JsonValue::Str("object".to_string())),
                                ("additionalProperties", JsonValue::Bool(true)),
                            ]),
                        ),
                    ]));
                }
                obj(vec![
                    ("jsonrpc", JsonValue::Str("2.0".to_string())),
                    ("id", id),
                    ("result", obj(vec![("tools", JsonValue::Array(tools))])),
                ])
            }
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(JsonValue::Null);
                let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let tool_args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| JsonValue::Object(BTreeMap::new()));
                let tool_result = match tool_name {
                    "skill.list" => skill_list_json(
                        tool_args.get("kind").and_then(|v| v.as_str()),
                    ),
                    "skill.search" => skill_search_json(
                        tool_args.get("query").and_then(|v| v.as_str()).unwrap_or(""),
                        tool_args
                            .get("limit")
                            .and_then(|v| v.as_i64())
                            .unwrap_or(10)
                            .clamp(1, 59) as usize,
                    ),
                    "skill.expand" => {
                        let selector = tool_args
                            .get("name")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                            .or_else(|| {
                                tool_args
                                    .get("skill_id")
                                    .and_then(|v| v.as_i64())
                                    .map(|id| id.to_string())
                            })
                            .unwrap_or_default();
                        skill_expand_json(&selector)
                    }
                    _ => run_op(tool_name, &tool_args),
                };
                match tool_result {
                    Ok(res) => {
                        let content = if let Some(b64) = res.get("png_base64").and_then(|v| v.as_str()) {
                            let mime = res
                                .get("mime_type")
                                .and_then(|v| v.as_str())
                                .unwrap_or("image/png")
                                .to_string();
                            let mut meta = BTreeMap::new();
                            if let Some(m) = res.as_object() {
                                for (k, v) in m {
                                    if k != "png_base64" {
                                        meta.insert(k.clone(), v.clone());
                                    }
                                }
                            }
                            vec![
                                obj(vec![
                                    ("type", JsonValue::Str("image".to_string())),
                                    ("data", JsonValue::Str(b64.to_string())),
                                    ("mimeType", JsonValue::Str(mime)),
                                ]),
                                obj(vec![
                                    ("type", JsonValue::Str("text".to_string())),
                                    ("text", JsonValue::Str(JsonValue::Object(meta).to_json_string())),
                                ]),
                            ]
                        } else {
                            vec![obj(vec![
                                ("type", JsonValue::Str("text".to_string())),
                                ("text", JsonValue::Str(res.to_json_string())),
                            ])]
                        };
                        obj(vec![
                            ("jsonrpc", JsonValue::Str("2.0".to_string())),
                            ("id", id),
                            (
                                "result",
                                obj(vec![
                                    ("content", JsonValue::Array(content)),
                                    ("isError", JsonValue::Bool(false)),
                                ]),
                            ),
                        ])
                    }
                    Err(e) => obj(vec![
                        ("jsonrpc", JsonValue::Str("2.0".to_string())),
                        ("id", id),
                        (
                            "result",
                            obj(vec![
                                (
                                    "content",
                                    JsonValue::Array(vec![obj(vec![
                                        ("type", JsonValue::Str("text".to_string())),
                                        ("text", JsonValue::Str(e)),
                                    ])]),
                                ),
                                ("isError", JsonValue::Bool(true)),
                            ]),
                        ),
                    ]),
                }
            }
            _ => obj(vec![
                ("jsonrpc", JsonValue::Str("2.0".to_string())),
                ("id", id),
                (
                    "error",
                    obj(vec![
                        ("code", JsonValue::Int(-32601)),
                        ("message", JsonValue::Str(format!("Method not found: {}", method))),
                    ]),
                ),
            ]),
        };

        writeln!(out, "{}", resp.to_json_string()).map_err(|e| format!("stdout error: {}", e))?;
        out.flush().map_err(|e| format!("flush error: {}", e))?;
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        std::process::exit(1);
    }

    let cmd = args[1].as_str();
    let res: Result<Option<String>, String> = (|| match cmd {
        "--version" | "-V" => Ok(Some(format!("tria_compute {}", VERSION))),
        "--help" | "-h" => {
            print_usage();
            Ok(None)
        }
        "--self-test" => {
            run_self_test()?;
            Ok(Some(
                obj(vec![
                    ("status", JsonValue::Str("PASS".to_string())),
                    ("version", JsonValue::Str(VERSION.to_string())),
                    ("ops_count", JsonValue::Int(OP_CATALOG.len() as i64)),
                    ("skill_entries", JsonValue::Int(59)),
                    ("skill_macros", JsonValue::Int(12)),
                ])
                .to_json_string(),
            ))
        }
        "list" => Ok(Some(list_ops_json().to_json_string())),
        "schema" => {
            if args.len() < 3 {
                Err("usage: tria_compute schema <op_name>".to_string())
            } else {
                Ok(Some(schema_json(&args[2])?.to_json_string()))
            }
        }
        "expr" => {
            if args.len() < 3 {
                Err("usage: tria_compute expr '<expression>'".to_string())
            } else {
                let mut m = BTreeMap::new();
                m.insert("expr".to_string(), JsonValue::Str(args[2].clone()));
                let out = run_op("calc.expr_exact", &JsonValue::Object(m))?;
                Ok(Some(out.to_json_string()))
            }
        }
        "skill-list" => Ok(Some(
            skill_list_json(args.get(2).map(|s| s.as_str()))?.to_json_string(),
        )),
        "skill-search" => {
            if args.len() < 3 {
                Err("usage: tria_compute skill-search '<query>'".to_string())
            } else {
                Ok(Some(skill_search_json(&args[2], 10)?.to_json_string()))
            }
        }
        "skill-expand" => {
            if args.len() < 3 {
                Err("usage: tria_compute skill-expand <skill_name|skill_id>".to_string())
            } else {
                Ok(Some(skill_expand_json(&args[2])?.to_json_string()))
            }
        }
        "run" => {
            if args.len() < 3 {
                Err("usage: tria_compute run <op_name> --json '<json>' [--out <file>]".to_string())
            } else {
                let op_name = &args[2];
                let mut json_str = "{}";
                let mut out_path: Option<&str> = None;
                let mut i = 3usize;
                while i < args.len() {
                    if args[i] == "--json" && i + 1 < args.len() {
                        json_str = args[i + 1].as_str();
                        i += 2;
                    } else if args[i] == "--out" && i + 1 < args.len() {
                        out_path = Some(args[i + 1].as_str());
                        i += 2;
                    } else {
                        json_str = args[i].as_str();
                        i += 1;
                    }
                }
                let parsed = parse_json(json_str)?;
                let out = run_op(op_name, &parsed)?;
                if let Some(path) = out_path {
                    if let Some(b64) = out.get("png_base64").and_then(|v| v.as_str()) {
                        let bytes = crate::render::decode_base64(b64)?;
                        std::fs::write(path, &bytes)
                            .map_err(|e| format!("failed to write '{}': {}", path, e))?;
                    } else if let Some(b64) = out.get("wav_base64").and_then(|v| v.as_str()) {
                        let bytes = crate::render::decode_base64(b64)?;
                        std::fs::write(path, &bytes)
                            .map_err(|e| format!("failed to write '{}': {}", path, e))?;
                    } else if let Some(svg) = out.get("svg").and_then(|v| v.as_str()) {
                        std::fs::write(path, svg.as_bytes())
                            .map_err(|e| format!("failed to write '{}': {}", path, e))?;
                    } else {
                        std::fs::write(path, out.to_json_string().as_bytes())
                            .map_err(|e| format!("failed to write '{}': {}", path, e))?;
                    }
                }
                Ok(Some(out.to_json_string()))
            }
        }
        "mcp" => {
            run_mcp_stdio()?;
            Ok(None)
        }
        _ => Err(format!("unknown command '{}'", cmd)),
    })();

    match res {
        Ok(Some(s)) => println!("{}", s),
        Ok(None) => {}
        Err(e) => {
            let err_obj = obj(vec![
                ("ok", JsonValue::Bool(false)),
                ("error", JsonValue::Str(e)),
            ]);
            eprintln!("{}", err_obj.to_json_string());
            std::process::exit(2);
        }
    }
}

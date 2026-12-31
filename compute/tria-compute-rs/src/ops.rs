use std::collections::BTreeMap;
use crate::expr::{eval_expr_exact, eval_expr_float};
use crate::interval::Interval;
use crate::json::{obj, JsonValue};
use crate::n6::{
    eval_circuit, find_complete_bases, n6_eval, n6_truth_table, validate_trit, w_to_idx, GateSpec,
    PAIRS,
};
use crate::rat::{BigInt, BigRat};
use crate::audio::{op_audio_analyze, op_audio_info, op_audio_render_score, op_audio_synth_graph, op_audio_tts_formant};
use crate::render::{op_draw_canvas_png, op_draw_n6_circuit_svg, op_draw_plot_png, op_draw_plot_svg};
use crate::units::convert_unit;

pub struct OpInfo {
    pub name: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
    pub params_json: &'static str,
}

pub const OP_CATALOG: &[OpInfo] = &[
    // Exact & Expression
    OpInfo {
        name: "calc.expr_exact",
        category: "exact",
        summary: "Evaluate arithmetic expression with arbitrary-precision exact rationals",
        params_json: "{\"expr\":\"string\",\"vars\":{\"name\":\"rat_or_num\"},\"digits\":20}",
    },
    OpInfo {
        name: "calc.expr_float",
        category: "float",
        summary: "Evaluate scientific expression in f64 (trig, log, exp, sqrt, pi, e)",
        params_json: "{\"expr\":\"string\",\"vars\":{\"name\":1.0}}",
    },
    OpInfo {
        name: "calc.rat_arith",
        category: "exact",
        summary: "Exact rational arithmetic (+, -, *, /, pow) on arbitrary-precision strings/numbers",
        params_json: "{\"a\":\"1/3\",\"op\":\"+\",\"b\":\"1/6\",\"digits\":20}",
    },
    OpInfo {
        name: "calc.rat_decimal",
        category: "exact",
        summary: "Expand exact rational string p/q to fixed decimal digits (up to 200)",
        params_json: "{\"value\":\"1/7\",\"digits\":30}",
    },
    // Interval & Tolerance
    OpInfo {
        name: "calc.interval_arith",
        category: "interval",
        summary: "Outward-rounded interval arithmetic (+, -, *, /, sqrt, pow) with zero-crossing guard",
        params_json: "{\"a\":[1.0,1.1],\"op\":\"+\",\"b\":[2.0,2.2]}",
    },
    OpInfo {
        name: "calc.tolerance_eval",
        category: "interval",
        summary: "Build enclosed interval from nominal center and absolute or percent tolerance",
        params_json: "{\"center\":1000.0,\"abs_tol\":50.0,\"pct_tol\":null}",
    },
    // Units
    OpInfo {
        name: "calc.unit_convert",
        category: "units",
        summary: "SI dimensional-analysis unit conversion (rejects dimension mismatches)",
        params_json: "{\"value\":100.0,\"from\":\"km/h\",\"to\":\"m/s\"}",
    },
    // N6 Universal Ternary Element
    OpInfo {
        name: "calc.n6_eval",
        category: "n6",
        summary: "Evaluate single N6 EDMC ternary element for w=[wE,wD,wM,wC] and inputs a,b in {-1,0,1}",
        params_json: "{\"w\":[-1,0,0,-1],\"a\":1,\"b\":-1}",
    },
    OpInfo {
        name: "calc.n6_truth_table",
        category: "n6",
        summary: "Compute full 9-input truth table and index (0..80) for an N6 coefficient vector",
        params_json: "{\"w\":[1,0,0,0]}",
    },
    OpInfo {
        name: "calc.n6_complete_bases",
        category: "n6",
        summary: "Exhaustively verify all 16 single-configuration functionally complete N6 bases (19683 closure)",
        params_json: "{}",
    },
    OpInfo {
        name: "calc.n6_circuit",
        category: "n6",
        summary: "Evaluate a feedforward DAG circuit of N6 gates on primary ternary inputs",
        params_json: "{\"inputs\":[1,-1],\"gates\":[{\"w\":[-1,0,0,1],\"in0\":0,\"in1\":1}]}",
    },
    // Number Theory & Combinatorics
    OpInfo {
        name: "calc.gcd_lcm",
        category: "number_theory",
        summary: "Exact arbitrary-precision GCD and LCM of two integers",
        params_json: "{\"a\":\"48\",\"b\":\"180\"}",
    },
    OpInfo {
        name: "calc.prime_factors",
        category: "number_theory",
        summary: "Exact prime factorization of a positive integer (u64)",
        params_json: "{\"n\":360}",
    },
    OpInfo {
        name: "calc.is_prime",
        category: "number_theory",
        summary: "Deterministic primality test (u64)",
        params_json: "{\"n\":104729}",
    },
    OpInfo {
        name: "calc.mod_pow",
        category: "number_theory",
        summary: "Exact modular exponentiation (base^exp mod m) using u128 arithmetic",
        params_json: "{\"base\":2,\"exp\":100,\"mod\":1000000007}",
    },
    OpInfo {
        name: "calc.comb_perm",
        category: "combinatorics",
        summary: "Exact arbitrary-precision nCr and nPr",
        params_json: "{\"n\":52,\"k\":5}",
    },
    OpInfo {
        name: "calc.factorial",
        category: "combinatorics",
        summary: "Exact arbitrary-precision n! (0 <= n <= 2000)",
        params_json: "{\"n\":50}",
    },
    // Exact Linear Algebra
    OpInfo {
        name: "calc.mat_mul_exact",
        category: "linalg",
        summary: "Exact rational matrix multiplication A * B",
        params_json: "{\"a\":[[\"1\",\"2\"],[\"3\",\"4\"]],\"b\":[[\"5\",\"6\"],[\"7\",\"8\"]]}",
    },
    OpInfo {
        name: "calc.mat_det_exact",
        category: "linalg",
        summary: "Exact rational determinant of an N x N matrix",
        params_json: "{\"m\":[[\"1\",\"2\"],[\"3\",\"4\"]]}",
    },
    OpInfo {
        name: "calc.mat_solve_exact",
        category: "linalg",
        summary: "Exact rational linear system solver A * x = b (Gauss-Jordan)",
        params_json: "{\"a\":[[\"2\",\"1\"],[\"1\",\"3\"]],\"b\":[\"5\",\"7\"]}",
    },
    // Statistics
    OpInfo {
        name: "calc.stats_summary",
        category: "stats",
        summary: "Descriptive statistics (count, sum, mean, median, variance, stdev, min, max)",
        params_json: "{\"values\":[1.0,2.0,3.0,4.0,5.0]}",
    },
    OpInfo {
        name: "calc.linear_regression",
        category: "stats",
        summary: "Ordinary least squares linear regression y = slope*x + intercept with R^2",
        params_json: "{\"x\":[1,2,3,4],\"y\":[2,4,6,8]}",
    },
    // Circuits & Engineering
    OpInfo {
        name: "calc.ohm_power",
        category: "circuits",
        summary: "Solve Ohm's law & power given any two of v, i, r, p (exact where rational)",
        params_json: "{\"v\":12.0,\"r\":1000.0}",
    },
    OpInfo {
        name: "calc.resistors_parallel",
        category: "circuits",
        summary: "Exact rational equivalent resistance of parallel resistors",
        params_json: "{\"r\":[\"1000\",\"2000\",\"2000\"]}",
    },
    OpInfo {
        name: "calc.voltage_divider",
        category: "circuits",
        summary: "Exact rational resistive voltage divider Vout = Vin * R2 / (R1 + R2)",
        params_json: "{\"vin\":\"12\",\"r1\":\"10000\",\"r2\":\"5000\"}",
    },
    OpInfo {
        name: "calc.rc_filter",
        category: "circuits",
        summary: "1st-order RC filter cutoff frequency fc = 1/(2*pi*R*C), tau = R*C, and optional gain/phase at f",
        params_json: "{\"r\":10000.0,\"c\":1e-8,\"f\":1000.0}",
    },
    OpInfo {
        name: "calc.db_convert",
        category: "circuits",
        summary: "Convert ratio <-> dB for power (10*log10) or amplitude (20*log10)",
        params_json: "{\"mode\":\"amp_to_db\",\"value\":2.0}",
    },
    OpInfo {
        name: "calc.triode_gain",
        category: "circuits",
        summary: "Exact rational common-cathode triode voltage gain Av = -mu*Rl / (rp + Rl + (mu+1)*Rk)",
        params_json: "{\"mu\":\"100\",\"rp\":\"62500\",\"rl\":\"50000\",\"rk\":\"1500\"}",
    },
    // Calendar / Dates
    OpInfo {
        name: "calc.date_diff",
        category: "calendar",
        summary: "Exact day difference between two ISO dates (YYYY-MM-DD)",
        params_json: "{\"from\":\"2026-01-01\",\"to\":\"2026-12-30\"}",
    },
    OpInfo {
        name: "calc.date_add",
        category: "calendar",
        summary: "Add signed days to an ISO date (YYYY-MM-DD) with exact leap-year handling",
        params_json: "{\"date\":\"2026-12-30\",\"days\":45}",
    },
    // Deterministic Rendering (PNG / SVG / N6 Schematics)
    OpInfo {
        name: "draw.canvas_png",
        category: "render",
        summary: "Render 2D vector primitives (rect, circle, ellipse, polygon, bezier, gradient, line, polyline, text, pixel) with alpha/gradients into RGBA PNG (returned as MCP image)",
        params_json: "{\"width\":400,\"height\":240,\"bg\":\"#ffffff\",\"shapes\":[{\"type\":\"rect\",\"x\":20,\"y\":20,\"w\":120,\"h\":80,\"color\":\"#2563eb\",\"fill\":true},{\"type\":\"text\",\"x\":30,\"y\":120,\"text\":\"TRIA\",\"color\":\"#111827\",\"scale\":3}]}",
    },
    OpInfo {
        name: "draw.plot_svg",
        category: "render",
        summary: "Plot a math expression or numeric data series into a crisp SVG vector chart with gridlines and legend",
        params_json: "{\"expr\":\"sin(x) * exp(-0.1 * x)\",\"x_min\":0,\"x_max\":20,\"title\":\"Damped Sine\"}",
    },
    OpInfo {
        name: "draw.plot_png",
        category: "render",
        summary: "Plot a math expression or numeric data series directly into an RGBA PNG (returned as MCP image)",
        params_json: "{\"expr\":\"sin(x)\",\"x_min\":-6.28,\"x_max\":6.28,\"title\":\"SIN(X)\"}",
    },
    OpInfo {
        name: "draw.n6_circuit_svg",
        category: "render",
        summary: "Evaluate and render an N6 ternary DAG circuit as a color-coded SVG schematic (-1=Blue, 0=Gray, +1=Orange)",
        params_json: "{\"inputs\":[1,-1],\"gates\":[{\"w\":[-1,0,0,1],\"in0\":0,\"in1\":1}]}",
    },
    OpInfo {
        name: "audio.info",
        category: "audio",
        summary: "List pure-math audio primitives, spatial room presets, and voice formant defaults",
        params_json: "{}",
    },
    OpInfo {
        name: "audio.synth_graph",
        category: "audio",
        summary: "Synthesize SFX, instruments, ambience, or per-person applause from JSON layers to stereo 16-bit WAV",
        params_json: "{\"duration_s\":1.5,\"room\":\"small_club_1932\",\"layers\":[{\"type\":\"sine\",\"freq_hz\":440,\"gain\":0.6}]}",
    },
    OpInfo {
        name: "audio.render_score",
        category: "audio",
        summary: "Render multi-track note list with instrument models, room reverb, optional vinyl crackle, and tanh limiter to WAV",
        params_json: "{\"room\":\"small_club_1932\",\"vinyl_crackle\":true,\"notes\":[{\"inst\":\"piano\",\"midi\":60,\"start_s\":0.0,\"dur_s\":0.5}]}",
    },
    OpInfo {
        name: "audio.tts_formant",
        category: "audio",
        summary: "Zero-weight Klatt/formant TTS for Japanese hiragana/romaji with F0, formant scale, jitter, shimmer, and HNR controls",
        params_json: "{\"text\":\"こんにちは\",\"voice\":\"female\",\"mora_per_sec\":7.0}",
    },
    OpInfo {
        name: "audio.analyze",
        category: "audio",
        summary: "Analyze a 16-bit PCM WAV (base64 or path) for peak/RMS dBFS, clipping, ZCR, spectral centroid, 4-band ratios, and F0",
        params_json: "{\"wav_base64\":\"...\"}",
    },
];

pub fn list_ops_json() -> JsonValue {
    let mut items = Vec::new();
    for op in OP_CATALOG {
        items.push(obj(vec![
            ("name", JsonValue::Str(op.name.to_string())),
            ("category", JsonValue::Str(op.category.to_string())),
            ("summary", JsonValue::Str(op.summary.to_string())),
        ]));
    }
    obj(vec![
        ("count", JsonValue::Int(OP_CATALOG.len() as i64)),
        ("ops", JsonValue::Array(items)),
    ])
}

pub fn schema_json(name: &str) -> Result<JsonValue, String> {
    for op in OP_CATALOG {
        if op.name == name {
            return Ok(obj(vec![
                ("name", JsonValue::Str(op.name.to_string())),
                ("category", JsonValue::Str(op.category.to_string())),
                ("summary", JsonValue::Str(op.summary.to_string())),
                ("example_params", JsonValue::Str(op.params_json.to_string())),
            ]));
        }
    }
    Err(format!("UNKNOWN_OP: '{}'", name))
}

// --- Helper extractors ---

fn req_str<'a>(args: &'a JsonValue, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("missing or non-string field '{}'", key))
}

fn req_i64(args: &JsonValue, key: &str) -> Result<i64, String> {
    args.get(key)
        .and_then(|v| v.as_i64())
        .ok_or_else(|| format!("missing or non-integer field '{}'", key))
}

fn req_f64(args: &JsonValue, key: &str) -> Result<f64, String> {
    args.get(key)
        .and_then(|v| v.as_f64())
        .ok_or_else(|| format!("missing or non-numeric field '{}'", key))
}

fn req_rat(args: &JsonValue, key: &str) -> Result<BigRat, String> {
    let s = args
        .get(key)
        .and_then(|v| v.as_num_str())
        .ok_or_else(|| format!("missing or non-rational field '{}'", key))?;
    BigRat::parse_str(&s)
}

fn req_bigint(args: &JsonValue, key: &str) -> Result<BigInt, String> {
    let s = args
        .get(key)
        .and_then(|v| v.as_num_str())
        .ok_or_else(|| format!("missing or non-integer field '{}'", key))?;
    BigInt::parse_str(&s)
}

fn parse_w4(v: &JsonValue) -> Result<[i8; 4], String> {
    let arr = v.as_array().ok_or_else(|| "field 'w' must be an array of 4 trits".to_string())?;
    if arr.len() != 4 {
        return Err(format!("field 'w' must have length 4, got {}", arr.len()));
    }
    let mut w = [0i8; 4];
    for i in 0..4 {
        let n = arr[i].as_i64().ok_or_else(|| format!("w[{}] must be an integer", i))?;
        w[i] = validate_trit(n)?;
    }
    Ok(w)
}

fn parse_interval_field(args: &JsonValue, key: &str) -> Result<Interval, String> {
    let arr = args
        .get(key)
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("field '{}' must be a 2-element array [lo, hi]", key))?;
    if arr.len() != 2 {
        return Err(format!("field '{}' must have length 2", key));
    }
    let lo = arr[0].as_f64().ok_or_else(|| format!("{}[0] must be a number", key))?;
    let hi = arr[1].as_f64().ok_or_else(|| format!("{}[1] must be a number", key))?;
    Interval::new(lo, hi)
}

fn parse_rat_matrix(args: &JsonValue, key: &str) -> Result<Vec<Vec<BigRat>>, String> {
    let rows = args
        .get(key)
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("field '{}' must be a 2D array", key))?;
    if rows.is_empty() {
        return Err(format!("matrix '{}' cannot be empty", key));
    }
    let mut mat = Vec::with_capacity(rows.len());
    let mut cols = 0usize;
    for (r_idx, r_val) in rows.iter().enumerate() {
        let row_arr = r_val.as_array().ok_or_else(|| format!("{}[{}] must be an array", key, r_idx))?;
        if r_idx == 0 {
            cols = row_arr.len();
            if cols == 0 {
                return Err(format!("matrix '{}' cannot have 0 columns", key));
            }
        } else if row_arr.len() != cols {
            return Err(format!("ragged matrix '{}': row {} has len {}, expected {}", key, r_idx, row_arr.len(), cols));
        }
        let mut row = Vec::with_capacity(cols);
        for (c_idx, cell) in row_arr.iter().enumerate() {
            let s = cell
                .as_num_str()
                .ok_or_else(|| format!("{}[{}][{}] must be number/string", key, r_idx, c_idx))?;
            row.push(BigRat::parse_str(&s)?);
        }
        mat.push(row);
    }
    Ok(mat)
}

fn parse_f64_vec(args: &JsonValue, key: &str) -> Result<Vec<f64>, String> {
    let arr = args
        .get(key)
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("field '{}' must be an array of numbers", key))?;
    let mut out = Vec::with_capacity(arr.len());
    for (i, v) in arr.iter().enumerate() {
        let x = v.as_f64().ok_or_else(|| format!("{}[{}] must be a number", key, i))?;
        if !x.is_finite() {
            return Err(format!("{}[{}] must be finite", key, i));
        }
        out.push(x);
    }
    Ok(out)
}

fn rat_result_obj(r: &BigRat, digits: usize) -> JsonValue {
    obj(vec![
        ("exact", JsonValue::Str(r.to_string())),
        ("decimal", JsonValue::Str(r.to_decimal_string(digits))),
        ("approx", JsonValue::Number(r.to_f64())),
        ("bound_kind", JsonValue::Str("EXACT_POINT".to_string())),
    ])
}

// --- Number theory helpers ---

fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    let mut i: u64 = 5;
    while i <= n / i {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i += 6;
    }
    true
}

fn prime_factors_u64(mut n: u64) -> Vec<(u64, u32)> {
    let mut out = Vec::new();
    let mut cnt = 0u32;
    while n % 2 == 0 {
        n /= 2;
        cnt += 1;
    }
    if cnt > 0 {
        out.push((2, cnt));
    }
    let mut d: u64 = 3;
    while d <= n / d {
        let mut c = 0u32;
        while n % d == 0 {
            n /= d;
            c += 1;
        }
        if c > 0 {
            out.push((d, c));
        }
        d += 2;
    }
    if n > 1 {
        out.push((n, 1));
    }
    out
}

fn mod_pow_u128(mut base: u128, mut exp: u128, modulus: u128) -> u128 {
    if modulus == 1 {
        return 0;
    }
    let mut res: u128 = 1;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            res = (res * base) % modulus;
        }
        exp >>= 1;
        base = (base * base) % modulus;
    }
    res
}

// --- Calendar helpers (Howard Hinnant's civil calendar algorithm) ---

fn is_leap_year(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if is_leap_year(y) { 29 } else { 28 },
        _ => 0,
    }
}

fn parse_iso_date(s: &str) -> Result<(i64, u32, u32), String> {
    let parts: Vec<&str> = s.trim().split('-').collect();
    if parts.len() != 3 {
        return Err(format!("invalid ISO date '{}' (expected YYYY-MM-DD)", s));
    }
    let y = parts[0].parse::<i64>().map_err(|_| format!("invalid year in '{}'", s))?;
    let m = parts[1].parse::<u32>().map_err(|_| format!("invalid month in '{}'", s))?;
    let d = parts[2].parse::<u32>().map_err(|_| format!("invalid day in '{}'", s))?;
    if m < 1 || m > 12 {
        return Err(format!("month out of range in '{}'", s));
    }
    let dim = days_in_month(y, m);
    if d < 1 || d > dim {
        return Err(format!("day out of range in '{}'", s));
    }
    Ok((y, m, d))
}

fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = (y_adj - era * 400) as u64;
    let m_adj = if m > 2 { m - 3 } else { m + 9 } as u64;
    let doy = (153 * m_adj + 2) / 5 + (d as u64) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + (doe as i64) - 719468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z_adj = z + 719468;
    let era = if z_adj >= 0 { z_adj } else { z_adj - 146096 } / 146097;
    let doe = (z_adj - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let y_out = if m <= 2 { y + 1 } else { y };
    (y_out, m, d)
}

fn weekday_name(days_since_epoch: i64) -> &'static str {
    // 1970-01-01 was Thursday
    let names = ["Thursday", "Friday", "Saturday", "Sunday", "Monday", "Tuesday", "Wednesday"];
    let idx = days_since_epoch.rem_euclid(7) as usize;
    names[idx]
}

// --- Main Dispatcher ---

pub fn run_op(op: &str, args: &JsonValue) -> Result<JsonValue, String> {
    match op {
        "calc.expr_exact" => {
            let expr = req_str(args, "expr")?;
            let digits = args.get("digits").and_then(|v| v.as_i64()).unwrap_or(20).clamp(0, 200) as usize;
            let mut vars = BTreeMap::new();
            if let Some(vmap) = args.get("vars").and_then(|v| v.as_object()) {
                for (k, v) in vmap {
                    let s = v.as_num_str().ok_or_else(|| format!("var '{}' must be number/string", k))?;
                    vars.insert(k.clone(), BigRat::parse_str(&s)?);
                }
            }
            let r = eval_expr_exact(expr, &vars)?;
            Ok(rat_result_obj(&r, digits))
        }
        "calc.expr_float" => {
            let expr = req_str(args, "expr")?;
            let mut vars = BTreeMap::new();
            if let Some(vmap) = args.get("vars").and_then(|v| v.as_object()) {
                for (k, v) in vmap {
                    let x = v.as_f64().ok_or_else(|| format!("var '{}' must be numeric", k))?;
                    vars.insert(k.clone(), x);
                }
            }
            let val = eval_expr_float(expr, &vars)?;
            Ok(obj(vec![
                ("value", JsonValue::Number(val)),
                ("bound_kind", JsonValue::Str("FLOAT64_APPROX".to_string())),
            ]))
        }
        "calc.rat_arith" => {
            let a = req_rat(args, "a")?;
            let b = req_rat(args, "b")?;
            let oper = req_str(args, "op")?;
            let digits = args.get("digits").and_then(|v| v.as_i64()).unwrap_or(20).clamp(0, 200) as usize;
            let r = match oper {
                "+" | "add" => a.add(&b),
                "-" | "sub" => a.sub(&b),
                "*" | "mul" => a.mul(&b),
                "/" | "div" => a.div(&b)?,
                "^" | "pow" => {
                    if !b.den.is_one() {
                        return Err("pow requires integer exponent".to_string());
                    }
                    let e = b.num.to_i64().ok_or_else(|| "exponent out of range".to_string())?;
                    if !(-10000..=10000).contains(&e) {
                        return Err("exponent magnitude exceeds limit (10000)".to_string());
                    }
                    a.pow_i32(e as i32)?
                }
                _ => return Err(format!("unknown rat_arith op '{}'", oper)),
            };
            Ok(rat_result_obj(&r, digits))
        }
        "calc.rat_decimal" => {
            let r = req_rat(args, "value")?;
            let digits = args.get("digits").and_then(|v| v.as_i64()).unwrap_or(30).clamp(0, 200) as usize;
            Ok(rat_result_obj(&r, digits))
        }
        "calc.interval_arith" => {
            let a = parse_interval_field(args, "a")?;
            let oper = req_str(args, "op")?;
            let res = match oper {
                "+" | "add" => a.add(&parse_interval_field(args, "b")?)?,
                "-" | "sub" => a.sub(&parse_interval_field(args, "b")?)?,
                "*" | "mul" => a.mul(&parse_interval_field(args, "b")?)?,
                "/" | "div" => a.div(&parse_interval_field(args, "b")?)?,
                "sqrt" => a.sqrt()?,
                "pow" => {
                    let n = req_i64(args, "n")?;
                    if n < 0 || n > 1000 {
                        return Err("interval pow requires 0 <= n <= 1000".to_string());
                    }
                    a.pow_u32(n as u32)?
                }
                _ => return Err(format!("unknown interval op '{}'", oper)),
            };
            Ok(obj(vec![
                ("lo", JsonValue::Number(res.lo)),
                ("hi", JsonValue::Number(res.hi)),
                ("midpoint", JsonValue::Number(res.midpoint())),
                ("width", JsonValue::Number(res.width())),
                ("contains_zero", JsonValue::Bool(res.contains_zero())),
                ("bound_kind", JsonValue::Str(res.kind.as_str().to_string())),
            ]))
        }
        "calc.tolerance_eval" => {
            let center = req_f64(args, "center")?;
            let abs_tol = if let Some(at) = args.get("abs_tol").and_then(|v| v.as_f64()) {
                at
            } else if let Some(pt) = args.get("pct_tol").and_then(|v| v.as_f64()) {
                center.abs() * (pt / 100.0)
            } else {
                return Err("provide either 'abs_tol' or 'pct_tol'".to_string());
            };
            let iv = Interval::from_center_tol(center, abs_tol)?;
            Ok(obj(vec![
                ("lo", JsonValue::Number(iv.lo)),
                ("hi", JsonValue::Number(iv.hi)),
                ("width", JsonValue::Number(iv.width())),
                ("contains_zero", JsonValue::Bool(iv.contains_zero())),
                ("bound_kind", JsonValue::Str(iv.kind.as_str().to_string())),
            ]))
        }
        "calc.unit_convert" => {
            let val = req_f64(args, "value")?;
            let from = req_str(args, "from")?;
            let to = req_str(args, "to")?;
            let (out, dim) = convert_unit(val, from, to)?;
            Ok(obj(vec![
                ("value", JsonValue::Number(out)),
                ("from", JsonValue::Str(from.to_string())),
                ("to", JsonValue::Str(to.to_string())),
                ("dimension", JsonValue::Str(dim)),
            ]))
        }
        "calc.n6_eval" => {
            let w = parse_w4(args.get("w").ok_or_else(|| "missing field 'w'".to_string())?)?;
            let a = validate_trit(req_i64(args, "a")?)?;
            let b = validate_trit(req_i64(args, "b")?)?;
            let y = n6_eval(w, a, b);
            Ok(obj(vec![
                ("output", JsonValue::Int(y as i64)),
                ("w_index", JsonValue::Int(w_to_idx(w) as i64)),
            ]))
        }
        "calc.n6_truth_table" => {
            let w = parse_w4(args.get("w").ok_or_else(|| "missing field 'w'".to_string())?)?;
            let tt = n6_truth_table(w);
            let mut rows = Vec::with_capacity(9);
            for (i, &(a, b)) in PAIRS.iter().enumerate() {
                rows.push(obj(vec![
                    ("a", JsonValue::Int(a as i64)),
                    ("b", JsonValue::Int(b as i64)),
                    ("y", JsonValue::Int(tt[i] as i64)),
                ]));
            }
            Ok(obj(vec![
                ("w_index", JsonValue::Int(w_to_idx(w) as i64)),
                ("table", JsonValue::Array(rows)),
            ]))
        }
        "calc.n6_complete_bases" => {
            let bases = find_complete_bases();
            let mut arr = Vec::with_capacity(bases.len());
            for w in &bases {
                arr.push(obj(vec![
                    ("w_index", JsonValue::Int(w_to_idx(*w) as i64)),
                    (
                        "w",
                        JsonValue::Array(vec![
                            JsonValue::Int(w[0] as i64),
                            JsonValue::Int(w[1] as i64),
                            JsonValue::Int(w[2] as i64),
                            JsonValue::Int(w[3] as i64),
                        ]),
                    ),
                ]));
            }
            Ok(obj(vec![
                ("total_configs", JsonValue::Int(81)),
                ("target_functions", JsonValue::Int(19683)),
                ("complete_basis_count", JsonValue::Int(bases.len() as i64)),
                ("bases", JsonValue::Array(arr)),
            ]))
        }
        "calc.n6_circuit" => {
            let in_arr = args
                .get("inputs")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing array 'inputs'".to_string())?;
            let mut inputs = Vec::with_capacity(in_arr.len());
            for (i, v) in in_arr.iter().enumerate() {
                let n = v.as_i64().ok_or_else(|| format!("inputs[{}] must be int", i))?;
                inputs.push(validate_trit(n)?);
            }
            let g_arr = args
                .get("gates")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing array 'gates'".to_string())?;
            let mut gates = Vec::with_capacity(g_arr.len());
            for (i, gv) in g_arr.iter().enumerate() {
                let w = parse_w4(gv.get("w").ok_or_else(|| format!("gates[{}] missing 'w'", i))?)?;
                let in0 = req_i64(gv, "in0")?;
                let in1 = req_i64(gv, "in1")?;
                if in0 < 0 || in1 < 0 {
                    return Err(format!("gates[{}] negative signal index", i));
                }
                gates.push(GateSpec {
                    w,
                    in0: in0 as usize,
                    in1: in1 as usize,
                });
            }
            let sigs = eval_circuit(&inputs, &gates)?;
            let out_val = sigs.last().copied().unwrap_or(0);
            Ok(obj(vec![
                ("output", JsonValue::Int(out_val as i64)),
                (
                    "signals",
                    JsonValue::Array(sigs.iter().map(|&x| JsonValue::Int(x as i64)).collect()),
                ),
            ]))
        }
        "calc.gcd_lcm" => {
            let a = req_bigint(args, "a")?;
            let b = req_bigint(args, "b")?;
            let g = BigInt::gcd(&a, &b);
            let l = if a.is_zero() || b.is_zero() {
                BigInt::zero()
            } else {
                let (q, _) = a.abs().div_rem(&g)?;
                q.mul(&b.abs())
            };
            Ok(obj(vec![
                ("gcd", JsonValue::Str(g.to_string())),
                ("lcm", JsonValue::Str(l.to_string())),
            ]))
        }
        "calc.prime_factors" => {
            let n = req_i64(args, "n")?;
            if n < 1 {
                return Err("n must be >= 1".to_string());
            }
            let factors = prime_factors_u64(n as u64);
            let arr = factors
                .into_iter()
                .map(|(p, e)| {
                    obj(vec![
                        ("prime", JsonValue::Int(p as i64)),
                        ("exp", JsonValue::Int(e as i64)),
                    ])
                })
                .collect();
            Ok(obj(vec![("n", JsonValue::Int(n)), ("factors", JsonValue::Array(arr))]))
        }
        "calc.is_prime" => {
            let n = req_i64(args, "n")?;
            let p = if n < 2 { false } else { is_prime_u64(n as u64) };
            Ok(obj(vec![("n", JsonValue::Int(n)), ("is_prime", JsonValue::Bool(p))]))
        }
        "calc.mod_pow" => {
            let base = req_i64(args, "base")?;
            let exp = req_i64(args, "exp")?;
            let modulus = req_i64(args, "mod")?;
            if exp < 0 || modulus <= 0 {
                return Err("mod_pow requires exp >= 0 and mod > 0".to_string());
            }
            let b_norm = base.rem_euclid(modulus) as u128;
            let res = mod_pow_u128(b_norm, exp as u128, modulus as u128);
            Ok(obj(vec![("result", JsonValue::Int(res as i64))]))
        }
        "calc.comb_perm" => {
            let n = req_i64(args, "n")?;
            let k = req_i64(args, "k")?;
            if n < 0 || k < 0 || k > n || n > 2000 {
                return Err("comb_perm requires 0 <= k <= n <= 2000".to_string());
            }
            let mut perm = BigInt::one();
            for i in 0..(k as u32) {
                perm = perm.mul_u32((n as u32) - i);
            }
            let mut kf = BigInt::one();
            for i in 2..=(k as u32) {
                kf = kf.mul_u32(i);
            }
            let (comb, _) = perm.div_rem(&kf)?;
            Ok(obj(vec![
                ("n", JsonValue::Int(n)),
                ("k", JsonValue::Int(k)),
                ("nCr", JsonValue::Str(comb.to_string())),
                ("nPr", JsonValue::Str(perm.to_string())),
            ]))
        }
        "calc.factorial" => {
            let n = req_i64(args, "n")?;
            if n < 0 || n > 2000 {
                return Err("factorial requires 0 <= n <= 2000".to_string());
            }
            let mut acc = BigInt::one();
            for k in 2..=(n as u32) {
                acc = acc.mul_u32(k);
            }
            Ok(obj(vec![
                ("n", JsonValue::Int(n)),
                ("value", JsonValue::Str(acc.to_string())),
            ]))
        }
        "calc.mat_mul_exact" => {
            let a = parse_rat_matrix(args, "a")?;
            let b = parse_rat_matrix(args, "b")?;
            let m = a.len();
            let k = a[0].len();
            if b.len() != k {
                return Err(format!("dimension mismatch: A is {}x{}, B is {}x{}", m, k, b.len(), b[0].len()));
            }
            let n = b[0].len();
            let mut c = vec![vec![BigRat::zero(); n]; m];
            for i in 0..m {
                for j in 0..n {
                    let mut sum = BigRat::zero();
                    for p in 0..k {
                        sum = sum.add(&a[i][p].mul(&b[p][j]));
                    }
                    c[i][j] = sum;
                }
            }
            let json_rows = c
                .iter()
                .map(|row| JsonValue::Array(row.iter().map(|x| JsonValue::Str(x.to_string())).collect()))
                .collect();
            Ok(obj(vec![
                ("rows", JsonValue::Int(m as i64)),
                ("cols", JsonValue::Int(n as i64)),
                ("matrix", JsonValue::Array(json_rows)),
            ]))
        }
        "calc.mat_det_exact" => {
            let mut m = parse_rat_matrix(args, "m")?;
            let n = m.len();
            if m[0].len() != n {
                return Err("determinant requires a square matrix".to_string());
            }
            let mut det = BigRat::one();
            let mut sign = 1i8;
            for col in 0..n {
                let mut pivot = None;
                for r in col..n {
                    if !m[r][col].is_zero() {
                        pivot = Some(r);
                        break;
                    }
                }
                let p = match pivot {
                    Some(idx) => idx,
                    None => {
                        return Ok(rat_result_obj(&BigRat::zero(), 20));
                    }
                };
                if p != col {
                    m.swap(col, p);
                    sign = -sign;
                }
                let pv = m[col][col].clone();
                det = det.mul(&pv);
                for r in (col + 1)..n {
                    if !m[r][col].is_zero() {
                        let factor = m[r][col].div(&pv)?;
                        for c in col..n {
                            let sub = factor.mul(&m[col][c]);
                            let updated = m[r][c].sub(&sub);
                            m[r][c] = updated;
                        }
                    }
                }
            }
            if sign < 0 {
                det = det.neg();
            }
            Ok(rat_result_obj(&det, 20))
        }
        "calc.mat_solve_exact" => {
            let a = parse_rat_matrix(args, "a")?;
            let n = a.len();
            if a[0].len() != n {
                return Err("matrix 'a' must be square".to_string());
            }
            let b_arr = args
                .get("b")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing vector 'b'".to_string())?;
            if b_arr.len() != n {
                return Err(format!("vector 'b' length {} != matrix size {}", b_arr.len(), n));
            }
            let mut aug = Vec::with_capacity(n);
            for i in 0..n {
                let mut row = a[i].clone();
                let bs = b_arr[i].as_num_str().ok_or_else(|| format!("b[{}] must be number/string", i))?;
                row.push(BigRat::parse_str(&bs)?);
                aug.push(row);
            }
            for col in 0..n {
                let mut pivot = None;
                for r in col..n {
                    if !aug[r][col].is_zero() {
                        pivot = Some(r);
                        break;
                    }
                }
                let p = pivot.ok_or_else(|| "SINGULAR_MATRIX: no unique solution".to_string())?;
                if p != col {
                    aug.swap(col, p);
                }
                let pv = aug[col][col].clone();
                for c in col..=n {
                    let scaled = aug[col][c].div(&pv)?;
                    aug[col][c] = scaled;
                }
                for r in 0..n {
                    if r != col && !aug[r][col].is_zero() {
                        let factor = aug[r][col].clone();
                        for c in col..=n {
                            let sub = factor.mul(&aug[col][c]);
                            let updated = aug[r][c].sub(&sub);
                            aug[r][c] = updated;
                        }
                    }
                }
            }
            let x_exact: Vec<JsonValue> = aug.iter().map(|r| JsonValue::Str(r[n].to_string())).collect();
            let x_approx: Vec<JsonValue> = aug.iter().map(|r| JsonValue::Number(r[n].to_f64())).collect();
            Ok(obj(vec![
                ("x_exact", JsonValue::Array(x_exact)),
                ("x_approx", JsonValue::Array(x_approx)),
            ]))
        }
        "calc.stats_summary" => {
            let mut vals = parse_f64_vec(args, "values")?;
            if vals.is_empty() {
                return Err("values cannot be empty".to_string());
            }
            let n = vals.len();
            let sum: f64 = vals.iter().sum();
            let mean = sum / (n as f64);
            let var_pop = vals.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n as f64);
            let var_sample = if n > 1 {
                vals.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / ((n - 1) as f64)
            } else {
                0.0
            };
            vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let median = if n % 2 == 1 {
                vals[n / 2]
            } else {
                0.5 * (vals[n / 2 - 1] + vals[n / 2])
            };
            Ok(obj(vec![
                ("count", JsonValue::Int(n as i64)),
                ("sum", JsonValue::Number(sum)),
                ("mean", JsonValue::Number(mean)),
                ("median", JsonValue::Number(median)),
                ("min", JsonValue::Number(vals[0])),
                ("max", JsonValue::Number(vals[n - 1])),
                ("var_pop", JsonValue::Number(var_pop)),
                ("stdev_pop", JsonValue::Number(var_pop.sqrt())),
                ("var_sample", JsonValue::Number(var_sample)),
                ("stdev_sample", JsonValue::Number(var_sample.sqrt())),
            ]))
        }
        "calc.linear_regression" => {
            let xs = parse_f64_vec(args, "x")?;
            let ys = parse_f64_vec(args, "y")?;
            if xs.len() != ys.len() || xs.len() < 2 {
                return Err("x and y must have equal length >= 2".to_string());
            }
            let n = xs.len() as f64;
            let mx: f64 = xs.iter().sum::<f64>() / n;
            let my: f64 = ys.iter().sum::<f64>() / n;
            let mut sxx = 0.0;
            let mut sxy = 0.0;
            let mut syy = 0.0;
            for i in 0..xs.len() {
                let dx = xs[i] - mx;
                let dy = ys[i] - my;
                sxx += dx * dx;
                sxy += dx * dy;
                syy += dy * dy;
            }
            if sxx == 0.0 {
                return Err("DEGENERATE_INPUT: zero variance in x".to_string());
            }
            let slope = sxy / sxx;
            let intercept = my - slope * mx;
            let r2 = if syy == 0.0 { 1.0 } else { (sxy * sxy) / (sxx * syy) };
            Ok(obj(vec![
                ("slope", JsonValue::Number(slope)),
                ("intercept", JsonValue::Number(intercept)),
                ("r2", JsonValue::Number(r2)),
            ]))
        }
        "calc.ohm_power" => {
            let v_opt = args.get("v").and_then(|x| x.as_f64());
            let i_opt = args.get("i").and_then(|x| x.as_f64());
            let r_opt = args.get("r").and_then(|x| x.as_f64());
            let p_opt = args.get("p").and_then(|x| x.as_f64());
            let (v, i, r, p) = match (v_opt, i_opt, r_opt, p_opt) {
                (Some(v), Some(i), None, None) => {
                    if i == 0.0 { return Err("current cannot be zero for R=V/I".to_string()); }
                    (v, i, v / i, v * i)
                }
                (Some(v), None, Some(r), None) => {
                    if r == 0.0 { return Err("resistance cannot be zero".to_string()); }
                    let i = v / r;
                    (v, i, r, v * i)
                }
                (Some(v), None, None, Some(p)) => {
                    if v == 0.0 { return Err("voltage cannot be zero".to_string()); }
                    let i = p / v;
                    if i == 0.0 { return Err("derived current is zero".to_string()); }
                    (v, i, v / i, p)
                }
                (None, Some(i), Some(r), None) => {
                    let v = i * r;
                    (v, i, r, v * i)
                }
                (None, Some(i), None, Some(p)) => {
                    if i == 0.0 { return Err("current cannot be zero".to_string()); }
                    let v = p / i;
                    (v, i, v / i, p)
                }
                (None, None, Some(r), Some(p)) => {
                    if r <= 0.0 || p < 0.0 { return Err("requires r > 0 and p >= 0".to_string()); }
                    let v = (p * r).sqrt();
                    let i = (p / r).sqrt();
                    (v, i, r, p)
                }
                _ => return Err("provide exactly two of: v, i, r, p".to_string()),
            };
            Ok(obj(vec![
                ("v", JsonValue::Number(v)),
                ("i", JsonValue::Number(i)),
                ("r", JsonValue::Number(r)),
                ("p", JsonValue::Number(p)),
            ]))
        }
        "calc.resistors_parallel" => {
            let arr = args
                .get("r")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "missing array 'r'".to_string())?;
            if arr.is_empty() {
                return Err("array 'r' cannot be empty".to_string());
            }
            let one = BigRat::one();
            let mut inv_sum = BigRat::zero();
            for (i, item) in arr.iter().enumerate() {
                let s = item.as_num_str().ok_or_else(|| format!("r[{}] must be number/string", i))?;
                let rv = BigRat::parse_str(&s)?;
                if rv.num.sign <= 0 {
                    return Err(format!("r[{}] must be > 0", i));
                }
                inv_sum = inv_sum.add(&one.div(&rv)?);
            }
            let req = one.div(&inv_sum)?;
            Ok(rat_result_obj(&req, 20))
        }
        "calc.voltage_divider" => {
            let vin = req_rat(args, "vin")?;
            let r1 = req_rat(args, "r1")?;
            let r2 = req_rat(args, "r2")?;
            let denom = r1.add(&r2);
            if denom.is_zero() {
                return Err("r1 + r2 cannot be zero".to_string());
            }
            let ratio = r2.div(&denom)?;
            let vout = vin.mul(&ratio);
            Ok(obj(vec![
                ("vout_exact", JsonValue::Str(vout.to_string())),
                ("vout_approx", JsonValue::Number(vout.to_f64())),
                ("ratio_exact", JsonValue::Str(ratio.to_string())),
                ("ratio_approx", JsonValue::Number(ratio.to_f64())),
            ]))
        }
        "calc.rc_filter" => {
            let r = req_f64(args, "r")?;
            let c = req_f64(args, "c")?;
            if r <= 0.0 || c <= 0.0 {
                return Err("r and c must be > 0".to_string());
            }
            let tau = r * c;
            let fc = 1.0 / (2.0 * std::f64::consts::PI * tau);
            let mut pairs = vec![
                ("tau_s", JsonValue::Number(tau)),
                ("fc_hz", JsonValue::Number(fc)),
            ];
            if let Some(f) = args.get("f").and_then(|v| v.as_f64()) {
                if f < 0.0 {
                    return Err("frequency f must be >= 0".to_string());
                }
                let ratio = f / fc;
                let lp_mag = 1.0 / (1.0 + ratio * ratio).sqrt();
                let lp_db = 20.0 * lp_mag.log10();
                let lp_phase_deg = -(ratio.atan()) * (180.0 / std::f64::consts::PI);
                pairs.push(("lp_gain", JsonValue::Number(lp_mag)));
                pairs.push(("lp_gain_db", JsonValue::Number(lp_db)));
                pairs.push(("lp_phase_deg", JsonValue::Number(lp_phase_deg)));
            }
            Ok(obj(pairs))
        }
        "calc.db_convert" => {
            let mode = req_str(args, "mode")?;
            let val = req_f64(args, "value")?;
            let out = match mode {
                "power_to_db" => {
                    if val <= 0.0 { return Err("ratio must be > 0".to_string()); }
                    10.0 * val.log10()
                }
                "amp_to_db" => {
                    if val <= 0.0 { return Err("ratio must be > 0".to_string()); }
                    20.0 * val.log10()
                }
                "db_to_power" => 10.0f64.powf(val / 10.0),
                "db_to_amp" => 10.0f64.powf(val / 20.0),
                _ => return Err("mode must be power_to_db, amp_to_db, db_to_power, or db_to_amp".to_string()),
            };
            Ok(obj(vec![
                ("mode", JsonValue::Str(mode.to_string())),
                ("result", JsonValue::Number(out)),
            ]))
        }
        "calc.triode_gain" => {
            // Av = -mu * Rl / (rp + Rl + (mu + 1) * Rk)
            let mu = req_rat(args, "mu")?;
            let rp = req_rat(args, "rp")?;
            let rl = req_rat(args, "rl")?;
            let rk = args
                .get("rk")
                .and_then(|v| v.as_num_str())
                .map(|s| BigRat::parse_str(&s))
                .transpose()?
                .unwrap_or_else(BigRat::zero);
            let num = mu.neg().mul(&rl);
            let den = rp.add(&rl).add(&mu.add(&BigRat::one()).mul(&rk));
            let av = num.div(&den)?;
            Ok(rat_result_obj(&av, 20))
        }
        "calc.date_diff" => {
            let (y1, m1, d1) = parse_iso_date(req_str(args, "from")?)?;
            let (y2, m2, d2) = parse_iso_date(req_str(args, "to")?)?;
            let z1 = days_from_civil(y1, m1, d1);
            let z2 = days_from_civil(y2, m2, d2);
            Ok(obj(vec![
                ("days", JsonValue::Int(z2 - z1)),
                ("from_weekday", JsonValue::Str(weekday_name(z1).to_string())),
                ("to_weekday", JsonValue::Str(weekday_name(z2).to_string())),
            ]))
        }
        "calc.date_add" => {
            let (y, m, d) = parse_iso_date(req_str(args, "date")?)?;
            let delta = req_i64(args, "days")?;
            let z = days_from_civil(y, m, d) + delta;
            let (ny, nm, nd) = civil_from_days(z);
            Ok(obj(vec![
                ("date", JsonValue::Str(format!("{:04}-{:02}-{:02}", ny, nm, nd))),
                ("weekday", JsonValue::Str(weekday_name(z).to_string())),
            ]))
        }
        "draw.canvas_png" => op_draw_canvas_png(args),
        "draw.plot_svg" => op_draw_plot_svg(args),
        "draw.plot_png" => op_draw_plot_png(args),
        "draw.n6_circuit_svg" => op_draw_n6_circuit_svg(args),
        "audio.info" => op_audio_info(args),
        "audio.synth_graph" => op_audio_synth_graph(args),
        "audio.render_score" => op_audio_render_score(args),
        "audio.tts_formant" => op_audio_tts_formant(args),
        "audio.analyze" => op_audio_analyze(args),
        _ => Err(format!("UNKNOWN_OP: '{}'", op)),
    }
}

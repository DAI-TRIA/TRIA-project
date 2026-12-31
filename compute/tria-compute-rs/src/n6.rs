// Universal Ternary Logical Element N6 (EDMC 4-feature x 4-trit coefficient)
// Reference: TRIA / SLLM-007 P01 specification.
// Inputs a, b in {-1, 0, +1}
// Features:
//   E(a, b) = +1 if a == b else -1
//   D(a, b) = sign(a - b)
//   M(a, b) = 0 if |a-b|==0, -1 if |a-b|==1, +1 if |a-b|==2
//   C(a, b) = sign(a + b)
// Output:
//   F_w(a, b) = sign(w_E*E + w_D*D + w_M*M + w_C*C), w_j in {-1, 0, +1}

pub const PAIRS: [(i8, i8); 9] = [
    (-1, -1), (-1, 0), (-1, 1),
    (0, -1),  (0, 0),  (0, 1),
    (1, -1),  (1, 0),  (1, 1),
];

pub fn validate_trit(v: i64) -> Result<i8, String> {
    match v {
        -1 | 0 | 1 => Ok(v as i8),
        _ => Err(format!("invalid trit value {} (expected -1, 0, or 1)", v)),
    }
}

pub fn n6_eval(w: [i8; 4], a: i8, b: i8) -> i8 {
    let e: i8 = if a == b { 1 } else { -1 };
    let d: i8 = (a - b).signum();
    let m: i8 = match (a - b).abs() {
        0 => 0,
        1 => -1,
        _ => 1,
    };
    let c: i8 = (a + b).signum();
    let s: i8 = w[0] * e + w[1] * d + w[2] * m + w[3] * c;
    s.signum()
}

pub fn n6_truth_table(w: [i8; 4]) -> [i8; 9] {
    let mut out = [0i8; 9];
    for (i, &(a, b)) in PAIRS.iter().enumerate() {
        out[i] = n6_eval(w, a, b);
    }
    out
}

pub fn idx_to_w(idx: usize) -> [i8; 4] {
    let mut x = idx;
    let mut w = [0i8; 4];
    for i in (0..4).rev() {
        w[i] = (x % 3) as i8 - 1;
        x /= 3;
    }
    w
}

pub fn w_to_idx(w: [i8; 4]) -> usize {
    let mut idx = 0usize;
    for &c in &w {
        idx = idx * 3 + ((c + 1) as usize);
    }
    idx
}

fn encode_func(tt: &[i8; 9]) -> usize {
    let mut code = 0usize;
    for &v in tt {
        code = code * 3 + ((v + 1) as usize);
    }
    code
}

fn chunks_of_code(code: usize) -> [u8; 3] {
    [
        (code / 729) as u8,
        ((code / 27) % 27) as u8,
        (code % 27) as u8,
    ]
}

// Exhaustively computes the closure of a single fixed N6 configuration under unconstrained
// finite composition starting from the two projections f_a(a,b)=a and f_b(a,b)=b (no external constants).
//
// Functions are stored as three base-27 chunks (three truth-table entries each).
// For a fixed w, chunk composition is a 27x27 lookup table, so combining two
// functions takes three lookups instead of nine entry-wise evaluations. The
// queue order also matters: function k is combined with every function up to k,
// which covers each unordered pair exactly once (when the later of the pair is
// reached) and lets newly discovered functions be used without waiting for a
// whole BFS layer to finish. The generated set is unchanged.
pub fn closure_size_single_w(w: [i8; 4]) -> usize {
    const FUNC_COUNT: usize = 19683; // 3^9
    let tt_w = n6_truth_table(w);

    // combine_chunk[a][b]: apply F_w entry-wise to two 3-entry chunks.
    let mut combine_chunk = [[0u8; 27]; 27];
    for (a, row) in combine_chunk.iter_mut().enumerate() {
        let da = [a / 9, (a / 3) % 3, a % 3];
        for (b, cell) in row.iter_mut().enumerate() {
            let db = [b / 9, (b / 3) % 3, b % 3];
            let mut code = 0usize;
            for p in 0..3 {
                code = code * 3 + ((tt_w[da[p] * 3 + db[p]] + 1) as usize);
            }
            *cell = code as u8;
        }
    }

    let proj_a: [i8; 9] = [-1, -1, -1, 0, 0, 0, 1, 1, 1];
    let proj_b: [i8; 9] = [-1, 0, 1, -1, 0, 1, -1, 0, 1];

    let mut seen = vec![false; FUNC_COUNT];
    let mut funcs: Vec<[u8; 3]> = Vec::new();
    for proj in [proj_a, proj_b] {
        let code = encode_func(&proj);
        seen[code] = true;
        funcs.push(chunks_of_code(code));
    }

    let combine = |x: [u8; 3], y: [u8; 3]| -> usize {
        (combine_chunk[x[0] as usize][y[0] as usize] as usize) * 729
            + (combine_chunk[x[1] as usize][y[1] as usize] as usize) * 27
            + (combine_chunk[x[2] as usize][y[2] as usize] as usize)
    };

    let mut k = 0usize;
    while k < funcs.len() {
        let fk = funcs[k];
        for j in 0..=k {
            let fj = funcs[j];
            let c1 = combine(fk, fj);
            if !seen[c1] {
                seen[c1] = true;
                funcs.push(chunks_of_code(c1));
                if funcs.len() == FUNC_COUNT {
                    return FUNC_COUNT;
                }
            }
            if j != k {
                let c2 = combine(fj, fk);
                if !seen[c2] {
                    seen[c2] = true;
                    funcs.push(chunks_of_code(c2));
                    if funcs.len() == FUNC_COUNT {
                        return FUNC_COUNT;
                    }
                }
            }
        }
        k += 1;
    }
    funcs.len()
}

pub fn find_complete_bases() -> Vec<[i8; 4]> {
    // The exhaustive search is a pure function of the N6 definition, so cache
    // it for the life of the process (matters for repeated MCP calls).
    static CACHE: std::sync::OnceLock<Vec<[i8; 4]>> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            let mut bases = Vec::new();
            for idx in 0..81 {
                let w = idx_to_w(idx);
                if closure_size_single_w(w) == 19683 {
                    bases.push(w);
                }
            }
            bases
        })
        .clone()
}

#[derive(Debug, Clone)]
pub struct GateSpec {
    pub w: [i8; 4],
    pub in0: usize,
    pub in1: usize,
}

// Evaluates a feedforward DAG of N6 gates given initial input signals.
// Signal indices 0..inputs.len() are primary inputs; gate k writes to inputs.len() + k.
pub fn eval_circuit(inputs: &[i8], gates: &[GateSpec]) -> Result<Vec<i8>, String> {
    let mut sigs: Vec<i8> = inputs.to_vec();
    for (k, g) in gates.iter().enumerate() {
        if g.in0 >= sigs.len() || g.in1 >= sigs.len() {
            return Err(format!(
                "gate {} references out-of-range signal ({}, {}) with {} signals available",
                k, g.in0, g.in1, sigs.len()
            ));
        }
        let y = n6_eval(g.w, sigs[g.in0], sigs[g.in1]);
        sigs.push(y);
    }
    Ok(sigs)
}

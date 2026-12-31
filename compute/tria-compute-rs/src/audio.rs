// TRIA Compute RS - Zero-dependency pure-math audio synthesis, spatial FX, formant TTS, and analysis.
// License: Apache-2.0 (Copyright 2026 DAI0654-TRIA)
// Zero external crates, zero unsafe.

use std::f64::consts::PI;
use std::fs;

use crate::json::{obj, JsonValue};
use crate::render::{decode_base64, encode_base64};

const DEFAULT_SR: u32 = 44100;
const MAX_DURATION_S: f64 = 120.0;
const MAX_LAYERS: usize = 64;
const MAX_NOTES: usize = 8192;

// Deterministic PRNG (xorshift64*) for reproducible noise, applause, and jitter.
struct Rng64 {
    state: u64,
}

impl Rng64 {
    fn new(seed: u64) -> Self {
        let s = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
        Self { state: s }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    fn next_signed(&mut self) -> f64 {
        self.next_f64() * 2.0 - 1.0
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }
}

// Paul Kellet pink noise approximation (lightweight, zero heap).
struct PinkNoise {
    b0: f64,
    b1: f64,
    b2: f64,
    b3: f64,
    b4: f64,
    b5: f64,
    b6: f64,
}

impl PinkNoise {
    fn new() -> Self {
        Self { b0: 0.0, b1: 0.0, b2: 0.0, b3: 0.0, b4: 0.0, b5: 0.0, b6: 0.0 }
    }

    fn next(&mut self, white: f64) -> f64 {
        self.b0 = 0.99886 * self.b0 + white * 0.0555179;
        self.b1 = 0.99332 * self.b1 + white * 0.0750759;
        self.b2 = 0.96900 * self.b2 + white * 0.1538520;
        self.b3 = 0.86650 * self.b3 + white * 0.3104856;
        self.b4 = 0.55000 * self.b4 + white * 0.5329522;
        self.b5 = -0.7616 * self.b5 - white * 0.0168980;
        let out = self.b0 + self.b1 + self.b2 + self.b3 + self.b4 + self.b5 + self.b6 + white * 0.5362;
        self.b6 = white * 0.115926;
        out * 0.11
    }
}

// Biquad filter (Robert Bristow-Johnson Audio EQ Cookbook).
#[derive(Clone)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Biquad {
    fn bypass() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 }
    }

    fn lowpass(sr: f64, freq: f64, q: f64) -> Self {
        let f = freq.clamp(10.0, sr * 0.48);
        let qv = q.max(0.1);
        let w0 = 2.0 * PI * f / sr;
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * qv);
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 - cos_w) * 0.5) / a0,
            b1: (1.0 - cos_w) / a0,
            b2: ((1.0 - cos_w) * 0.5) / a0,
            a1: (-2.0 * cos_w) / a0,
            a2: (1.0 - alpha) / a0,
            x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0,
        }
    }

    fn highpass(sr: f64, freq: f64, q: f64) -> Self {
        let f = freq.clamp(10.0, sr * 0.48);
        let qv = q.max(0.1);
        let w0 = 2.0 * PI * f / sr;
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * qv);
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + cos_w) * 0.5) / a0,
            b1: (-(1.0 + cos_w)) / a0,
            b2: ((1.0 + cos_w) * 0.5) / a0,
            a1: (-2.0 * cos_w) / a0,
            a2: (1.0 - alpha) / a0,
            x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0,
        }
    }

    fn bandpass(sr: f64, freq: f64, q: f64) -> Self {
        let f = freq.clamp(10.0, sr * 0.48);
        let qv = q.max(0.1);
        let w0 = 2.0 * PI * f / sr;
        let cos_w = w0.cos();
        let alpha = w0.sin() / (2.0 * qv);
        let a0 = 1.0 + alpha;
        Self {
            b0: alpha / a0,
            b1: 0.0,
            b2: -alpha / a0,
            a1: (-2.0 * cos_w) / a0,
            a2: (1.0 - alpha) / a0,
            x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0,
        }
    }

    fn set_bandpass(&mut self, sr: f64, freq: f64, q: f64) {
        let next = Self::bandpass(sr, freq, q);
        self.b0 = next.b0;
        self.b1 = next.b1;
        self.b2 = next.b2;
        self.a1 = next.a1;
        self.a2 = next.a2;
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}

fn midi_to_hz(midi: f64) -> f64 {
    440.0 * 2.0f64.powf((midi - 69.0) / 12.0)
}

fn equal_power_pan(pan: f64) -> (f64, f64) {
    let p = pan.clamp(-1.0, 1.0);
    let theta = (p + 1.0) * (PI * 0.25);
    (theta.cos(), theta.sin())
}

fn adsr_env(t: f64, dur: f64, a_s: f64, d_s: f64, s_lvl: f64, r_s: f64) -> f64 {
    if t < 0.0 {
        return 0.0;
    }
    let a = a_s.max(0.0005);
    let d = d_s.max(0.0005);
    let r = r_s.max(0.0005);
    let s = s_lvl.clamp(0.0, 1.0);
    if t < a {
        t / a
    } else if t < a + d {
        let u = (t - a) / d;
        1.0 + (s - 1.0) * u
    } else if t < dur {
        s
    } else if t < dur + r {
        let u = (t - dur) / r;
        let end_amp = if dur < a {
            dur / a
        } else if dur < a + d {
            1.0 + (s - 1.0) * ((dur - a) / d)
        } else {
            s
        };
        end_amp * (1.0 - u)
    } else {
        0.0
    }
}

fn soft_limit_normalize(left: &mut [f64], right: &mut [f64], drive: f64, target_db: f64) -> f64 {
    let d = drive.clamp(0.1, 8.0);
    let norm = d.tanh().max(1e-6);
    let mut peak = 0.0f64;
    for i in 0..left.len() {
        let l = (left[i] * d).tanh() / norm;
        let r = (right[i] * d).tanh() / norm;
        left[i] = l;
        right[i] = r;
        let ap = l.abs().max(r.abs());
        if ap > peak {
            peak = ap;
        }
    }
    let pre_peak = peak;
    if peak > 1e-6 {
        let target = 10.0f64.powf(target_db / 20.0);
        let gain = target / peak;
        for i in 0..left.len() {
            left[i] *= gain;
            right[i] *= gain;
        }
    }
    pre_peak
}

// Room / Reverb presets from TRIA Acoustic Atlas v2.2.0.
struct RoomPreset {
    id: &'static str,
    pre_delay_ms: f64,
    rt60_s: f64,
    damp_lp_hz: f64,
    default_wet: f64,
}

const ROOM_PRESETS: &[RoomPreset] = &[
    RoomPreset { id: "dry", pre_delay_ms: 0.0, rt60_s: 0.0, damp_lp_hz: 8500.0, default_wet: 0.0 },
    RoomPreset { id: "dry_booth", pre_delay_ms: 5.0, rt60_s: 0.18, damp_lp_hz: 8500.0, default_wet: 0.08 },
    RoomPreset { id: "small_club_1932", pre_delay_ms: 18.0, rt60_s: 0.65, damp_lp_hz: 5800.0, default_wet: 0.20 },
    RoomPreset { id: "live_house", pre_delay_ms: 22.0, rt60_s: 1.05, damp_lp_hz: 6200.0, default_wet: 0.24 },
    RoomPreset { id: "concert_hall", pre_delay_ms: 38.0, rt60_s: 2.10, damp_lp_hz: 5200.0, default_wet: 0.34 },
    RoomPreset { id: "cathedral", pre_delay_ms: 55.0, rt60_s: 3.80, damp_lp_hz: 4200.0, default_wet: 0.45 },
    RoomPreset { id: "cave_tunnel", pre_delay_ms: 45.0, rt60_s: 3.00, damp_lp_hz: 3600.0, default_wet: 0.48 },
];

fn find_room(name: &str) -> &'static RoomPreset {
    for p in ROOM_PRESETS {
        if p.id == name {
            return p;
        }
    }
    &ROOM_PRESETS[0]
}

// Lightweight stereo feedback delay network (4 decorrelated combs + wet HPF 250 Hz / LPF).
fn apply_room_reverb(left: &mut [f64], right: &mut [f64], sr: u32, room: &RoomPreset, wet_override: Option<f64>) {
    let wet = wet_override.unwrap_or(room.default_wet).clamp(0.0, 1.0);
    if wet <= 1e-4 || room.rt60_s <= 0.01 {
        return;
    }
    let srf = sr as f64;
    let n = left.len();
    let comb_ms = [29.7, 37.1, 41.1, 43.7];
    let pre_n = ((room.pre_delay_ms * 0.001) * srf) as usize;
    let mut wet_l = vec![0.0f64; n];
    let mut wet_r = vec![0.0f64; n];

    for (ci, &cms) in comb_ms.iter().enumerate() {
        let delay = ((cms * 0.001) * srf).max(16.0) as usize;
        let fb = 10.0f64.powf(-3.0 * (cms * 0.001) / room.rt60_s).clamp(0.1, 0.90);
        let mut buf = vec![0.0f64; delay];
        let mut idx = 0usize;
        for i in 0..n {
            let src = if i >= pre_n {
                if ci % 2 == 0 { left[i - pre_n] } else { right[i - pre_n] }
            } else {
                0.0
            };
            let y = buf[idx];
            buf[idx] = src + y * fb;
            idx += 1;
            if idx >= delay {
                idx = 0;
            }
            if ci % 2 == 0 {
                wet_l[i] += y * 0.5;
                wet_r[i] += y * 0.25;
            } else {
                wet_r[i] += y * 0.5;
                wet_l[i] += y * 0.25;
            }
        }
    }

    // Atlas rule: HPF wet return at 250 Hz and LPF at room damping frequency to prevent mud.
    let mut hp_l = Biquad::highpass(srf, 250.0, 0.707);
    let mut hp_r = Biquad::highpass(srf, 250.0, 0.707);
    let mut lp_l = Biquad::lowpass(srf, room.damp_lp_hz, 0.707);
    let mut lp_r = Biquad::lowpass(srf, room.damp_lp_hz, 0.707);

    let dry = 1.0 - wet * 0.35;
    for i in 0..n {
        let wl = lp_l.process(hp_l.process(wet_l[i]));
        let wr = lp_r.process(hp_r.process(wet_r[i]));
        left[i] = left[i] * dry + wl * wet;
        right[i] = right[i] * dry + wr * wet;
    }
}

// Pure-std 16-bit PCM stereo WAV encoder (44-byte RIFF header + interleaved i16 data).
pub fn encode_wav_stereo_i16(sr: u32, left: &[f64], right: &[f64]) -> Vec<u8> {
    let n_frames = left.len().min(right.len());
    let data_bytes = (n_frames * 4) as u32;
    let riff_size = 36u32.saturating_add(data_bytes);
    let mut out = Vec::with_capacity(44 + n_frames * 4);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes());  // PCM format
    out.extend_from_slice(&2u16.to_le_bytes());  // Stereo
    out.extend_from_slice(&sr.to_le_bytes());
    let byte_rate = sr * 4;
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());  // Block align
    out.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for i in 0..n_frames {
        let li = (left[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
        let ri = (right[i].clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&li.to_le_bytes());
        out.extend_from_slice(&ri.to_le_bytes());
    }
    out
}

// Pure-std WAV decoder (supports 16-bit PCM mono/stereo).
fn decode_wav_pcm(bytes: &[u8]) -> Result<(u32, u16, Vec<f64>, Vec<f64>), String> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("invalid WAV header".to_string());
    }
    let mut pos = 12usize;
    let mut sr = 44100u32;
    let mut channels = 1u16;
    let mut bits = 16u16;
    let mut audio_fmt = 1u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let sz = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]) as usize;
        pos += 8;
        if pos + sz > bytes.len() {
            break;
        }
        let chunk = &bytes[pos..pos + sz];
        if id == b"fmt " && sz >= 16 {
            audio_fmt = u16::from_le_bytes([chunk[0], chunk[1]]);
            channels = u16::from_le_bytes([chunk[2], chunk[3]]);
            sr = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
            bits = u16::from_le_bytes([chunk[14], chunk[15]]);
        } else if id == b"data" {
            data_slice = Some(chunk);
        }
        pos += sz + (sz & 1);
    }

    if audio_fmt != 1 || bits != 16 || (channels != 1 && channels != 2) {
        return Err(format!(
            "unsupported WAV format (fmt={}, bits={}, ch={}); expected 16-bit PCM mono/stereo",
            audio_fmt, bits, channels
        ));
    }
    let data = data_slice.ok_or_else(|| "WAV missing data chunk".to_string())?;
    let frame_bytes = (channels as usize) * 2;
    let n_frames = data.len() / frame_bytes;
    let mut left = Vec::with_capacity(n_frames);
    let mut right = Vec::with_capacity(n_frames);
    for i in 0..n_frames {
        let off = i * frame_bytes;
        let l = i16::from_le_bytes([data[off], data[off + 1]]) as f64 / 32768.0;
        let r = if channels == 2 {
            i16::from_le_bytes([data[off + 2], data[off + 3]]) as f64 / 32768.0
        } else {
            l
        };
        left.push(l);
        right.push(r);
    }
    Ok((sr, channels, left, right))
}

fn osc_sample(kind: &str, phase: f64, duty: f64, fm_ratio: f64, fm_index: f64, white: f64, pink: f64, brown: f64) -> f64 {
    let p = phase.rem_euclid(1.0);
    match kind {
        "sine" => (2.0 * PI * p).sin(),
        "tri" | "triangle" => 1.0 - 4.0 * (p - 0.5).abs(),
        "saw" | "sawtooth" => 2.0 * p - 1.0,
        "square" => if p < 0.5 { 1.0 } else { -1.0 },
        "pulse" => if p < duty.clamp(0.05, 0.95) { 1.0 } else { -1.0 },
        "fm" | "fm_2op" => {
            let m = (2.0 * PI * p * fm_ratio).sin() * fm_index;
            (2.0 * PI * p + m).sin()
        }
        "noise" | "noise_white" => white,
        "noise_pink" => pink,
        "noise_brown" => brown,
        _ => (2.0 * PI * p).sin(),
    }
}

fn get_f64(v: &JsonValue, key: &str, default: f64) -> f64 {
    v.get(key).and_then(|x| x.as_f64()).unwrap_or(default)
}

fn get_str<'a>(v: &'a JsonValue, key: &str, default: &'a str) -> &'a str {
    v.get(key).and_then(|x| x.as_str()).unwrap_or(default)
}

fn synth_karplus_strong(out: &mut [f64], sr: f64, freq: f64, damping: f64, rng: &mut Rng64) {
    let delay = (sr / freq.max(20.0)).round().max(2.0) as usize;
    let mut buf = vec![0.0f64; delay];
    for s in buf.iter_mut() {
        *s = rng.next_signed();
    }
    let mut idx = 0usize;
    let damp = damping.clamp(0.90, 0.9995);
    for sample in out.iter_mut() {
        let next_idx = (idx + 1) % delay;
        let cur = buf[idx];
        let avg = 0.5 * (cur + buf[next_idx]) * damp;
        buf[idx] = avg;
        idx = next_idx;
        *sample = cur;
    }
}

fn synth_crowd_applause(left: &mut [f64], right: &mut [f64], sr: f64, start_s: f64, dur_s: f64, n_people: usize, gain: f64, rng: &mut Rng64) {
    let total_n = left.len();
    let end_s = start_s + dur_s;
    let people = n_people.clamp(1, 48);
    for _ in 0..people {
        let p_start = start_s + rng.range(0.0, (dur_s * 0.25).min(0.8));
        let p_end = end_s - rng.range(0.0, (dur_s * 0.30).min(1.2));
        if p_end <= p_start + 0.2 {
            continue;
        }
        // Real human clap rhythm: 3.1 - 4.9 claps/sec per person.
        let interval = 1.0 / rng.range(3.1, 4.9);
        // Cupped-hand resonance centered 720-1750 Hz (avoids rain-like hiss above 4.2 kHz).
        let center_hz = rng.range(720.0, 1750.0);
        let q = rng.range(1.8, 3.6);
        let pan = rng.range(-0.85, 0.85);
        let (gl, gr) = equal_power_pan(pan);
        let dist_gain = rng.range(0.45, 1.25).powf(1.3);
        let mut t_cur = p_start + rng.range(0.0, 0.22);

        while t_cur < p_end {
            let pos = (t_cur * sr) as usize;
            let clap_dur = rng.range(0.042, 0.068);
            let clap_n = (clap_dur * sr) as usize;
            if pos + clap_n < total_n {
                let mut bp = Biquad::bandpass(sr, center_hz * rng.range(0.93, 1.07), q);
                let mut lp = Biquad::lowpass(sr, 4200.0, 0.707);
                let mut ramp = 1.0;
                if t_cur < p_start + 0.35 {
                    ramp = (t_cur - p_start) / 0.35;
                } else if t_cur > p_end - 0.55 {
                    ramp = ((p_end - t_cur) / 0.55).max(0.0);
                }
                let amp = 0.22 * gain * dist_gain * ramp * rng.range(0.75, 1.15);
                for k in 0..clap_n {
                    let tk = (k as f64) / sr;
                    let env = (1.0 - (-tk / 0.0022).exp()) * (-tk / (clap_dur * 0.28)).exp()
                        + 0.24 * (-((tk - 0.0085) / 0.0035).powi(2)).exp();
                    let raw = rng.next_signed() * env;
                    let val = lp.process(bp.process(raw)) * amp;
                    left[pos + k] += val * gl;
                    right[pos + k] += val * gr;
                }
            }
            t_cur += interval * rng.range(0.88, 1.12);
        }
    }
}

// ---------- Op 1: audio.info ----------
pub fn op_audio_info(_args: &JsonValue) -> Result<JsonValue, String> {
    let rooms: Vec<JsonValue> = ROOM_PRESETS
        .iter()
        .map(|r| {
            obj(vec![
                ("id", JsonValue::Str(r.id.to_string())),
                ("pre_delay_ms", JsonValue::Number(r.pre_delay_ms)),
                ("rt60_s", JsonValue::Number(r.rt60_s)),
                ("damp_lp_hz", JsonValue::Number(r.damp_lp_hz)),
                ("default_wet", JsonValue::Number(r.default_wet)),
            ])
        })
        .collect();

    Ok(obj(vec![
        ("sample_rate_default", JsonValue::Int(DEFAULT_SR as i64)),
        ("format", JsonValue::Str("16-bit PCM stereo WAV".to_string())),
        ("max_duration_s", JsonValue::Number(MAX_DURATION_S)),
        ("primitives", JsonValue::Array(vec![
            JsonValue::Str("sine".to_string()),
            JsonValue::Str("tri".to_string()),
            JsonValue::Str("saw".to_string()),
            JsonValue::Str("square".to_string()),
            JsonValue::Str("pulse".to_string()),
            JsonValue::Str("fm_2op".to_string()),
            JsonValue::Str("noise_white".to_string()),
            JsonValue::Str("noise_pink".to_string()),
            JsonValue::Str("noise_brown".to_string()),
            JsonValue::Str("karplus_strong".to_string()),
            JsonValue::Str("modal".to_string()),
            JsonValue::Str("crowd_applause".to_string()),
        ])),
        ("voice_defaults", obj(vec![
            ("male", obj(vec![("f0_hz", JsonValue::Number(120.0)), ("formant_scale", JsonValue::Number(1.0)), ("jitter_pct", JsonValue::Number(0.5)), ("shimmer_pct", JsonValue::Number(1.8))])),
            ("female", obj(vec![("f0_hz", JsonValue::Number(205.0)), ("formant_scale", JsonValue::Number(1.15)), ("jitter_pct", JsonValue::Number(0.5)), ("shimmer_pct", JsonValue::Number(1.8))])),
            ("child", obj(vec![("f0_hz", JsonValue::Number(223.0)), ("formant_scale", JsonValue::Number(1.25)), ("jitter_pct", JsonValue::Number(0.4)), ("shimmer_pct", JsonValue::Number(1.5))])),
        ])),
        ("rooms", JsonValue::Array(rooms)),
    ]))
}

// ---------- Op 2: audio.synth_graph ----------
pub fn op_audio_synth_graph(args: &JsonValue) -> Result<JsonValue, String> {
    let sr = get_f64(args, "sample_rate", DEFAULT_SR as f64).clamp(8000.0, 96000.0) as u32;
    let srf = sr as f64;
    let dur_s = get_f64(args, "duration_s", 1.5).clamp(0.05, MAX_DURATION_S);
    let seed = get_f64(args, "seed", 1932.0) as u64;
    let room = find_room(get_str(args, "room", "dry"));
    let wet_override = args.get("reverb_wet").and_then(|v| v.as_f64());
    let drive = get_f64(args, "drive", 1.0);
    let target_db = get_f64(args, "normalize_db", -1.0);

    let total_n = (dur_s * srf).ceil() as usize;
    let mut left = vec![0.0f64; total_n];
    let mut right = vec![0.0f64; total_n];
    let mut rng = Rng64::new(seed);

    let layers = args
        .get("layers")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "missing required 'layers' array".to_string())?;
    if layers.len() > MAX_LAYERS {
        return Err(format!("too many layers (max {})", MAX_LAYERS));
    }

    for layer in layers {
        let l_type = get_str(layer, "type", "sine");
        let start_s = get_f64(layer, "start_s", 0.0).max(0.0);
        let l_dur = get_f64(layer, "dur_s", dur_s - start_s).max(0.005);
        let gain = get_f64(layer, "gain", 0.5);
        let pan = get_f64(layer, "pan", 0.0);
        let (gl, gr) = equal_power_pan(pan);

        if l_type == "crowd_applause" {
            let n_people = get_f64(layer, "people", 14.0) as usize;
            synth_crowd_applause(&mut left, &mut right, srf, start_s, l_dur, n_people, gain, &mut rng);
            continue;
        }

        let freq = if let Some(m) = layer.get("midi").and_then(|v| v.as_f64()) {
            midi_to_hz(m)
        } else {
            get_f64(layer, "freq_hz", 440.0).max(1.0)
        };
        let freq_end = get_f64(layer, "freq_end_hz", freq).max(1.0);
        let a_s = get_f64(layer, "attack_ms", 5.0) * 0.001;
        let d_s = get_f64(layer, "decay_ms", 80.0) * 0.001;
        let s_lvl = get_f64(layer, "sustain", 0.7);
        let r_s = get_f64(layer, "release_ms", 80.0) * 0.001;
        let duty = get_f64(layer, "duty", 0.25);
        let fm_ratio = get_f64(layer, "fm_ratio", 2.0);
        let fm_index = get_f64(layer, "fm_index", 1.5);
        let vib_hz = get_f64(layer, "vibrato_hz", 0.0);
        let vib_cents = get_f64(layer, "vibrato_cents", 0.0);

        let f_type = get_str(layer, "filter", "none");
        let f_hz = get_f64(layer, "filter_hz", 2000.0);
        let f_q = get_f64(layer, "filter_q", 0.707);
        let mut flt = match f_type {
            "lp" | "lowpass" => Biquad::lowpass(srf, f_hz, f_q),
            "hp" | "highpass" => Biquad::highpass(srf, f_hz, f_q),
            "bp" | "bandpass" => Biquad::bandpass(srf, f_hz, f_q),
            _ => Biquad::bypass(),
        };

        let s0 = (start_s * srf) as usize;
        let n_seg = ((l_dur + r_s) * srf) as usize;
        if s0 >= total_n {
            continue;
        }
        let s1 = (s0 + n_seg).min(total_n);
        let len_seg = s1 - s0;

        if l_type == "karplus_strong" {
            let mut ks = vec![0.0f64; len_seg];
            let damp = get_f64(layer, "damping", 0.996);
            synth_karplus_strong(&mut ks, srf, freq, damp, &mut rng);
            for k in 0..len_seg {
                let t = (k as f64) / srf;
                let e = adsr_env(t, l_dur, 0.002, d_s, s_lvl, r_s);
                let v = flt.process(ks[k]) * e * gain;
                left[s0 + k] += v * gl;
                right[s0 + k] += v * gr;
            }
            continue;
        }

        if l_type == "modal" {
            let ratios: Vec<f64> = layer
                .get("ratios")
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_f64()).collect())
                .filter(|v: &Vec<f64>| !v.is_empty())
                .unwrap_or_else(|| vec![1.0, 3.98, 9.0]);
            let mut phases = vec![0.0f64; ratios.len()];
            for k in 0..len_seg {
                let t = (k as f64) / srf;
                let mut sum = 0.0;
                for (ri, &rat) in ratios.iter().enumerate() {
                    let decay_t = (l_dur * 0.45) / (1.0 + ri as f64 * 0.8);
                    let amp_m = (1.0 / (1.0 + ri as f64 * 0.9)) * (-t / decay_t.max(0.01)).exp();
                    phases[ri] += (freq * rat) / srf;
                    sum += (2.0 * PI * phases[ri]).sin() * amp_m;
                }
                let e = (1.0 - (-t / a_s.max(0.001)).exp()).min(1.0);
                let v = flt.process(sum) * e * gain;
                left[s0 + k] += v * gl;
                right[s0 + k] += v * gr;
            }
            continue;
        }

        let mut phase = 0.0f64;
        let mut pink = PinkNoise::new();
        let mut brown = 0.0f64;
        for k in 0..len_seg {
            let t = (k as f64) / srf;
            let u = (t / l_dur).clamp(0.0, 1.0);
            // Exponential pitch sweep for natural human pitch perception (laser, kick, water drop).
            let mut cur_f = freq * (freq_end / freq).powf(u);
            if vib_hz > 0.0 && vib_cents > 0.0 {
                let onset = (t / 0.12).clamp(0.0, 1.0);
                let mod_c = vib_cents * onset * (2.0 * PI * vib_hz * t).sin();
                cur_f *= 2.0f64.powf(mod_c / 1200.0);
            }
            phase += cur_f / srf;
            let w = rng.next_signed();
            let pk = pink.next(w);
            brown = (brown + 0.02 * w) / 1.02;
            let raw = osc_sample(l_type, phase, duty, fm_ratio, fm_index, w, pk, brown * 3.0);
            let e = adsr_env(t, l_dur, a_s, d_s, s_lvl, r_s);
            let v = flt.process(raw) * e * gain;
            left[s0 + k] += v * gl;
            right[s0 + k] += v * gr;
        }
    }

    apply_room_reverb(&mut left, &mut right, sr, room, wet_override);
    let pre_peak = soft_limit_normalize(&mut left, &mut right, drive, target_db);
    let wav = encode_wav_stereo_i16(sr, &left, &right);

    Ok(obj(vec![
        ("wav_base64", JsonValue::Str(encode_base64(&wav))),
        ("sample_rate", JsonValue::Int(sr as i64)),
        ("channels", JsonValue::Int(2)),
        ("frames", JsonValue::Int(total_n as i64)),
        ("duration_s", JsonValue::Number((total_n as f64) / srf)),
        ("byte_size", JsonValue::Int(wav.len() as i64)),
        ("peak_pre_norm", JsonValue::Number(pre_peak)),
    ]))
}

// ---------- Op 3: audio.render_score ----------
pub fn op_audio_render_score(args: &JsonValue) -> Result<JsonValue, String> {
    let sr = get_f64(args, "sample_rate", DEFAULT_SR as f64).clamp(8000.0, 96000.0) as u32;
    let srf = sr as f64;
    let room = find_room(get_str(args, "room", "small_club_1932"));
    let wet_override = args.get("reverb_wet").and_then(|v| v.as_f64());
    let vinyl = args.get("vinyl_crackle").and_then(|v| v.as_bool()).unwrap_or(false);
    let seed = get_f64(args, "seed", 1932.0) as u64;

    let notes = args
        .get("notes")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "missing required 'notes' array".to_string())?;
    if notes.len() > MAX_NOTES {
        return Err(format!("too many notes (max {})", MAX_NOTES));
    }

    let mut max_end = 0.5f64;
    for n in notes {
        let end = get_f64(n, "start_s", 0.0) + get_f64(n, "dur_s", 0.25) + 0.45;
        if end > max_end {
            max_end = end;
        }
    }
    let dur_s = get_f64(args, "duration_s", max_end).clamp(0.1, MAX_DURATION_S);
    let total_n = (dur_s * srf).ceil() as usize;
    let mut left = vec![0.0f64; total_n];
    let mut right = vec![0.0f64; total_n];
    let mut rng = Rng64::new(seed);

    for n in notes {
        let inst = get_str(n, "inst", "piano");
        let start_s = get_f64(n, "start_s", 0.0).max(0.0);
        let ndur = get_f64(n, "dur_s", 0.3).max(0.02);
        let vel = get_f64(n, "vel", 0.75).clamp(0.01, 1.0);
        let pan = get_f64(n, "pan", 0.0);
        let (gl, gr) = equal_power_pan(pan);
        let freq = if let Some(m) = n.get("midi").and_then(|v| v.as_f64()) {
            midi_to_hz(m)
        } else {
            get_f64(n, "freq_hz", 440.0).max(1.0)
        };

        let s0 = (start_s * srf) as usize;
        let r_s = match inst {
            "piano" | "bell" | "harp" => 0.28,
            "kick" | "snare" | "hihat" | "xylophone" => 0.06,
            _ => 0.14,
        };
        let s1 = (s0 + ((ndur + r_s) * srf) as usize).min(total_n);
        if s0 >= s1 {
            continue;
        }
        let len_seg = s1 - s0;
        let mut lp = Biquad::lowpass(srf, match inst {
            "bass" => 900.0,
            "brass" => 3600.0,
            "clarinet" => 2600.0,
            "violin" => 5200.0,
            "piano" => 4800.0,
            _ => 6000.0,
        }, 0.707);
        let mut hp_hat = Biquad::highpass(srf, 6000.0, 0.707);

        let mut phase = 0.0f64;
        for k in 0..len_seg {
            let t = (k as f64) / srf;
            let val = match inst {
                "kick" => {
                    let fk = 52.0 + (145.0 - 52.0) * (-t / 0.032).exp();
                    phase += fk / srf;
                    (2.0 * PI * phase).sin() * (-t / 0.16).exp()
                }
                "snare" => {
                    phase += (185.0 * (-t / 0.06).exp() + 140.0) / srf;
                    let body = (2.0 * PI * phase).sin() * (-t / 0.055).exp() * 0.55;
                    let wire = rng.next_signed() * (-t / 0.11).exp() * 0.65;
                    body + wire
                }
                "hihat" => hp_hat.process(rng.next_signed()) * (-t / 0.038).exp() * 0.5,
                "xylophone" => {
                    phase += freq / srf;
                    let m1 = (2.0 * PI * phase).sin() * (-t / 0.14).exp();
                    let m2 = (2.0 * PI * phase * 3.98).sin() * (-t / 0.06).exp() * 0.42;
                    m1 + m2
                }
                "piano" => {
                    phase += freq / srf;
                    let e = adsr_env(t, ndur, 0.003, 0.45, 0.12, r_s);
                    let s1 = (2.0 * PI * phase).sin();
                    let s2 = (2.0 * PI * phase * 2.001).sin() * 0.45 * (-t / 0.35).exp();
                    let s3 = (2.0 * PI * phase * 3.004).sin() * 0.22 * (-t / 0.20).exp();
                    lp.process((s1 + s2 + s3) * 0.65) * e
                }
                "clarinet" => {
                    phase += freq / srf;
                    let e = adsr_env(t, ndur, 0.025, 0.05, 0.85, r_s);
                    let sq = if phase.rem_euclid(1.0) < 0.5 { 1.0 } else { -1.0 };
                    lp.process(sq * 0.55) * e
                }
                "bass" => {
                    phase += freq / srf;
                    let e = adsr_env(t, ndur, 0.006, 0.22, 0.55, r_s);
                    let s = (2.0 * PI * phase).sin() * 0.75 + (2.0 * PI * phase * 2.0).sin() * 0.35;
                    lp.process(s) * e
                }
                "brass" | "violin" | _ => {
                    let vib = if inst == "violin" {
                        2.0f64.powf((18.0 * (t / 0.12).clamp(0.0, 1.0) * (2.0 * PI * 5.5 * t).sin()) / 1200.0)
                    } else {
                        1.0
                    };
                    phase += (freq * vib) / srf;
                    let att = if inst == "violin" { 0.045 } else { 0.018 };
                    let e = adsr_env(t, ndur, att, 0.08, 0.82, r_s);
                    let saw = 2.0 * phase.rem_euclid(1.0) - 1.0;
                    lp.process(saw * 0.55) * e
                }
            };
            let v = val * vel * 0.42;
            left[s0 + k] += v * gl;
            right[s0 + k] += v * gr;
        }
    }

    if vinyl {
        let mut hp = Biquad::highpass(srf, 1400.0, 0.707);
        for i in 0..total_n {
            let h = hp.process(rng.next_signed()) * 0.006;
            let tick = if rng.next_f64() < (18.0 / srf) {
                rng.next_signed() * 0.12
            } else {
                0.0
            };
            left[i] += h + tick;
            right[i] += h + tick * 0.9;
        }
    }

    apply_room_reverb(&mut left, &mut right, sr, room, wet_override);
    let pre_peak = soft_limit_normalize(&mut left, &mut right, 1.15, -1.0);
    let wav = encode_wav_stereo_i16(sr, &left, &right);

    Ok(obj(vec![
        ("wav_base64", JsonValue::Str(encode_base64(&wav))),
        ("sample_rate", JsonValue::Int(sr as i64)),
        ("channels", JsonValue::Int(2)),
        ("frames", JsonValue::Int(total_n as i64)),
        ("duration_s", JsonValue::Number((total_n as f64) / srf)),
        ("note_count", JsonValue::Int(notes.len() as i64)),
        ("byte_size", JsonValue::Int(wav.len() as i64)),
        ("peak_pre_norm", JsonValue::Number(pre_peak)),
    ]))
}

// ---------- Op 4: audio.tts_formant (MUSE voice parameters) ----------
fn vowel_formants(ch: char, scale: f64) -> (f64, f64, f64) {
    // Japanese 5-vowel male averages (MUSE memo 2026-12-30) scaled by vocal tract length factor.
    let (f1, f2, f3) = match ch {
        'a' => (775.0, 1163.0, 2713.0),
        'i' => (263.0, 2263.0, 3000.0),
        'u' => (363.0, 1300.0, 2350.0),
        'e' => (475.0, 1738.0, 2400.0),
        'o' => (550.0, 838.0, 2625.0),
        _ => (500.0, 1500.0, 2500.0),
    };
    (f1 * scale, f2 * scale, f3 * scale)
}

// Hillenbrand et al. 1995 American English 10-vowel formant table (MUSE memo 2026-12-30).
fn en_vowel_formants(code: &str, female: bool, scale: f64) -> Option<(f64, f64, f64)> {
    let (f1, f2, f3) = if !female {
        match code {
            "aa" => (768.0, 1333.0, 2522.0),
            "ae" => (588.0, 1952.0, 2601.0),
            "ah" => (623.0, 1200.0, 2550.0),
            "eh" => (580.0, 1799.0, 2605.0),
            "ey" => (476.0, 2089.0, 2691.0),
            "ih" => (427.0, 2034.0, 2684.0),
            "iy" => (342.0, 2322.0, 3000.0),
            "ow" => (497.0, 910.0, 2459.0),
            "uh" => (469.0, 1122.0, 2434.0),
            "uw" => (378.0, 997.0, 2343.0),
            _ => return None,
        }
    } else {
        match code {
            "aa" => (936.0, 1551.0, 2815.0),
            "ae" => (669.0, 2349.0, 2972.0),
            "ah" => (753.0, 1426.0, 2933.0),
            "eh" => (731.0, 2058.0, 2979.0),
            "ey" => (536.0, 2530.0, 3047.0),
            "ih" => (483.0, 2365.0, 3053.0),
            "iy" => (437.0, 2761.0, 3372.0),
            "ow" => (555.0, 1035.0, 2828.0),
            "uh" => (519.0, 1225.0, 2827.0),
            "uw" => (459.0, 1105.0, 2735.0),
            _ => return None,
        }
    };
    Some((f1 * scale, f2 * scale, f3 * scale))
}

// Softer Rosenberg-style glottal pulse (much warmer than raw sawtooth).
fn glottal_pulse(phase: f64) -> f64 {
    let p = phase.rem_euclid(1.0);
    let open = 0.62;
    if p < open {
        0.5 * (1.0 - (PI * p / open).cos()) * 1.4 - 0.5
    } else {
        let u = (p - open) / (1.0 - open);
        (PI * 0.5 * u).cos() * 0.9 - 0.5
    }
}

fn hiragana_to_romaji(input: &str) -> String {
    let mut out = String::new();
    for raw_ch in input.chars() {
        // Normalize full-width katakana (U+30A1..=U+30F6) to hiragana (U+3041..=U+3096).
        let ch = if ('\u{30A1}'..='\u{30F6}').contains(&raw_ch) {
            char::from_u32((raw_ch as u32) - 0x60).unwrap_or(raw_ch)
        } else {
            raw_ch
        };
        let s = match ch {
            'あ' | 'ぁ' => "a", 'い' | 'ぃ' => "i", 'う' | 'ぅ' => "u", 'え' | 'ぇ' => "e", 'お' | 'ぉ' => "o",
            'か' => "ka", 'き' => "ki", 'く' => "ku", 'け' => "ke", 'こ' => "ko",
            'が' => "ga", 'ぎ' => "gi", 'ぐ' => "gu", 'げ' => "ge", 'ご' => "go",
            'さ' => "sa", 'し' => "si", 'す' => "su", 'せ' => "se", 'そ' => "so",
            'ざ' => "za", 'じ' => "zi", 'ず' => "zu", 'ぜ' => "ze", 'ぞ' => "zo",
            'た' => "ta", 'ち' => "ti", 'つ' => "tu", 'て' => "te", 'と' => "to",
            'だ' => "da", 'ぢ' => "zi", 'づ' => "zu", 'で' => "de", 'ど' => "do", 'っ' => " ",
            'な' => "na", 'に' => "ni", 'ぬ' => "nu", 'ね' => "ne", 'の' => "no",
            'は' => "ha", 'ひ' => "hi", 'ふ' => "hu", 'へ' => "he", 'ほ' => "ho",
            'ば' => "ba", 'び' => "bi", 'ぶ' => "bu", 'べ' => "be", 'ぼ' => "bo",
            'ぱ' => "pa", 'ぴ' => "pi", 'ぷ' => "pu", 'ぺ' => "pe", 'ぽ' => "po",
            'ま' => "ma", 'み' => "mi", 'む' => "mu", 'め' => "me", 'も' => "mo",
            'や' | 'ゃ' => "ya", 'ゆ' | 'ゅ' => "yu", 'よ' | 'ょ' => "yo",
            'ら' => "ra", 'り' => "ri", 'る' => "ru", 'れ' => "re", 'ろ' => "ro",
            'わ' => "wa", 'を' => "o", 'ん' => "n",
            'ー' => "-",
            '、' | ',' => ",",
            '。' | '.' => ".",
            ' ' | '　' => " ",
            _ => {
                if ch.is_ascii_alphabetic() {
                    out.push(ch.to_ascii_lowercase());
                }
                continue;
            }
        };
        out.push_str(s);
    }
    out
}

pub fn op_audio_tts_formant(args: &JsonValue) -> Result<JsonValue, String> {
    let text = args
        .get("text")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "missing required 'text' string".to_string())?;
    let sr = get_f64(args, "sample_rate", DEFAULT_SR as f64).clamp(8000.0, 48000.0) as u32;
    let srf = sr as f64;
    let voice = get_str(args, "voice", "female");
    let lang = get_str(args, "lang", "ja");
    let (def_f0, def_scale) = match voice {
        "male" => (120.0, 1.00),
        "child" => (223.0, 1.25),
        _ => (205.0, 1.15),
    };
    let f0_base = get_f64(args, "f0_hz", def_f0).clamp(60.0, 500.0);
    let f_scale = get_f64(args, "formant_scale", def_scale).clamp(0.75, 1.5);
    let jitter_pct = get_f64(args, "jitter_pct", 0.5).clamp(0.0, 3.0) * 0.01;
    let shimmer_pct = get_f64(args, "shimmer_pct", 1.8).clamp(0.0, 8.0) * 0.01;
    let hnr_db = get_f64(args, "hnr_db", 16.0).clamp(3.0, 30.0);
    let mora_per_s = get_f64(args, "mora_per_sec", 7.0).clamp(2.5, 14.0);
    let pause_ms = get_f64(args, "pause_ms", 240.0).clamp(60.0, 1000.0);
    let room = find_room(get_str(args, "room", "dry_booth"));
    let seed = get_f64(args, "seed", 2026.0) as u64;

    let rom = hiragana_to_romaji(text);
    let chars: Vec<char> = rom.chars().collect();
    if chars.is_empty() {
        return Err("text contains no speakable characters".to_string());
    }
    let is_female = voice != "male";
    let en_scale = if args.get("formant_scale").is_some() { f_scale } else if voice == "child" { 1.15 } else { 1.0 };

    let mut rng = Rng64::new(seed);
    let vowel_s = 1.0 / mora_per_s;
    let breath_amp = 10.0f64.powf(-hnr_db / 20.0);
    let mut left: Vec<f64> = Vec::new();

    let mut b1 = Biquad::bandpass(srf, 500.0 * f_scale, 5.5);
    let mut b2 = Biquad::bandpass(srf, 1500.0 * f_scale, 7.0);
    let mut b3 = Biquad::bandpass(srf, 2500.0 * f_scale, 8.5);
    let s_center = if voice == "male" { 5500.0 } else { 7300.0 };
    let mut s_bp = Biquad::bandpass(srf, s_center, 2.2);

    let mut phase = 0.0f64;
    let mut cur_f1 = 500.0 * f_scale;
    let mut cur_f2 = 1500.0 * f_scale;
    let mut cur_f3 = 2500.0 * f_scale;
    let total_chars = chars.len().max(1) as f64;

    let mut ci = 0usize;
    while ci < chars.len() {
        let ch = chars[ci];
        let progress = (ci as f64) / total_chars;
        let inton = 1.0 + 0.09 * (0.35 - progress);
        // In English mode ("lang":"en"), match 2-char Hillenbrand ARPAbet vowels (aa/ae/ah/eh/ey/ih/iy/ow/uh/uw).
        let en_hit = if lang == "en" && ci + 1 < chars.len() {
            let pair = format!("{}{}", ch, chars[ci + 1]);
            en_vowel_formants(&pair, is_female, en_scale)
        } else {
            None
        };
        if let Some((tf1, tf2, tf3)) = en_hit {
            let n = (vowel_s * 1.15 * srf) as usize;
            for k in 0..n {
                let u = (k as f64) / (n as f64);
                cur_f1 += (tf1 - cur_f1) * 0.018;
                cur_f2 += (tf2 - cur_f2) * 0.018;
                cur_f3 += (tf3 - cur_f3) * 0.018;
                if k % 32 == 0 {
                    b1.set_bandpass(srf, cur_f1, 5.5);
                    b2.set_bandpass(srf, cur_f2, 7.0);
                    b3.set_bandpass(srf, cur_f3, 8.5);
                }
                let jit = 1.0 + rng.next_signed() * jitter_pct;
                let shim = 1.0 + rng.next_signed() * shimmer_pct;
                phase += (f0_base * inton * jit) / srf;
                let glottal = glottal_pulse(phase) + rng.next_signed() * breath_amp;
                let voiced = b1.process(glottal) * 0.9 + b2.process(glottal) * 0.55 + b3.process(glottal) * 0.25;
                let env = (u / 0.12).min(1.0) * ((1.0 - u) / 0.18).min(1.0);
                left.push(voiced * env * shim * 1.4);
            }
            ci += 2;
            continue;
        }
        match ch {
            'a' | 'i' | 'u' | 'e' | 'o' => {
                let (tf1, tf2, tf3) = vowel_formants(ch, f_scale);
                let n = (vowel_s * srf) as usize;
                for k in 0..n {
                    let u = (k as f64) / (n as f64);
                    // Smooth coarticulation toward target formants.
                    cur_f1 += (tf1 - cur_f1) * 0.015;
                    cur_f2 += (tf2 - cur_f2) * 0.015;
                    cur_f3 += (tf3 - cur_f3) * 0.015;
                    if k % 32 == 0 {
                        b1.set_bandpass(srf, cur_f1, 5.5);
                        b2.set_bandpass(srf, cur_f2, 7.0);
                        b3.set_bandpass(srf, cur_f3, 8.5);
                    }
                    let jit = 1.0 + rng.next_signed() * jitter_pct;
                    let shim = 1.0 + rng.next_signed() * shimmer_pct;
                    phase += (f0_base * inton * jit) / srf;
                    // Glottal-like sawtooth source + subtle aspiration noise from HNR.
                    let glottal = glottal_pulse(phase) + rng.next_signed() * breath_amp;
                    let voiced = b1.process(glottal) * 0.9 + b2.process(glottal) * 0.55 + b3.process(glottal) * 0.25;
                    let env = (u / 0.12).min(1.0) * ((1.0 - u) / 0.18).min(1.0);
                    left.push(voiced * env * shim * 1.4);
                }
            }
            's' | 'z' | 'h' => {
                let n = (0.065 * srf) as usize;
                for k in 0..n {
                    let u = (k as f64) / (n as f64);
                    let env = (u * PI).sin();
                    let fric = s_bp.process(rng.next_signed()) * env * (if ch == 'h' { 0.45 } else { 0.65 });
                    left.push(fric);
                }
            }
            'k' | 'g' | 't' | 'd' | 'p' | 'b' => {
                let n = (0.032 * srf) as usize;
                for k in 0..n {
                    let tk = (k as f64) / srf;
                    let burst = rng.next_signed() * (-tk / 0.008).exp() * 0.35;
                    left.push(burst);
                }
            }
            'n' | 'm' => {
                let n = (0.075 * srf) as usize;
                b1.set_bandpass(srf, 280.0 * f_scale, 4.0);
                for k in 0..n {
                    let u = (k as f64) / (n as f64);
                    phase += (f0_base * inton) / srf;
                    let gl = 2.0 * phase.rem_euclid(1.0) - 1.0;
                    left.push(b1.process(gl) * (u * PI).sin() * 0.8);
                }
            }
            ',' | '.' => {
                let mult = if ch == '.' { 1.45 } else { 1.0 };
                let n = ((pause_ms * mult * 0.001) * srf) as usize;
                left.resize(left.len() + n, 0.0);
            }
            ' ' => {
                let n = ((pause_ms * 0.45 * 0.001) * srf) as usize;
                left.resize(left.len() + n, 0.0);
            }
            '-' => {
                // Slight hold
                let n = ((vowel_s * 0.55) * srf) as usize;
                let last = left.last().copied().unwrap_or(0.0);
                for k in 0..n {
                    left.push(last * (-(k as f64) / (n as f64)).exp() * 0.3);
                }
            }
            _ => {}
        }
        ci += 1;
    }

    if left.is_empty() {
        return Err("failed to synthesize speech frames".to_string());
    }
    let mut right = left.clone();
    apply_room_reverb(&mut left, &mut right, sr, room, None);
    let pre_peak = soft_limit_normalize(&mut left, &mut right, 1.1, -1.0);
    let wav = encode_wav_stereo_i16(sr, &left, &right);

    Ok(obj(vec![
        ("wav_base64", JsonValue::Str(encode_base64(&wav))),
        ("romaji", JsonValue::Str(rom)),
        ("voice", JsonValue::Str(voice.to_string())),
        ("lang", JsonValue::Str(lang.to_string())),
        ("sample_rate", JsonValue::Int(sr as i64)),
        ("duration_s", JsonValue::Number((left.len() as f64) / srf)),
        ("byte_size", JsonValue::Int(wav.len() as i64)),
        ("peak_pre_norm", JsonValue::Number(pre_peak)),
    ]))
}

// ---------- Op 5: audio.analyze (zero-dep FFT & F0 "ear") ----------
fn fft_radix2_mag(input: &[f64]) -> Vec<f64> {
    let n = input.len();
    let mut re = input.to_vec();
    let mut im = vec![0.0f64; n];

    // Bit-reversal permutation
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let ang = -2.0 * PI / (len as f64);
        let wlen_r = ang.cos();
        let wlen_i = ang.sin();
        let mut i = 0usize;
        while i < n {
            let mut wr = 1.0f64;
            let mut wi = 0.0f64;
            for k in 0..(len / 2) {
                let ur = re[i + k];
                let ui = im[i + k];
                let vr = re[i + k + len / 2] * wr - im[i + k + len / 2] * wi;
                let vi = re[i + k + len / 2] * wi + im[i + k + len / 2] * wr;
                re[i + k] = ur + vr;
                im[i + k] = ui + vi;
                re[i + k + len / 2] = ur - vr;
                im[i + k + len / 2] = ui - vi;
                let nwr = wr * wlen_r - wi * wlen_i;
                wi = wr * wlen_i + wi * wlen_r;
                wr = nwr;
            }
            i += len;
        }
        len <<= 1;
    }

    (0..(n / 2)).map(|k| (re[k] * re[k] + im[k] * im[k]).sqrt()).collect()
}

pub fn op_audio_analyze(args: &JsonValue) -> Result<JsonValue, String> {
    let bytes = if let Some(b64) = args.get("wav_base64").and_then(|v| v.as_str()) {
        decode_base64(b64)?
    } else if let Some(path) = args.get("path").and_then(|v| v.as_str()) {
        fs::read(path).map_err(|e| format!("failed to read '{}': {}", path, e))?
    } else {
        return Err("provide either 'wav_base64' or 'path'".to_string());
    };

    let (sr, ch, left, right) = decode_wav_pcm(&bytes)?;
    let n = left.len();
    if n == 0 {
        return Err("WAV contains 0 frames".to_string());
    }
    let srf = sr as f64;
    let mut mono = vec![0.0f64; n];
    let mut peak = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut clip_count = 0usize;
    let mut zc = 0usize;

    for i in 0..n {
        let m = 0.5 * (left[i] + right[i]);
        mono[i] = m;
        let a = left[i].abs().max(right[i].abs());
        if a > peak {
            peak = a;
        }
        if a >= 0.999 {
            clip_count += 1;
        }
        sum_sq += m * m;
        if i > 0 && ((mono[i] >= 0.0) != (mono[i - 1] >= 0.0)) {
            zc += 1;
        }
    }
    let rms = (sum_sq / (n as f64)).sqrt();
    let peak_dbfs = if peak > 1e-9 { 20.0 * peak.log10() } else { -180.0 };
    let rms_dbfs = if rms > 1e-9 { 20.0 * rms.log10() } else { -180.0 };
    let zcr = (zc as f64) / ((n - 1).max(1) as f64);

    // FFT on center 2048-sample Hann window for spectral centroid & 4-band balance.
    let win = 2048usize;
    let mut frame = vec![0.0f64; win];
    let start = if n > win { (n - win) / 2 } else { 0 };
    let copy_n = n.min(win);
    for i in 0..copy_n {
        let hw = 0.5 * (1.0 - (2.0 * PI * (i as f64) / ((win - 1) as f64)).cos());
        frame[i] = mono[start + i] * hw;
    }
    let mags = fft_radix2_mag(&frame);
    let mut num = 0.0f64;
    let mut den = 0.0f64;
    let mut e_sub = 0.0f64;  // <120 Hz
    let mut e_low = 0.0f64;  // 120-600 Hz
    let mut e_mid = 0.0f64;  // 600-4000 Hz
    let mut e_high = 0.0f64; // >4000 Hz
    for (k, &m) in mags.iter().enumerate() {
        let f = (k as f64) * srf / (win as f64);
        let e = m * m;
        num += f * m;
        den += m;
        if f < 120.0 {
            e_sub += e;
        } else if f < 600.0 {
            e_low += e;
        } else if f < 4000.0 {
            e_mid += e;
        } else {
            e_high += e;
        }
    }
    let centroid_hz = if den > 1e-9 { num / den } else { 0.0 };
    let e_tot = (e_sub + e_low + e_mid + e_high).max(1e-12);

    // Simple autocorrelation F0 estimate (60 - 600 Hz).
    let lag_min = (srf / 600.0).max(2.0) as usize;
    let lag_max = (srf / 60.0).min((copy_n / 2) as f64) as usize;
    let mut best_lag = 0usize;
    let mut best_corr = 0.0f64;
    if lag_max > lag_min + 2 {
        let seg = &mono[start..(start + copy_n)];
        for lag in lag_min..lag_max {
            let mut c = 0.0f64;
            for i in 0..(seg.len() - lag) {
                c += seg[i] * seg[i + lag];
            }
            if c > best_corr {
                best_corr = c;
                best_lag = lag;
            }
        }
    }
    let f0_est = if best_lag > 0 { srf / (best_lag as f64) } else { 0.0 };

    Ok(obj(vec![
        ("sample_rate", JsonValue::Int(sr as i64)),
        ("channels", JsonValue::Int(ch as i64)),
        ("frames", JsonValue::Int(n as i64)),
        ("duration_s", JsonValue::Number((n as f64) / srf)),
        ("peak_dbfs", JsonValue::Number(peak_dbfs)),
        ("rms_dbfs", JsonValue::Number(rms_dbfs)),
        ("clip_samples", JsonValue::Int(clip_count as i64)),
        ("zero_crossing_rate", JsonValue::Number(zcr)),
        ("spectral_centroid_hz", JsonValue::Number(centroid_hz)),
        ("f0_estimate_hz", JsonValue::Number(f0_est)),
        ("band_energy_ratio", obj(vec![
            ("sub_lt_120hz", JsonValue::Number(e_sub / e_tot)),
            ("low_120_600hz", JsonValue::Number(e_low / e_tot)),
            ("mid_600_4000hz", JsonValue::Number(e_mid / e_tot)),
            ("high_gt_4000hz", JsonValue::Number(e_high / e_tot)),
        ])),
    ]))
}

// Zero-dependency deterministic rendering module (PNG + SVG + N6 DAG schematics)
// Pure Rust std only, zero unsafe, Apache-2.0.

use std::collections::BTreeMap;

use crate::expr::eval_expr_float;
use crate::json::{obj, JsonValue};
use crate::n6::{eval_circuit, validate_trit, GateSpec};

// --- Base64 (RFC 4648) ---

const B64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode_base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(((data.len() + 2) / 3) * 4);
    let mut i = 0usize;
    while i < data.len() {
        let b0 = data[i] as u32;
        let b1 = if i + 1 < data.len() { data[i + 1] as u32 } else { 0 };
        let b2 = if i + 2 < data.len() { data[i + 2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if i + 1 < data.len() {
            out.push(B64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < data.len() {
            out.push(B64_TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut vals: Vec<u8> = Vec::with_capacity(input.len());
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' => vals.push(b - b'A'),
            b'a'..=b'z' => vals.push(b - b'a' + 26),
            b'0'..=b'9' => vals.push(b - b'0' + 52),
            b'+' => vals.push(62),
            b'/' => vals.push(63),
            b'=' => vals.push(64),
            b' ' | b'\n' | b'\r' | b'\t' => {}
            _ => return Err(format!("invalid base64 byte {}", b)),
        }
    }
    if vals.len() % 4 != 0 {
        return Err("invalid base64 length".to_string());
    }
    let mut out = Vec::with_capacity((vals.len() / 4) * 3);
    let mut i = 0usize;
    while i < vals.len() {
        let a = vals[i];
        let b = vals[i + 1];
        let c = vals[i + 2];
        let d = vals[i + 3];
        if a >= 64 || b >= 64 {
            return Err("invalid base64 padding".to_string());
        }
        out.push((a << 2) | (b >> 4));
        if c < 64 {
            out.push((b << 4) | (c >> 2));
            if d < 64 {
                out.push((c << 6) | d);
            }
        }
        i += 4;
    }
    Ok(out)
}

// --- Zero-dependency PNG encoder (uncompressed DEFLATE stored blocks) ---

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in data {
        a = (a + byte as u32) % MOD_ADLER;
        b = (b + a) % MOD_ADLER;
    }
    (b << 16) | a
}

fn zlib_store(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + (raw.len() / 65535 + 1) * 5 + 6);
    // Zlib header: CMF=0x78 (deflate, 32K window), FLG=0x01 (no dict, check bits valid: 0x7801 % 31 == 0)
    out.push(0x78);
    out.push(0x01);

    if raw.is_empty() {
        out.push(0x01); // BFINAL=1, BTYPE=00 (stored)
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    } else {
        let mut offset = 0usize;
        while offset < raw.len() {
            let remaining = raw.len() - offset;
            let chunk_len = remaining.min(65535);
            let is_final = offset + chunk_len >= raw.len();
            out.push(if is_final { 0x01 } else { 0x00 });
            let len_u16 = chunk_len as u16;
            let nlen_u16 = !len_u16;
            out.extend_from_slice(&len_u16.to_le_bytes());
            out.extend_from_slice(&nlen_u16.to_le_bytes());
            out.extend_from_slice(&raw[offset..offset + chunk_len]);
            offset += chunk_len;
        }
    }

    let adler = adler32(raw);
    out.extend_from_slice(&adler.to_be_bytes());
    out
}

fn push_png_chunk(out: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    let len = data.len() as u32;
    out.extend_from_slice(&len.to_be_bytes());
    let crc_start = out.len();
    out.extend_from_slice(chunk_type);
    out.extend_from_slice(data);
    let crc = crc32(&out[crc_start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

pub fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 || width > 2048 || height > 2048 {
        return Err("image dimensions must be within 1..=2048".to_string());
    }
    let expected = (width as usize) * (height as usize) * 4;
    if rgba.len() != expected {
        return Err(format!("RGBA buffer length {} != expected {}", rgba.len(), expected));
    }

    let row_bytes = (width as usize) * 4;
    let mut scanlines = Vec::with_capacity((row_bytes + 1) * (height as usize));
    for y in 0..(height as usize) {
        scanlines.push(0u8); // Filter type 0 (None)
        let start = y * row_bytes;
        scanlines.extend_from_slice(&rgba[start..start + row_bytes]);
    }
    let idat_payload = zlib_store(&scanlines);

    let mut png = Vec::with_capacity(idat_payload.len() + 64);
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]); // PNG signature

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(6); // color type: RGBA
    ihdr.push(0); // compression method
    ihdr.push(0); // filter method
    ihdr.push(0); // interlace method
    push_png_chunk(&mut png, b"IHDR", &ihdr);
    push_png_chunk(&mut png, b"IDAT", &idat_payload);
    push_png_chunk(&mut png, b"IEND", &[]);
    Ok(png)
}

// --- Color parsing & RGBA Canvas ---

pub fn parse_color(s: &str) -> Result<[u8; 4], String> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix('#') {
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| format!("invalid color '{}'", s))?;
            let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| format!("invalid color '{}'", s))?;
            let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| format!("invalid color '{}'", s))?;
            return Ok([r, g, b, 255]);
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).map_err(|_| format!("invalid color '{}'", s))?;
            let g = u8::from_str_radix(&hex[2..4], 16).map_err(|_| format!("invalid color '{}'", s))?;
            let b = u8::from_str_radix(&hex[4..6], 16).map_err(|_| format!("invalid color '{}'", s))?;
            let a = u8::from_str_radix(&hex[6..8], 16).map_err(|_| format!("invalid color '{}'", s))?;
            return Ok([r, g, b, a]);
        }
        return Err(format!("invalid hex color '{}' (use #RRGGBB or #RRGGBBAA)", s));
    }
    match t.to_ascii_lowercase().as_str() {
        "black" => Ok([0, 0, 0, 255]),
        "white" => Ok([255, 255, 255, 255]),
        "red" => Ok([220, 38, 38, 255]),
        "green" => Ok([22, 163, 74, 255]),
        "blue" => Ok([37, 99, 235, 255]),
        "cyan" => Ok([6, 182, 212, 255]),
        "magenta" => Ok([217, 70, 239, 255]),
        "yellow" => Ok([234, 179, 8, 255]),
        "orange" => Ok([234, 88, 12, 255]),
        "gray" | "grey" => Ok([107, 114, 128, 255]),
        "lightgray" => Ok([229, 231, 235, 255]),
        "navy" => Ok([30, 58, 138, 255]),
        "teal" => Ok([13, 148, 136, 255]),
        "transparent" => Ok([0, 0, 0, 0]),
        _ => Err(format!("unknown color '{}'", s)),
    }
}


// --- Paint (solid color or linear/radial gradient) & vector primitives ---

fn apply_alpha(c: [u8; 4], alpha: f64) -> [u8; 4] {
    let a = alpha.clamp(0.0, 1.0);
    let na = ((c[3] as f64) * a).round().clamp(0.0, 255.0) as u8;
    [c[0], c[1], c[2], na]
}

fn lerp_color(c0: [u8; 4], c1: [u8; 4], t: f64) -> [u8; 4] {
    let u = t.clamp(0.0, 1.0);
    let inv = 1.0 - u;
    [
        ((c0[0] as f64) * inv + (c1[0] as f64) * u).round().clamp(0.0, 255.0) as u8,
        ((c0[1] as f64) * inv + (c1[1] as f64) * u).round().clamp(0.0, 255.0) as u8,
        ((c0[2] as f64) * inv + (c1[2] as f64) * u).round().clamp(0.0, 255.0) as u8,
        ((c0[3] as f64) * inv + (c1[3] as f64) * u).round().clamp(0.0, 255.0) as u8,
    ]
}

fn sample_stops(stops: &[(f64, [u8; 4])], t: f64) -> [u8; 4] {
    let u = t.clamp(0.0, 1.0);
    if stops.is_empty() {
        return [0, 0, 0, 255];
    }
    if u <= stops[0].0 {
        return stops[0].1;
    }
    for i in 0..(stops.len() - 1) {
        let (t0, c0) = stops[i];
        let (t1, c1) = stops[i + 1];
        if u <= t1 {
            let span = t1 - t0;
            let frac = if span.abs() < 1e-12 { 0.0 } else { (u - t0) / span };
            return lerp_color(c0, c1, frac);
        }
    }
    stops[stops.len() - 1].1
}

pub enum Paint {
    Solid([u8; 4]),
    Linear {
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        stops: Vec<(f64, [u8; 4])>,
    },
    Radial {
        cx: f64,
        cy: f64,
        r: f64,
        stops: Vec<(f64, [u8; 4])>,
    },
}

impl Paint {
    pub fn sample(&self, x: f64, y: f64) -> [u8; 4] {
        match self {
            Paint::Solid(c) => *c,
            Paint::Linear { x0, y0, x1, y1, stops } => {
                let dx = *x1 - *x0;
                let dy = *y1 - *y0;
                let len2 = dx * dx + dy * dy;
                let t = if len2 < 1e-12 {
                    0.0
                } else {
                    ((x - *x0) * dx + (y - *y0) * dy) / len2
                };
                sample_stops(stops, t)
            }
            Paint::Radial { cx, cy, r, stops } => {
                let dist = ((x - *cx) * (x - *cx) + (y - *cy) * (y - *cy)).sqrt();
                let t = if *r <= 1e-12 { 1.0 } else { dist / *r };
                sample_stops(stops, t)
            }
        }
    }
}

fn parse_stops(val: &JsonValue, alpha: f64, shape_idx: usize) -> Result<Vec<(f64, [u8; 4])>, String> {
    let arr = val
        .as_array()
        .ok_or_else(|| format!("shapes[{}] gradient 'stops' must be an array", shape_idx))?;
    if arr.len() < 2 {
        return Err(format!("shapes[{}] gradient requires at least 2 stops", shape_idx));
    }
    let mut stops = Vec::with_capacity(arr.len());
    for (si, item) in arr.iter().enumerate() {
        let offset = item
            .get("offset")
            .and_then(|v| v.as_f64())
            .ok_or_else(|| format!("shapes[{}] stops[{}] missing 'offset'", shape_idx, si))?;
        let col_str = item
            .get("color")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("shapes[{}] stops[{}] missing 'color'", shape_idx, si))?;
        let c = apply_alpha(parse_color(col_str)?, alpha);
        stops.push((offset.clamp(0.0, 1.0), c));
    }
    stops.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    Ok(stops)
}

fn parse_paint(sh: &JsonValue, base_color: [u8; 4], alpha: f64, width: f64, height: f64, shape_idx: usize) -> Result<Paint, String> {
    if let Some(g) = sh.get("gradient") {
        let kind = g.get("type").and_then(|v| v.as_str()).unwrap_or("linear");
        let stops_val = g
            .get("stops")
            .ok_or_else(|| format!("shapes[{}] gradient missing 'stops'", shape_idx))?;
        let stops = parse_stops(stops_val, alpha, shape_idx)?;
        match kind {
            "linear" => {
                let x0 = g.get("x0").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let y0 = g.get("y0").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let x1 = g.get("x1").and_then(|v| v.as_f64()).unwrap_or(width);
                let y1 = g.get("y1").and_then(|v| v.as_f64()).unwrap_or(height);
                Ok(Paint::Linear { x0, y0, x1, y1, stops })
            }
            "radial" => {
                let cx = g.get("cx").and_then(|v| v.as_f64()).unwrap_or(width * 0.5);
                let cy = g.get("cy").and_then(|v| v.as_f64()).unwrap_or(height * 0.5);
                let r = g.get("r").and_then(|v| v.as_f64()).unwrap_or(width.max(height) * 0.5);
                Ok(Paint::Radial { cx, cy, r, stops })
            }
            _ => Err(format!("shapes[{}] unknown gradient type '{}'", shape_idx, kind)),
        }
    } else {
        Ok(Paint::Solid(base_color))
    }
}

fn parse_f64_points(val: &JsonValue, shape_idx: usize) -> Result<Vec<(f64, f64)>, String> {
    let arr = val
        .as_array()
        .ok_or_else(|| format!("shapes[{}] 'points' must be an array", shape_idx))?;
    let mut pts = Vec::with_capacity(arr.len());
    for (pi, p) in arr.iter().enumerate() {
        let pair = p
            .as_array()
            .ok_or_else(|| format!("shapes[{}] points[{}] must be [x, y]", shape_idx, pi))?;
        if pair.len() != 2 {
            return Err(format!("shapes[{}] points[{}] must have length 2", shape_idx, pi));
        }
        let x = pair[0]
            .as_f64()
            .ok_or_else(|| format!("shapes[{}] points[{}][0] must be numeric", shape_idx, pi))?;
        let y = pair[1]
            .as_f64()
            .ok_or_else(|| format!("shapes[{}] points[{}][1] must be numeric", shape_idx, pi))?;
        if !x.is_finite() || !y.is_finite() {
            return Err(format!("shapes[{}] points[{}] must be finite", shape_idx, pi));
        }
        pts.push((x, y));
    }
    Ok(pts)
}

fn flatten_bezier(ctrl: &[(f64, f64)], segments: usize) -> Result<Vec<(f64, f64)>, String> {
    let seg = segments.clamp(4, 512);
    let mut out = Vec::with_capacity(seg + 1);
    match ctrl.len() {
        3 => {
            let (x0, y0) = ctrl[0];
            let (x1, y1) = ctrl[1];
            let (x2, y2) = ctrl[2];
            for i in 0..=seg {
                let t = (i as f64) / (seg as f64);
                let u = 1.0 - t;
                let x = u * u * x0 + 2.0 * u * t * x1 + t * t * x2;
                let y = u * u * y0 + 2.0 * u * t * y1 + t * t * y2;
                out.push((x, y));
            }
            Ok(out)
        }
        4 => {
            let (x0, y0) = ctrl[0];
            let (x1, y1) = ctrl[1];
            let (x2, y2) = ctrl[2];
            let (x3, y3) = ctrl[3];
            for i in 0..=seg {
                let t = (i as f64) / (seg as f64);
                let u = 1.0 - t;
                let x = u * u * u * x0
                    + 3.0 * u * u * t * x1
                    + 3.0 * u * t * t * x2
                    + t * t * t * x3;
                let y = u * u * u * y0
                    + 3.0 * u * u * t * y1
                    + 3.0 * u * t * t * y2
                    + t * t * t * y3;
                out.push((x, y));
            }
            Ok(out)
        }
        _ => Err("bezier requires 3 (quadratic) or 4 (cubic) control points".to_string()),
    }
}

pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn new(width: u32, height: u32, bg: [u8; 4]) -> Result<Self, String> {
        if width == 0 || height == 0 || width > 2048 || height > 2048 {
            return Err("canvas width and height must be in 1..=2048".to_string());
        }
        let n = (width as usize) * (height as usize);
        let mut pixels = Vec::with_capacity(n * 4);
        for _ in 0..n {
            pixels.extend_from_slice(&bg);
        }
        Ok(Canvas { width, height, pixels })
    }

    pub fn blend_pixel(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        let sa = c[3] as u32;
        if sa == 0 {
            return;
        }
        if sa == 255 {
            self.pixels[idx] = c[0];
            self.pixels[idx + 1] = c[1];
            self.pixels[idx + 2] = c[2];
            self.pixels[idx + 3] = 255;
            return;
        }
        let inv = 255 - sa;
        self.pixels[idx] = ((c[0] as u32 * sa + self.pixels[idx] as u32 * inv) / 255) as u8;
        self.pixels[idx + 1] = ((c[1] as u32 * sa + self.pixels[idx + 1] as u32 * inv) / 255) as u8;
        self.pixels[idx + 2] = ((c[2] as u32 * sa + self.pixels[idx + 2] as u32 * inv) / 255) as u8;
        let da = self.pixels[idx + 3] as u32;
        self.pixels[idx + 3] = (sa + (da * inv) / 255).min(255) as u8;
    }

    pub fn draw_rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: [u8; 4], fill: bool) {
        if w <= 0 || h <= 0 {
            return;
        }
        if fill {
            let x0 = x.max(0);
            let y0 = y.max(0);
            let x1 = (x + w).min(self.width as i32);
            let y1 = (y + h).min(self.height as i32);
            for py in y0..y1 {
                for px in x0..x1 {
                    self.blend_pixel(px, py, c);
                }
            }
        } else {
            for px in x..(x + w) {
                self.blend_pixel(px, y, c);
                self.blend_pixel(px, y + h - 1, c);
            }
            for py in y..(y + h) {
                self.blend_pixel(x, py, c);
                self.blend_pixel(x + w - 1, py, c);
            }
        }
    }

    pub fn draw_disc(&mut self, cx: i32, cy: i32, r: i32, c: [u8; 4]) {
        if r <= 0 {
            self.blend_pixel(cx, cy, c);
            return;
        }
        let r2 = (r as i64) * (r as i64);
        for dy in -r..=r {
            for dx in -r..=r {
                if (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64) <= r2 {
                    self.blend_pixel(cx + dx, cy + dy, c);
                }
            }
        }
    }

    pub fn draw_circle(&mut self, cx: i32, cy: i32, r: i32, c: [u8; 4], fill: bool) {
        if r < 0 {
            return;
        }
        if fill {
            self.draw_disc(cx, cy, r, c);
            return;
        }
        let mut x = r;
        let mut y = 0;
        let mut err = 1 - r;
        while x >= y {
            self.blend_pixel(cx + x, cy + y, c);
            self.blend_pixel(cx + y, cy + x, c);
            self.blend_pixel(cx - y, cy + x, c);
            self.blend_pixel(cx - x, cy + y, c);
            self.blend_pixel(cx - x, cy - y, c);
            self.blend_pixel(cx - y, cy - x, c);
            self.blend_pixel(cx + y, cy - x, c);
            self.blend_pixel(cx + x, cy - y, c);
            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: [u8; 4], thickness: i32) {
        let mut cx = x0;
        let mut cy = y0;
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let r = (thickness - 1).max(0) / 2;
        loop {
            if r == 0 {
                self.blend_pixel(cx, cy, c);
            } else {
                self.draw_disc(cx, cy, r, c);
            }
            if cx == x1 && cy == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                cx += sx;
            }
            if e2 <= dx {
                err += dx;
                cy += sy;
            }
        }
    }

    pub fn draw_text(&mut self, x: i32, y: i32, text: &str, c: [u8; 4], scale: i32) {
        let sc = scale.clamp(1, 16);
        let mut cursor_x = x;
        for ch in text.chars() {
            let glyph = glyph_5x7(ch);
            for (row, &bits) in glyph.iter().enumerate() {
                for col in 0..5 {
                    if ((bits >> (4 - col)) & 1) != 0 {
                        let px = cursor_x + (col as i32) * sc;
                        let py = y + (row as i32) * sc;
                        self.draw_rect(px, py, sc, sc, c, true);
                    }
                }
            }
            cursor_x += 6 * sc;
        }
    }


    pub fn draw_rect_paint(&mut self, x: i32, y: i32, w: i32, h: i32, paint: &Paint, fill: bool) {
        if w <= 0 || h <= 0 {
            return;
        }
        if fill {
            let x0 = x.max(0);
            let y0 = y.max(0);
            let x1 = (x + w).min(self.width as i32);
            let y1 = (y + h).min(self.height as i32);
            for py in y0..y1 {
                for px in x0..x1 {
                    let c = paint.sample(px as f64, py as f64);
                    self.blend_pixel(px, py, c);
                }
            }
        } else {
            for px in x..(x + w) {
                let c_top = paint.sample(px as f64, y as f64);
                let c_bot = paint.sample(px as f64, (y + h - 1) as f64);
                self.blend_pixel(px, y, c_top);
                self.blend_pixel(px, y + h - 1, c_bot);
            }
            for py in y..(y + h) {
                let c_l = paint.sample(x as f64, py as f64);
                let c_r = paint.sample((x + w - 1) as f64, py as f64);
                self.blend_pixel(x, py, c_l);
                self.blend_pixel(x + w - 1, py, c_r);
            }
        }
    }

    pub fn draw_circle_paint(&mut self, cx: i32, cy: i32, r: i32, paint: &Paint, fill: bool) {
        if r < 0 {
            return;
        }
        if fill {
            let r2 = (r as i64) * (r as i64);
            for dy in -r..=r {
                for dx in -r..=r {
                    if (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64) <= r2 {
                        let px = cx + dx;
                        let py = cy + dy;
                        let c = paint.sample(px as f64, py as f64);
                        self.blend_pixel(px, py, c);
                    }
                }
            }
        } else {
            let c = paint.sample(cx as f64, cy as f64);
            self.draw_circle(cx, cy, r, c, false);
        }
    }

    pub fn draw_ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, paint: &Paint, fill: bool, thickness: i32) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        if fill {
            let rx_f = rx as f64;
            let ry_f = ry as f64;
            let y0 = (cy - ry).max(0);
            let y1 = (cy + ry).min((self.height as i32) - 1);
            let x0 = (cx - rx).max(0);
            let x1 = (cx + rx).min((self.width as i32) - 1);
            for py in y0..=y1 {
                let ny = ((py - cy) as f64) / ry_f;
                let ny2 = ny * ny;
                for px in x0..=x1 {
                    let nx = ((px - cx) as f64) / rx_f;
                    if nx * nx + ny2 <= 1.0 {
                        let c = paint.sample(px as f64, py as f64);
                        self.blend_pixel(px, py, c);
                    }
                }
            }
        } else {
            let steps = (((rx + ry) as f64) * 3.14159265).round().clamp(32.0, 1024.0) as usize;
            let mut prev: Option<(i32, i32)> = None;
            for i in 0..=steps {
                let ang = 2.0 * std::f64::consts::PI * ((i as f64) / (steps as f64));
                let px = cx + (ang.cos() * (rx as f64)).round() as i32;
                let py = cy + (ang.sin() * (ry as f64)).round() as i32;
                if let Some((lx, ly)) = prev {
                    let c = paint.sample(px as f64, py as f64);
                    self.draw_line(lx, ly, px, py, c, thickness);
                }
                prev = Some((px, py));
            }
        }
    }

    pub fn draw_polygon(&mut self, pts: &[(f64, f64)], paint: &Paint, fill: bool, thickness: i32) {
        if pts.len() < 3 {
            return;
        }
        if fill {
            let mut min_y = f64::INFINITY;
            let mut max_y = f64::NEG_INFINITY;
            for &(_, y) in pts {
                if y < min_y { min_y = y; }
                if y > max_y { max_y = y; }
            }
            let y_start = (min_y.floor() as i32).max(0);
            let y_end = (max_y.ceil() as i32).min((self.height as i32) - 1);
            let n = pts.len();
            let mut xs: Vec<f64> = Vec::new();
            for py in y_start..=y_end {
                let scan_y = (py as f64) + 0.5;
                xs.clear();
                for i in 0..n {
                    let (x1, y1) = pts[i];
                    let (x2, y2) = pts[(i + 1) % n];
                    if (y1 <= scan_y && y2 > scan_y) || (y2 <= scan_y && y1 > scan_y) {
                        let t = (scan_y - y1) / (y2 - y1);
                        xs.push(x1 + t * (x2 - x1));
                    }
                }
                xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                let mut k = 0usize;
                while k + 1 < xs.len() {
                    let xa = (xs[k].ceil() as i32).max(0);
                    let xb = (xs[k + 1].floor() as i32).min((self.width as i32) - 1);
                    if xa <= xb {
                        for px in xa..=xb {
                            let c = paint.sample(px as f64, py as f64);
                            self.blend_pixel(px, py, c);
                        }
                    }
                    k += 2;
                }
            }
        } else {
            let n = pts.len();
            for i in 0..n {
                let (x0, y0) = pts[i];
                let (x1, y1) = pts[(i + 1) % n];
                let c = paint.sample((x0 + x1) * 0.5, (y0 + y1) * 0.5);
                self.draw_line(
                    x0.round() as i32,
                    y0.round() as i32,
                    x1.round() as i32,
                    y1.round() as i32,
                    c,
                    thickness,
                );
            }
        }
    }

    pub fn to_png(&self) -> Result<Vec<u8>, String> {
        encode_png_rgba(self.width, self.height, &self.pixels)
    }
}

// Compact built-in 5x7 ASCII bitmap font (uppercase/digits/punctuation; lowercase maps to uppercase)
fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        '0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x06, 0x08, 0x10, 0x1F],
        '3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        '=' => [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x08],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        '/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        '[' => [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
        ']' => [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
        '*' => [0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00],
        '^' => [0x04, 0x0A, 0x11, 0x00, 0x00, 0x00, 0x00],
        ' ' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        _ => [0x0E, 0x11, 0x01, 0x06, 0x04, 0x00, 0x04], // '?'
    }
}

pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

// --- Shared Plot Series Extraction ---

struct PlotSeries {
    name: String,
    color: String,
    points: Vec<(f64, f64)>,
}

const DEFAULT_PALETTE: &[&str] = &["#2563eb", "#ea580c", "#16a34a", "#9333ea", "#0891b2", "#dc2626"];

fn extract_plot_series(args: &JsonValue) -> Result<Vec<PlotSeries>, String> {
    let mut result = Vec::new();

    // Mode 1: mathematical expression over [x_min, x_max]
    if let Some(expr) = args.get("expr").and_then(|v| v.as_str()) {
        let x_min = args.get("x_min").and_then(|v| v.as_f64()).unwrap_or(-10.0);
        let x_max = args.get("x_max").and_then(|v| v.as_f64()).unwrap_or(10.0);
        if !x_min.is_finite() || !x_max.is_finite() || x_max <= x_min {
            return Err("x_min and x_max must be finite with x_max > x_min".to_string());
        }
        let samples = args
            .get("samples")
            .and_then(|v| v.as_i64())
            .unwrap_or(200)
            .clamp(2, 2000) as usize;
        let color = args
            .get("color")
            .and_then(|v| v.as_str())
            .unwrap_or(DEFAULT_PALETTE[0])
            .to_string();
        let mut pts = Vec::with_capacity(samples);
        let mut vars = BTreeMap::new();
        for i in 0..samples {
            let t = (i as f64) / ((samples - 1) as f64);
            let x = x_min + t * (x_max - x_min);
            vars.insert("x".to_string(), x);
            if let Ok(y) = eval_expr_float(expr, &vars) {
                if y.is_finite() {
                    pts.push((x, y));
                }
            }
        }
        if pts.len() < 2 {
            return Err("expression produced fewer than 2 finite points".to_string());
        }
        result.push(PlotSeries {
            name: expr.to_string(),
            color,
            points: pts,
        });
    }

    // Mode 2: explicit series array [{name, color, points: [[x,y], ...]}]
    if let Some(arr) = args.get("series").and_then(|v| v.as_array()) {
        for (idx, item) in arr.iter().enumerate() {
            let name = item
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("series_{}", idx + 1));
            let color = item
                .get("color")
                .and_then(|v| v.as_str())
                .unwrap_or(DEFAULT_PALETTE[(result.len()) % DEFAULT_PALETTE.len()])
                .to_string();
            let pts_arr = item
                .get("points")
                .and_then(|v| v.as_array())
                .ok_or_else(|| format!("series[{}] missing 'points' array", idx))?;
            let mut pts = Vec::with_capacity(pts_arr.len());
            for (pi, pv) in pts_arr.iter().enumerate() {
                let pair = pv
                    .as_array()
                    .ok_or_else(|| format!("series[{}].points[{}] must be [x, y]", idx, pi))?;
                if pair.len() != 2 {
                    return Err(format!("series[{}].points[{}] must have length 2", idx, pi));
                }
                let x = pair[0]
                    .as_f64()
                    .ok_or_else(|| format!("series[{}].points[{}][0] must be numeric", idx, pi))?;
                let y = pair[1]
                    .as_f64()
                    .ok_or_else(|| format!("series[{}].points[{}][1] must be numeric", idx, pi))?;
                if x.is_finite() && y.is_finite() {
                    pts.push((x, y));
                }
            }
            if pts.is_empty() {
                return Err(format!("series[{}] has no finite points", idx));
            }
            result.push(PlotSeries { name, color, points: pts });
        }
    }

    if result.is_empty() {
        return Err("provide either 'expr' or 'series'".to_string());
    }
    Ok(result)
}

fn compute_bounds(series: &[PlotSeries]) -> (f64, f64, f64, f64) {
    let mut xmin = f64::INFINITY;
    let mut xmax = f64::NEG_INFINITY;
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for s in series {
        for &(x, y) in &s.points {
            if x < xmin { xmin = x; }
            if x > xmax { xmax = x; }
            if y < ymin { ymin = y; }
            if y > ymax { ymax = y; }
        }
    }
    if (xmax - xmin).abs() < 1e-12 {
        xmin -= 1.0;
        xmax += 1.0;
    }
    if (ymax - ymin).abs() < 1e-12 {
        ymin -= 1.0;
        ymax += 1.0;
    } else {
        let pad = (ymax - ymin) * 0.08;
        ymin -= pad;
        ymax += pad;
    }
    (xmin, xmax, ymin, ymax)
}

// --- Op 1: draw.canvas_png ---

pub fn op_draw_canvas_png(args: &JsonValue) -> Result<JsonValue, String> {
    let width = args.get("width").and_then(|v| v.as_i64()).unwrap_or(512);
    let height = args.get("height").and_then(|v| v.as_i64()).unwrap_or(512);
    if width < 1 || height < 1 || width > 2048 || height > 2048 {
        return Err("width and height must be in 1..=2048".to_string());
    }
    let bg_str = args.get("bg").and_then(|v| v.as_str()).unwrap_or("#ffffff");
    let bg = parse_color(bg_str)?;
    let mut canvas = Canvas::new(width as u32, height as u32, bg)?;

    let shapes = args
        .get("shapes")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "missing array 'shapes'".to_string())?;
    if shapes.len() > 10000 {
        return Err("shapes count exceeds limit (10000)".to_string());
    }

    for (i, sh) in shapes.iter().enumerate() {
        let kind = sh
            .get("type")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("shapes[{}] missing 'type'", i))?;
        let col_str = sh.get("color").and_then(|v| v.as_str()).unwrap_or("#111827");
        let alpha = sh.get("alpha").and_then(|v| v.as_f64()).unwrap_or(1.0);
        let color = apply_alpha(parse_color(col_str)?, alpha);
        let paint = parse_paint(sh, color, alpha, width as f64, height as f64, i)?;
        match kind {
            "rect" => {
                let x = sh.get("x").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing x", i))? as i32;
                let y = sh.get("y").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing y", i))? as i32;
                let w = sh.get("w").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing w", i))? as i32;
                let h = sh.get("h").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing h", i))? as i32;
                let fill = sh.get("fill").and_then(|v| v.as_bool()).unwrap_or(true);
                canvas.draw_rect_paint(x, y, w, h, &paint, fill);
            }
            "circle" => {
                let cx = sh.get("cx").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing cx", i))? as i32;
                let cy = sh.get("cy").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing cy", i))? as i32;
                let r = sh.get("r").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing r", i))? as i32;
                let fill = sh.get("fill").and_then(|v| v.as_bool()).unwrap_or(true);
                canvas.draw_circle_paint(cx, cy, r, &paint, fill);
            }
            "ellipse" => {
                let cx = sh.get("cx").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing cx", i))? as i32;
                let cy = sh.get("cy").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing cy", i))? as i32;
                let rx = sh.get("rx").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing rx", i))? as i32;
                let ry = sh.get("ry").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing ry", i))? as i32;
                let fill = sh.get("fill").and_then(|v| v.as_bool()).unwrap_or(true);
                let thickness = sh.get("thickness").and_then(|v| v.as_i64()).unwrap_or(1).clamp(1, 32) as i32;
                canvas.draw_ellipse(cx, cy, rx, ry, &paint, fill, thickness);
            }
            "polygon" => {
                let pts_val = sh.get("points").ok_or_else(|| format!("shapes[{}] missing points", i))?;
                let pts = parse_f64_points(pts_val, i)?;
                if pts.len() < 3 {
                    return Err(format!("shapes[{}] polygon requires at least 3 points", i));
                }
                let fill = sh.get("fill").and_then(|v| v.as_bool()).unwrap_or(true);
                let thickness = sh.get("thickness").and_then(|v| v.as_i64()).unwrap_or(1).clamp(1, 32) as i32;
                canvas.draw_polygon(&pts, &paint, fill, thickness);
            }
            "bezier" => {
                let pts_val = sh.get("points").ok_or_else(|| format!("shapes[{}] missing points", i))?;
                let ctrl = parse_f64_points(pts_val, i)?;
                let segments = sh.get("segments").and_then(|v| v.as_i64()).unwrap_or(48).clamp(4, 512) as usize;
                let closed = sh.get("closed").and_then(|v| v.as_bool()).unwrap_or(false);
                let fill = sh.get("fill").and_then(|v| v.as_bool()).unwrap_or(false);
                let thickness = sh.get("thickness").and_then(|v| v.as_i64()).unwrap_or(2).clamp(1, 32) as i32;
                let curve = flatten_bezier(&ctrl, segments)?;
                if fill || closed {
                    canvas.draw_polygon(&curve, &paint, fill, thickness);
                } else {
                    for k in 0..(curve.len() - 1) {
                        let (x0, y0) = curve[k];
                        let (x1, y1) = curve[k + 1];
                        let c = paint.sample((x0 + x1) * 0.5, (y0 + y1) * 0.5);
                        canvas.draw_line(
                            x0.round() as i32,
                            y0.round() as i32,
                            x1.round() as i32,
                            y1.round() as i32,
                            c,
                            thickness,
                        );
                    }
                }
            }
            "gradient" => {
                let x = sh.get("x").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let y = sh.get("y").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let w = sh.get("w").and_then(|v| v.as_i64()).unwrap_or(width) as i32;
                let h = sh.get("h").and_then(|v| v.as_i64()).unwrap_or(height) as i32;
                let gp = if sh.get("gradient").is_some() {
                    paint
                } else {
                    let gtype = sh.get("mode").and_then(|v| v.as_str()).unwrap_or("linear");
                    let stops_val = sh.get("stops").ok_or_else(|| format!("shapes[{}] gradient missing 'stops'", i))?;
                    let stops = parse_stops(stops_val, alpha, i)?;
                    match gtype {
                        "radial" => {
                            let cx = sh.get("cx").and_then(|v| v.as_f64()).unwrap_or((x as f64) + (w as f64) * 0.5);
                            let cy = sh.get("cy").and_then(|v| v.as_f64()).unwrap_or((y as f64) + (h as f64) * 0.5);
                            let r = sh.get("r").and_then(|v| v.as_f64()).unwrap_or((w.max(h) as f64) * 0.5);
                            Paint::Radial { cx, cy, r, stops }
                        }
                        _ => {
                            let x0 = sh.get("x0").and_then(|v| v.as_f64()).unwrap_or(x as f64);
                            let y0 = sh.get("y0").and_then(|v| v.as_f64()).unwrap_or(y as f64);
                            let x1 = sh.get("x1").and_then(|v| v.as_f64()).unwrap_or((x + w) as f64);
                            let y1 = sh.get("y1").and_then(|v| v.as_f64()).unwrap_or((y + h) as f64);
                            Paint::Linear { x0, y0, x1, y1, stops }
                        }
                    }
                };
                canvas.draw_rect_paint(x, y, w, h, &gp, true);
            }
            "line" => {
                let x0 = sh.get("x0").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing x0", i))? as i32;
                let y0 = sh.get("y0").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing y0", i))? as i32;
                let x1 = sh.get("x1").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing x1", i))? as i32;
                let y1 = sh.get("y1").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing y1", i))? as i32;
                let thickness = sh.get("thickness").and_then(|v| v.as_i64()).unwrap_or(1).clamp(1, 32) as i32;
                canvas.draw_line(x0, y0, x1, y1, color, thickness);
            }
            "polyline" => {
                let pts = sh
                    .get("points")
                    .and_then(|v| v.as_array())
                    .ok_or_else(|| format!("shapes[{}] missing points", i))?;
                let thickness = sh.get("thickness").and_then(|v| v.as_i64()).unwrap_or(1).clamp(1, 32) as i32;
                let mut prev: Option<(i32, i32)> = None;
                for p in pts {
                    let pair = p.as_array().ok_or_else(|| format!("shapes[{}] invalid point", i))?;
                    if pair.len() != 2 {
                        return Err(format!("shapes[{}] point must have length 2", i));
                    }
                    let px = pair[0].as_i64().ok_or_else(|| format!("shapes[{}] point x must be int", i))? as i32;
                    let py = pair[1].as_i64().ok_or_else(|| format!("shapes[{}] point y must be int", i))? as i32;
                    if let Some((lx, ly)) = prev {
                        canvas.draw_line(lx, ly, px, py, color, thickness);
                    }
                    prev = Some((px, py));
                }
            }
            "text" => {
                let x = sh.get("x").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing x", i))? as i32;
                let y = sh.get("y").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing y", i))? as i32;
                let text = sh.get("text").and_then(|v| v.as_str()).ok_or_else(|| format!("shapes[{}] missing text", i))?;
                let scale = sh.get("scale").and_then(|v| v.as_i64()).unwrap_or(2) as i32;
                canvas.draw_text(x, y, text, color, scale);
            }
            "pixel" => {
                let x = sh.get("x").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing x", i))? as i32;
                let y = sh.get("y").and_then(|v| v.as_i64()).ok_or_else(|| format!("shapes[{}] missing y", i))? as i32;
                canvas.blend_pixel(x, y, color);
            }
            _ => return Err(format!("shapes[{}] unknown shape type '{}'", i, kind)),
        }
    }

    let png = canvas.to_png()?;
    let b64 = encode_base64(&png);
    Ok(obj(vec![
        ("mime_type", JsonValue::Str("image/png".to_string())),
        ("width", JsonValue::Int(width)),
        ("height", JsonValue::Int(height)),
        ("byte_len", JsonValue::Int(png.len() as i64)),
        ("shapes_rendered", JsonValue::Int(shapes.len() as i64)),
        ("png_base64", JsonValue::Str(b64)),
    ]))
}

// --- Op 2: draw.plot_svg ---

pub fn op_draw_plot_svg(args: &JsonValue) -> Result<JsonValue, String> {
    let width = args.get("width").and_then(|v| v.as_i64()).unwrap_or(720).clamp(200, 2048) as usize;
    let height = args.get("height").and_then(|v| v.as_i64()).unwrap_or(420).clamp(160, 2048) as usize;
    let title = args.get("title").and_then(|v| v.as_str()).unwrap_or("TRIA Compute Plot");
    let series = extract_plot_series(args)?;
    let (xmin, xmax, ymin, ymax) = compute_bounds(&series);

    let ml = 64.0f64;
    let mr = 24.0f64;
    let mt = 44.0f64;
    let mb = 48.0f64;
    let pw = (width as f64) - ml - mr;
    let ph = (height as f64) - mt - mb;

    let map_x = |x: f64| -> f64 { ml + ((x - xmin) / (xmax - xmin)) * pw };
    let map_y = |y: f64| -> f64 { mt + ph - ((y - ymin) / (ymax - ymin)) * ph };

    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        width, height, width, height
    ));
    svg.push_str(&format!(
        "  <rect width=\"{}\" height=\"{}\" fill=\"#ffffff\"/>\n",
        width, height
    ));
    svg.push_str(&format!(
        "  <text x=\"{:.1}\" y=\"28\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"16\" font-weight=\"bold\" fill=\"#111827\">{}</text>\n",
        (width as f64) * 0.5,
        xml_escape(title)
    ));

    // Gridlines (5 x 5)
    for k in 0..=4 {
        let frac = (k as f64) / 4.0;
        let gx = ml + frac * pw;
        let xv = xmin + frac * (xmax - xmin);
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e5e7eb\" stroke-width=\"1\"/>\n",
            gx, mt, gx, mt + ph
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"11\" fill=\"#4b5563\">{:.3}</text>\n",
            gx, mt + ph + 18.0, xv
        ));

        let gy = mt + ph - frac * ph;
        let yv = ymin + frac * (ymax - ymin);
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#e5e7eb\" stroke-width=\"1\"/>\n",
            ml, gy, ml + pw, gy
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" font-family=\"monospace\" font-size=\"11\" fill=\"#4b5563\">{:.3}</text>\n",
            ml - 8.0, gy + 4.0, yv
        ));
    }

    // Zero axes if inside range
    if xmin < 0.0 && xmax > 0.0 {
        let zx = map_x(0.0);
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#9ca3af\" stroke-width=\"1.2\" stroke-dasharray=\"4,3\"/>\n",
            zx, mt, zx, mt + ph
        ));
    }
    if ymin < 0.0 && ymax > 0.0 {
        let zy = map_y(0.0);
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"#9ca3af\" stroke-width=\"1.2\" stroke-dasharray=\"4,3\"/>\n",
            ml, zy, ml + pw, zy
        ));
    }

    // Plot frame
    svg.push_str(&format!(
        "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"none\" stroke=\"#374151\" stroke-width=\"1.2\"/>\n",
        ml, mt, pw, ph
    ));

    // Curves & Legend
    for (idx, s) in series.iter().enumerate() {
        let mut pts_str = String::new();
        for (pi, &(x, y)) in s.points.iter().enumerate() {
            if pi > 0 {
                pts_str.push(' ');
            }
            pts_str.push_str(&format!("{:.2},{:.2}", map_x(x), map_y(y)));
        }
        svg.push_str(&format!(
            "  <polyline fill=\"none\" stroke=\"{}\" stroke-width=\"2.2\" points=\"{}\"/>\n",
            xml_escape(&s.color),
            pts_str
        ));
        let ly = mt + 16.0 + (idx as f64) * 18.0;
        svg.push_str(&format!(
            "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"12\" height=\"4\" fill=\"{}\"/>\n",
            ml + 12.0, ly - 5.0, xml_escape(&s.color)
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" font-family=\"monospace\" font-size=\"11\" fill=\"#111827\">{}</text>\n",
            ml + 30.0, ly, xml_escape(&s.name)
        ));
    }
    svg.push_str("</svg>\n");

    Ok(obj(vec![
        ("mime_type", JsonValue::Str("image/svg+xml".to_string())),
        ("width", JsonValue::Int(width as i64)),
        ("height", JsonValue::Int(height as i64)),
        ("series_count", JsonValue::Int(series.len() as i64)),
        ("svg", JsonValue::Str(svg)),
    ]))
}

// --- Op 3: draw.plot_png ---

pub fn op_draw_plot_png(args: &JsonValue) -> Result<JsonValue, String> {
    let width = args.get("width").and_then(|v| v.as_i64()).unwrap_or(640).clamp(200, 2048) as u32;
    let height = args.get("height").and_then(|v| v.as_i64()).unwrap_or(400).clamp(160, 2048) as u32;
    let title = args.get("title").and_then(|v| v.as_str()).unwrap_or("TRIA PLOT");
    let series = extract_plot_series(args)?;
    let (xmin, xmax, ymin, ymax) = compute_bounds(&series);

    let mut canvas = Canvas::new(width, height, [255, 255, 255, 255])?;
    let ml = 56i32;
    let mr = 20i32;
    let mt = 36i32;
    let mb = 36i32;
    let pw = (width as i32) - ml - mr;
    let ph = (height as i32) - mt - mb;

    // Title
    canvas.draw_text(ml, 10, title, [17, 24, 39, 255], 2);

    // Gridlines
    let grid_col = [229, 231, 235, 255];
    for k in 0..=4 {
        let gx = ml + (pw * k) / 4;
        let gy = mt + (ph * k) / 4;
        canvas.draw_line(gx, mt, gx, mt + ph, grid_col, 1);
        canvas.draw_line(ml, gy, ml + pw, gy, grid_col, 1);
    }

    // Zero axes
    let zero_col = [156, 163, 175, 255];
    if xmin < 0.0 && xmax > 0.0 {
        let zx = ml + (((0.0 - xmin) / (xmax - xmin)) * (pw as f64)).round() as i32;
        canvas.draw_line(zx, mt, zx, mt + ph, zero_col, 1);
    }
    if ymin < 0.0 && ymax > 0.0 {
        let zy = mt + ph - (((0.0 - ymin) / (ymax - ymin)) * (ph as f64)).round() as i32;
        canvas.draw_line(ml, zy, ml + pw, zy, zero_col, 1);
    }

    // Frame
    canvas.draw_rect(ml, mt, pw + 1, ph + 1, [55, 65, 81, 255], false);

    // Axis endpoint labels
    canvas.draw_text(ml, mt + ph + 10, &format!("X:[{:.2},{:.2}]", xmin, xmax), [75, 85, 99, 255], 1);
    canvas.draw_text(4, mt, &format!("{:.1}", ymax), [75, 85, 99, 255], 1);
    canvas.draw_text(4, mt + ph - 7, &format!("{:.1}", ymin), [75, 85, 99, 255], 1);

    // Curves
    for s in &series {
        let col = parse_color(&s.color).unwrap_or([37, 99, 235, 255]);
        let mut prev: Option<(i32, i32)> = None;
        for &(x, y) in &s.points {
            let px = ml + (((x - xmin) / (xmax - xmin)) * (pw as f64)).round() as i32;
            let py = mt + ph - (((y - ymin) / (ymax - ymin)) * (ph as f64)).round() as i32;
            if let Some((lx, ly)) = prev {
                canvas.draw_line(lx, ly, px, py, col, 2);
            } else {
                canvas.draw_disc(px, py, 2, col);
            }
            prev = Some((px, py));
        }
    }

    let png = canvas.to_png()?;
    let b64 = encode_base64(&png);
    Ok(obj(vec![
        ("mime_type", JsonValue::Str("image/png".to_string())),
        ("width", JsonValue::Int(width as i64)),
        ("height", JsonValue::Int(height as i64)),
        ("byte_len", JsonValue::Int(png.len() as i64)),
        ("series_count", JsonValue::Int(series.len() as i64)),
        ("png_base64", JsonValue::Str(b64)),
    ]))
}

// --- Op 4: draw.n6_circuit_svg ---

fn trit_color(t: i8) -> &'static str {
    match t {
        -1 => "#2563eb", // blue for -1
        1 => "#ea580c",  // orange for +1
        _ => "#6b7280",  // gray for 0
    }
}

pub fn op_draw_n6_circuit_svg(args: &JsonValue) -> Result<JsonValue, String> {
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
        let w_arr = gv
            .get("w")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("gates[{}] missing array 'w'", i))?;
        if w_arr.len() != 4 {
            return Err(format!("gates[{}].w must have length 4", i));
        }
        let mut w = [0i8; 4];
        for j in 0..4 {
            let n = w_arr[j].as_i64().ok_or_else(|| format!("gates[{}].w[{}] must be int", i, j))?;
            w[j] = validate_trit(n)?;
        }
        let in0 = gv.get("in0").and_then(|v| v.as_i64()).ok_or_else(|| format!("gates[{}] missing in0", i))?;
        let in1 = gv.get("in1").and_then(|v| v.as_i64()).ok_or_else(|| format!("gates[{}] missing in1", i))?;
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
    let n_in = inputs.len();
    let total_nodes = sigs.len();

    // Compute topological layer for each node
    let mut depth = vec![0usize; total_nodes];
    let mut max_depth = 0usize;
    for (k, g) in gates.iter().enumerate() {
        let d = depth[g.in0].max(depth[g.in1]) + 1;
        depth[n_in + k] = d;
        if d > max_depth {
            max_depth = d;
        }
    }

    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); max_depth + 1];
    for node in 0..total_nodes {
        layers[depth[node]].push(node);
    }
    let max_rows = layers.iter().map(|l| l.len()).max().unwrap_or(1);

    let col_w = 180usize;
    let row_h = 84usize;
    let width = (max_depth + 1) * col_w + 80;
    let height = max_rows * row_h + 90;

    let mut pos: Vec<(f64, f64)> = vec![(0.0, 0.0); total_nodes];
    for (d, nodes) in layers.iter().enumerate() {
        let x = 80.0 + (d as f64) * (col_w as f64);
        for (row_idx, &node) in nodes.iter().enumerate() {
            let y = 70.0 + (row_idx as f64) * (row_h as f64);
            pos[node] = (x, y);
        }
    }

    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        width, height, width, height
    ));
    svg.push_str(&format!(
        "  <rect width=\"{}\" height=\"{}\" fill=\"#ffffff\"/>\n",
        width, height
    ));
    svg.push_str("  <text x=\"20\" y=\"28\" font-family=\"sans-serif\" font-size=\"15\" font-weight=\"bold\" fill=\"#111827\">TRIA N6 Ternary Circuit Schematic (-1=Blue, 0=Gray, +1=Orange)</text>\n");

    // Draw wires first
    for (k, g) in gates.iter().enumerate() {
        let dst = pos[n_in + k];
        let p0 = pos[g.in0];
        let p1 = pos[g.in1];
        let c0 = trit_color(sigs[g.in0]);
        let c1 = trit_color(sigs[g.in1]);
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"2.2\"/>\n",
            p0.0 + 46.0, p0.1, dst.0 - 54.0, dst.1 - 10.0, c0
        ));
        svg.push_str(&format!(
            "  <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"2.2\"/>\n",
            p1.0 + 46.0, p1.1, dst.0 - 54.0, dst.1 + 10.0, c1
        ));
    }

    // Draw primary input nodes
    for i in 0..n_in {
        let (x, y) = pos[i];
        let col = trit_color(sigs[i]);
        svg.push_str(&format!(
            "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"92\" height=\"42\" rx=\"8\" fill=\"#f9fafb\" stroke=\"{}\" stroke-width=\"2.2\"/>\n",
            x - 46.0, y - 21.0, col
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"12\" font-weight=\"bold\" fill=\"#111827\">IN[{}] = {:+}</text>\n",
            x, y + 4.0, i, sigs[i]
        ));
    }

    // Draw N6 gate nodes
    for (k, g) in gates.iter().enumerate() {
        let node = n_in + k;
        let (x, y) = pos[node];
        let col = trit_color(sigs[node]);
        svg.push_str(&format!(
            "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"108\" height=\"52\" rx=\"8\" fill=\"#ffffff\" stroke=\"{}\" stroke-width=\"2.5\"/>\n",
            x - 54.0, y - 26.0, col
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"11\" font-weight=\"bold\" fill=\"#111827\">N6 G{} -&gt; {:+}</text>\n",
            x, y - 5.0, k, sigs[node]
        ));
        svg.push_str(&format!(
            "  <text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"10\" fill=\"#4b5563\">w=[{},{},{},{}]</text>\n",
            x, y + 13.0, g.w[0], g.w[1], g.w[2], g.w[3]
        ));
    }

    svg.push_str("</svg>\n");

    let out_val = sigs.last().copied().unwrap_or(0);
    Ok(obj(vec![
        ("mime_type", JsonValue::Str("image/svg+xml".to_string())),
        ("width", JsonValue::Int(width as i64)),
        ("height", JsonValue::Int(height as i64)),
        ("output", JsonValue::Int(out_val as i64)),
        (
            "signals",
            JsonValue::Array(sigs.iter().map(|&x| JsonValue::Int(x as i64)).collect()),
        ),
        ("svg", JsonValue::Str(svg)),
    ]))
}

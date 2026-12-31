use std::collections::BTreeMap;
use crate::rat::{BigInt, BigRat};

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
}

fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    let bytes = input.as_bytes();
    let mut i = 0usize;
    let mut tokens = Vec::new();
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        match b {
            b'+' => { tokens.push(Token::Plus); i += 1; }
            b'-' => { tokens.push(Token::Minus); i += 1; }
            b'*' => { tokens.push(Token::Star); i += 1; }
            b'/' => { tokens.push(Token::Slash); i += 1; }
            b'^' => { tokens.push(Token::Caret); i += 1; }
            b'(' => { tokens.push(Token::LParen); i += 1; }
            b')' => { tokens.push(Token::RParen); i += 1; }
            b',' => { tokens.push(Token::Comma); i += 1; }
            b'0'..=b'9' | b'.' => {
                let start = i;
                let mut seen_dot = b == b'.';
                i += 1;
                while i < bytes.len() {
                    let c = bytes[i];
                    if c.is_ascii_digit() {
                        i += 1;
                    } else if c == b'.' && !seen_dot {
                        seen_dot = true;
                        i += 1;
                    } else if c == b'e' || c == b'E' {
                        i += 1;
                        if i < bytes.len() && (bytes[i] == b'+' || bytes[i] == b'-') {
                            i += 1;
                        }
                        while i < bytes.len() && bytes[i].is_ascii_digit() {
                            i += 1;
                        }
                        break;
                    } else {
                        break;
                    }
                }
                let s = std::str::from_utf8(&bytes[start..i])
                    .map_err(|_| "invalid UTF-8 in number".to_string())?;
                tokens.push(Token::Num(s.to_string()));
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                let s = std::str::from_utf8(&bytes[start..i])
                    .map_err(|_| "invalid UTF-8 in identifier".to_string())?;
                tokens.push(Token::Ident(s.to_string()));
            }
            _ => return Err(format!("unexpected character '{}' at byte {}", b as char, i)),
        }
    }
    Ok(tokens)
}

// --- Exact BigRat Evaluator ---

struct RatParser<'a> {
    tokens: &'a [Token],
    pos: usize,
    vars: &'a BTreeMap<String, BigRat>,
}

impl<'a> RatParser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn parse_add(&mut self) -> Result<BigRat, String> {
        let mut left = self.parse_mul()?;
        while let Some(tok) = self.peek().cloned() {
            match tok {
                Token::Plus => {
                    self.pos += 1;
                    let r = self.parse_mul()?;
                    left = left.add(&r);
                }
                Token::Minus => {
                    self.pos += 1;
                    let r = self.parse_mul()?;
                    left = left.sub(&r);
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<BigRat, String> {
        let mut left = self.parse_unary()?;
        while let Some(tok) = self.peek().cloned() {
            match tok {
                Token::Star => {
                    self.pos += 1;
                    let r = self.parse_unary()?;
                    left = left.mul(&r);
                }
                Token::Slash => {
                    self.pos += 1;
                    let r = self.parse_unary()?;
                    left = left.div(&r)?;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<BigRat, String> {
        match self.peek() {
            Some(Token::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.pos += 1;
                Ok(self.parse_unary()?.neg())
            }
            _ => self.parse_pow(),
        }
    }

    fn parse_pow(&mut self) -> Result<BigRat, String> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.pos += 1;
            let exp = self.parse_unary()?;
            if !exp.den.is_one() {
                return Err("exact mode requires integer exponent for '^'".to_string());
            }
            let e_i64 = exp.num.to_i64().ok_or_else(|| "exponent out of i64 range".to_string())?;
            if e_i64.abs() > 10000 {
                return Err("exponent magnitude exceeds limit (10000)".to_string());
            }
            return base.pow_i32(e_i64 as i32);
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<BigRat, String> {
        let tok = self.peek().cloned().ok_or_else(|| "unexpected end of expression".to_string())?;
        match tok {
            Token::Num(s) => {
                self.pos += 1;
                BigRat::parse_str(&s)
            }
            Token::LParen => {
                self.pos += 1;
                let v = self.parse_add()?;
                if !matches!(self.peek(), Some(Token::RParen)) {
                    return Err("expected ')'".to_string());
                }
                self.pos += 1;
                Ok(v)
            }
            Token::Ident(name) => {
                self.pos += 1;
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.parse_add()?);
                            if matches!(self.peek(), Some(Token::Comma)) {
                                self.pos += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        return Err(format!("expected ')' after call to {}", name));
                    }
                    self.pos += 1;
                    self.eval_func(&name, &args)
                } else if let Some(v) = self.vars.get(&name) {
                    Ok(v.clone())
                } else {
                    Err(format!("unknown identifier '{}' in exact mode", name))
                }
            }
            _ => Err(format!("unexpected token {:?}", tok)),
        }
    }

    fn eval_func(&self, name: &str, args: &[BigRat]) -> Result<BigRat, String> {
        match name {
            "abs" => {
                if args.len() != 1 { return Err("abs expects 1 argument".to_string()); }
                Ok(args[0].abs())
            }
            "min" => {
                if args.is_empty() { return Err("min expects >= 1 argument".to_string()); }
                let mut best = args[0].clone();
                for a in &args[1..] {
                    if a < &best { best = a.clone(); }
                }
                Ok(best)
            }
            "max" => {
                if args.is_empty() { return Err("max expects >= 1 argument".to_string()); }
                let mut best = args[0].clone();
                for a in &args[1..] {
                    if a > &best { best = a.clone(); }
                }
                Ok(best)
            }
            "pow" => {
                if args.len() != 2 { return Err("pow expects 2 arguments".to_string()); }
                if !args[1].den.is_one() {
                    return Err("exact pow requires integer exponent".to_string());
                }
                let e = args[1].num.to_i64().ok_or_else(|| "exponent out of range".to_string())?;
                if !(-10000..=10000).contains(&e) {
                    return Err("exponent magnitude exceeds limit (10000)".to_string());
                }
                args[0].pow_i32(e as i32)
            }
            "gcd" => {
                if args.len() != 2 { return Err("gcd expects 2 arguments".to_string()); }
                if !args[0].den.is_one() || !args[1].den.is_one() {
                    return Err("gcd requires integers".to_string());
                }
                BigRat::new(BigInt::gcd(&args[0].num, &args[1].num), BigInt::one())
            }
            "lcm" => {
                if args.len() != 2 { return Err("lcm expects 2 arguments".to_string()); }
                if !args[0].den.is_one() || !args[1].den.is_one() {
                    return Err("lcm requires integers".to_string());
                }
                if args[0].is_zero() || args[1].is_zero() {
                    return Ok(BigRat::zero());
                }
                let g = BigInt::gcd(&args[0].num, &args[1].num);
                let (q, _) = args[0].num.abs().div_rem(&g)?;
                BigRat::new(q.mul(&args[1].num.abs()), BigInt::one())
            }
            "fact" => {
                if args.len() != 1 || !args[0].den.is_one() {
                    return Err("fact expects 1 non-negative integer".to_string());
                }
                let n = args[0].num.to_i64().ok_or_else(|| "fact argument out of range".to_string())?;
                if n < 0 || n > 2000 {
                    return Err("fact expects 0 <= n <= 2000".to_string());
                }
                let mut acc = BigInt::one();
                for k in 2..=(n as u32) {
                    acc = acc.mul_u32(k);
                }
                BigRat::new(acc, BigInt::one())
            }
            _ => Err(format!("unknown exact function '{}'", name)),
        }
    }
}

pub fn eval_expr_exact(input: &str, vars: &BTreeMap<String, BigRat>) -> Result<BigRat, String> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err("empty expression".to_string());
    }
    let mut p = RatParser { tokens: &tokens, pos: 0, vars };
    let val = p.parse_add()?;
    if p.pos != p.tokens.len() {
        return Err(format!("unexpected trailing token {:?}", p.tokens[p.pos]));
    }
    Ok(val)
}

// --- Float f64 Evaluator (supports trig/log/sqrt/constants) ---

struct FloatParser<'a> {
    tokens: &'a [Token],
    pos: usize,
    vars: &'a BTreeMap<String, f64>,
}

impl<'a> FloatParser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn parse_add(&mut self) -> Result<f64, String> {
        let mut left = self.parse_mul()?;
        while let Some(tok) = self.peek().cloned() {
            match tok {
                Token::Plus => { self.pos += 1; left += self.parse_mul()?; }
                Token::Minus => { self.pos += 1; left -= self.parse_mul()?; }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<f64, String> {
        let mut left = self.parse_unary()?;
        while let Some(tok) = self.peek().cloned() {
            match tok {
                Token::Star => { self.pos += 1; left *= self.parse_unary()?; }
                Token::Slash => {
                    self.pos += 1;
                    let r = self.parse_unary()?;
                    if r == 0.0 { return Err("division by zero".to_string()); }
                    left /= r;
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        match self.peek() {
            Some(Token::Plus) => { self.pos += 1; self.parse_unary() }
            Some(Token::Minus) => { self.pos += 1; Ok(-self.parse_unary()?) }
            _ => self.parse_pow(),
        }
    }

    fn parse_pow(&mut self) -> Result<f64, String> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some(Token::Caret)) {
            self.pos += 1;
            let exp = self.parse_unary()?;
            let res = base.powf(exp);
            if !res.is_finite() {
                return Err("non-finite result in power".to_string());
            }
            return Ok(res);
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        let tok = self.peek().cloned().ok_or_else(|| "unexpected end of expression".to_string())?;
        match tok {
            Token::Num(s) => {
                self.pos += 1;
                s.parse::<f64>().map_err(|_| format!("invalid number '{}'", s))
            }
            Token::LParen => {
                self.pos += 1;
                let v = self.parse_add()?;
                if !matches!(self.peek(), Some(Token::RParen)) {
                    return Err("expected ')'".to_string());
                }
                self.pos += 1;
                Ok(v)
            }
            Token::Ident(name) => {
                self.pos += 1;
                if matches!(self.peek(), Some(Token::LParen)) {
                    self.pos += 1;
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        loop {
                            args.push(self.parse_add()?);
                            if matches!(self.peek(), Some(Token::Comma)) {
                                self.pos += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.peek(), Some(Token::RParen)) {
                        return Err(format!("expected ')' after call to {}", name));
                    }
                    self.pos += 1;
                    self.eval_func(&name, &args)
                } else if let Some(&v) = self.vars.get(&name) {
                    Ok(v)
                } else {
                    match name.as_str() {
                        "pi" | "PI" => Ok(std::f64::consts::PI),
                        "e" | "E" => Ok(std::f64::consts::E),
                        "tau" | "TAU" => Ok(std::f64::consts::TAU),
                        _ => Err(format!("unknown identifier '{}'", name)),
                    }
                }
            }
            _ => Err(format!("unexpected token {:?}", tok)),
        }
    }

    fn eval_func(&self, name: &str, args: &[f64]) -> Result<f64, String> {
        let check1 = |n: &str| -> Result<f64, String> {
            if args.len() != 1 { Err(format!("{} expects 1 argument", n)) } else { Ok(args[0]) }
        };
        let res = match name {
            "abs" => check1(name)?.abs(),
            "sqrt" => {
                let x = check1(name)?;
                if x < 0.0 { return Err("sqrt domain error (x < 0)".to_string()); }
                x.sqrt()
            }
            "sin" => check1(name)?.sin(),
            "cos" => check1(name)?.cos(),
            "tan" => check1(name)?.tan(),
            "asin" => {
                let x = check1(name)?;
                if !(-1.0..=1.0).contains(&x) { return Err("asin domain error".to_string()); }
                x.asin()
            }
            "acos" => {
                let x = check1(name)?;
                if !(-1.0..=1.0).contains(&x) { return Err("acos domain error".to_string()); }
                x.acos()
            }
            "atan" => check1(name)?.atan(),
            "exp" => check1(name)?.exp(),
            "ln" => {
                let x = check1(name)?;
                if x <= 0.0 { return Err("ln domain error (x <= 0)".to_string()); }
                x.ln()
            }
            "log10" => {
                let x = check1(name)?;
                if x <= 0.0 { return Err("log10 domain error (x <= 0)".to_string()); }
                x.log10()
            }
            "log2" => {
                let x = check1(name)?;
                if x <= 0.0 { return Err("log2 domain error (x <= 0)".to_string()); }
                x.log2()
            }
            "floor" => check1(name)?.floor(),
            "ceil" => check1(name)?.ceil(),
            "round" => check1(name)?.round(),
            "pow" => {
                if args.len() != 2 { return Err("pow expects 2 arguments".to_string()); }
                args[0].powf(args[1])
            }
            "atan2" => {
                if args.len() != 2 { return Err("atan2 expects 2 arguments".to_string()); }
                args[0].atan2(args[1])
            }
            "min" => {
                if args.is_empty() { return Err("min expects >= 1 argument".to_string()); }
                let mut m = args[0];
                for &x in &args[1..] { if x < m { m = x; } }
                m
            }
            "max" => {
                if args.is_empty() { return Err("max expects >= 1 argument".to_string()); }
                let mut m = args[0];
                for &x in &args[1..] { if x > m { m = x; } }
                m
            }
            _ => return Err(format!("unknown float function '{}'", name)),
        };
        if !res.is_finite() {
            return Err(format!("non-finite result in {}", name));
        }
        Ok(res)
    }
}

pub fn eval_expr_float(input: &str, vars: &BTreeMap<String, f64>) -> Result<f64, String> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Err("empty expression".to_string());
    }
    let mut p = FloatParser { tokens: &tokens, pos: 0, vars };
    let val = p.parse_add()?;
    if p.pos != p.tokens.len() {
        return Err(format!("unexpected trailing token {:?}", p.tokens[p.pos]));
    }
    if !val.is_finite() {
        return Err("expression evaluated to non-finite value".to_string());
    }
    Ok(val)
}

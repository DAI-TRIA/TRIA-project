use std::cmp::Ordering;
use std::fmt;

const BASE: u64 = 1_000_000_000;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct BigInt {
    // sign: -1, 0, +1. If zero, digits is empty.
    pub sign: i8,
    // little-endian limbs in base 10^9
    pub limbs: Vec<u32>,
}

impl BigInt {
    pub fn zero() -> Self {
        BigInt { sign: 0, limbs: Vec::new() }
    }

    pub fn one() -> Self {
        BigInt { sign: 1, limbs: vec![1] }
    }

    pub fn from_i64(n: i64) -> Self {
        if n == 0 {
            return Self::zero();
        }
        let sign = if n < 0 { -1 } else { 1 };
        let mag = n.unsigned_abs();
        Self::from_u64_with_sign(sign, mag)
    }

    pub fn from_u64(n: u64) -> Self {
        if n == 0 {
            return Self::zero();
        }
        Self::from_u64_with_sign(1, n)
    }

    fn from_u64_with_sign(sign: i8, mut mag: u64) -> Self {
        let mut limbs = Vec::new();
        while mag > 0 {
            limbs.push((mag % BASE) as u32);
            mag /= BASE;
        }
        BigInt { sign, limbs }
    }

    pub fn is_zero(&self) -> bool {
        self.sign == 0 || self.limbs.is_empty()
    }

    pub fn is_neg(&self) -> bool {
        self.sign < 0
    }

    pub fn is_one(&self) -> bool {
        self.sign == 1 && self.limbs.len() == 1 && self.limbs[0] == 1
    }

    pub fn abs(&self) -> Self {
        if self.is_zero() {
            Self::zero()
        } else {
            BigInt { sign: 1, limbs: self.limbs.clone() }
        }
    }

    pub fn neg(&self) -> Self {
        if self.is_zero() {
            Self::zero()
        } else {
            BigInt { sign: -self.sign, limbs: self.limbs.clone() }
        }
    }

    fn normalize(&mut self) {
        while let Some(&0) = self.limbs.last() {
            self.limbs.pop();
        }
        if self.limbs.is_empty() {
            self.sign = 0;
        }
    }

    pub fn parse_str(s: &str) -> Result<Self, String> {
        let t = s.trim();
        if t.is_empty() {
            return Err("empty integer string".to_string());
        }
        let (sign, rest) = if let Some(r) = t.strip_prefix('-') {
            (-1i8, r)
        } else if let Some(r) = t.strip_prefix('+') {
            (1i8, r)
        } else {
            (1i8, t)
        };
        if rest.is_empty() || !rest.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("invalid integer '{}'", s));
        }
        let mut limbs = Vec::new();
        let bytes = rest.as_bytes();
        let mut end = bytes.len();
        while end > 0 {
            let start = if end >= 9 { end - 9 } else { 0 };
            let mut chunk: u32 = 0;
            for &b in &bytes[start..end] {
                chunk = chunk * 10 + (b - b'0') as u32;
            }
            limbs.push(chunk);
            end = start;
        }
        let mut bi = BigInt { sign, limbs };
        bi.normalize();
        Ok(bi)
    }

    pub fn to_i64(&self) -> Option<i64> {
        if self.is_zero() {
            return Some(0);
        }
        let mut acc: u128 = 0;
        for &limb in self.limbs.iter().rev() {
            acc = acc.checked_mul(BASE as u128)?.checked_add(limb as u128)?;
            if acc > (i64::MAX as u128) + 1 {
                return None;
            }
        }
        if self.sign > 0 {
            if acc <= i64::MAX as u128 {
                Some(acc as i64)
            } else {
                None
            }
        } else if acc == (i64::MAX as u128) + 1 {
            Some(i64::MIN)
        } else if acc <= i64::MAX as u128 {
            Some(-(acc as i64))
        } else {
            None
        }
    }

    pub fn to_f64(&self) -> f64 {
        if self.is_zero() {
            return 0.0;
        }
        let mut acc = 0.0f64;
        for &limb in self.limbs.iter().rev() {
            acc = acc * (BASE as f64) + (limb as f64);
        }
        if self.sign < 0 { -acc } else { acc }
    }

    fn cmp_abs(a: &[u32], b: &[u32]) -> Ordering {
        if a.len() != b.len() {
            return a.len().cmp(&b.len());
        }
        for i in (0..a.len()).rev() {
            if a[i] != b[i] {
                return a[i].cmp(&b[i]);
            }
        }
        Ordering::Equal
    }

    fn add_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let n = a.len().max(b.len());
        let mut res = Vec::with_capacity(n + 1);
        let mut carry: u64 = 0;
        for i in 0..n {
            let av = if i < a.len() { a[i] as u64 } else { 0 };
            let bv = if i < b.len() { b[i] as u64 } else { 0 };
            let sum = av + bv + carry;
            res.push((sum % BASE) as u32);
            carry = sum / BASE;
        }
        if carry > 0 {
            res.push(carry as u32);
        }
        res
    }

    // Assumes a >= b
    fn sub_abs(a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut res = Vec::with_capacity(a.len());
        let mut borrow: i64 = 0;
        for i in 0..a.len() {
            let av = a[i] as i64;
            let bv = if i < b.len() { b[i] as i64 } else { 0 };
            let mut diff = av - bv - borrow;
            if diff < 0 {
                diff += BASE as i64;
                borrow = 1;
            } else {
                borrow = 0;
            }
            res.push(diff as u32);
        }
        while let Some(&0) = res.last() {
            res.pop();
        }
        res
    }

    pub fn add(&self, other: &Self) -> Self {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        if self.sign == other.sign {
            let mut r = BigInt {
                sign: self.sign,
                limbs: Self::add_abs(&self.limbs, &other.limbs),
            };
            r.normalize();
            r
        } else {
            match Self::cmp_abs(&self.limbs, &other.limbs) {
                Ordering::Equal => Self::zero(),
                Ordering::Greater => {
                    let mut r = BigInt {
                        sign: self.sign,
                        limbs: Self::sub_abs(&self.limbs, &other.limbs),
                    };
                    r.normalize();
                    r
                }
                Ordering::Less => {
                    let mut r = BigInt {
                        sign: other.sign,
                        limbs: Self::sub_abs(&other.limbs, &self.limbs),
                    };
                    r.normalize();
                    r
                }
            }
        }
    }

    pub fn sub(&self, other: &Self) -> Self {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }
        let mut out = vec![0u64; self.limbs.len() + other.limbs.len()];
        for (i, &a) in self.limbs.iter().enumerate() {
            let mut carry: u64 = 0;
            for (j, &b) in other.limbs.iter().enumerate() {
                let prod = (a as u64) * (b as u64) + out[i + j] + carry;
                out[i + j] = prod % BASE;
                carry = prod / BASE;
            }
            if carry > 0 {
                out[i + other.limbs.len()] += carry;
            }
        }
        // Final carry propagation
        let mut carry: u64 = 0;
        let mut limbs = Vec::with_capacity(out.len() + 1);
        for v in out {
            let s = v + carry;
            limbs.push((s % BASE) as u32);
            carry = s / BASE;
        }
        while carry > 0 {
            limbs.push((carry % BASE) as u32);
            carry /= BASE;
        }
        let mut r = BigInt {
            sign: self.sign * other.sign,
            limbs,
        };
        r.normalize();
        r
    }

    pub fn mul_u32(&self, k: u32) -> Self {
        if self.is_zero() || k == 0 {
            return Self::zero();
        }
        let mut limbs = Vec::with_capacity(self.limbs.len() + 1);
        let mut carry: u64 = 0;
        for &a in &self.limbs {
            let prod = (a as u64) * (k as u64) + carry;
            limbs.push((prod % BASE) as u32);
            carry = prod / BASE;
        }
        if carry > 0 {
            limbs.push(carry as u32);
        }
        BigInt { sign: self.sign, limbs }
    }

    // Truncating division (q, r) with |r| < |other| and r having sign of self (or 0)
    pub fn div_rem(&self, other: &Self) -> Result<(Self, Self), String> {
        if other.is_zero() {
            return Err("division by zero".to_string());
        }
        if self.is_zero() {
            return Ok((Self::zero(), Self::zero()));
        }
        match Self::cmp_abs(&self.limbs, &other.limbs) {
            Ordering::Less => return Ok((Self::zero(), self.clone())),
            Ordering::Equal => {
                let q = BigInt { sign: self.sign * other.sign, limbs: vec![1] };
                return Ok((q, Self::zero()));
            }
            Ordering::Greater => {}
        }

        // Fast path: single-limb divisor
        if other.limbs.len() == 1 {
            let d = other.limbs[0] as u64;
            let mut q_limbs = vec![0u32; self.limbs.len()];
            let mut rem: u64 = 0;
            for i in (0..self.limbs.len()).rev() {
                let cur = rem * BASE + (self.limbs[i] as u64);
                q_limbs[i] = (cur / d) as u32;
                rem = cur % d;
            }
            let mut q = BigInt { sign: self.sign * other.sign, limbs: q_limbs };
            q.normalize();
            let r = if rem == 0 {
                Self::zero()
            } else {
                BigInt { sign: self.sign, limbs: vec![rem as u32] }
            };
            return Ok((q, r));
        }

        // Multi-limb long division using binary search per limb (base 10^9, ~30 steps/limb, rock-solid)
        let b_abs = other.abs();
        let mut q_limbs = vec![0u32; self.limbs.len()];
        let mut rem = Self::zero();
        for i in (0..self.limbs.len()).rev() {
            // rem = rem * BASE + self.limbs[i]
            if !rem.is_zero() {
                rem.limbs.insert(0, self.limbs[i]);
            } else if self.limbs[i] != 0 {
                rem = BigInt { sign: 1, limbs: vec![self.limbs[i]] };
            }
            if rem.cmp(&b_abs) == Ordering::Less {
                q_limbs[i] = 0;
                continue;
            }
            let mut lo: u32 = 1;
            let mut hi: u32 = (BASE - 1) as u32;
            let mut best: u32 = 0;
            while lo <= hi {
                let mid = lo + (hi - lo) / 2;
                let prod = b_abs.mul_u32(mid);
                match prod.cmp(&rem) {
                    Ordering::Equal => {
                        best = mid;
                        break;
                    }
                    Ordering::Less => {
                        best = mid;
                        lo = mid + 1;
                    }
                    Ordering::Greater => {
                        if mid == 0 {
                            break;
                        }
                        hi = mid - 1;
                    }
                }
            }
            q_limbs[i] = best;
            let sub_val = b_abs.mul_u32(best);
            rem = rem.sub(&sub_val);
        }
        let mut q = BigInt { sign: self.sign * other.sign, limbs: q_limbs };
        q.normalize();
        if !rem.is_zero() {
            rem.sign = self.sign;
        }
        Ok((q, rem))
    }

    pub fn gcd(a: &Self, b: &Self) -> Self {
        let mut x = a.abs();
        let mut y = b.abs();
        while !y.is_zero() {
            let (_, r) = x.div_rem(&y).unwrap();
            x = y;
            y = r;
        }
        x
    }

    pub fn pow_u32(&self, mut exp: u32) -> Self {
        let mut base = self.clone();
        let mut acc = Self::one();
        while exp > 0 {
            if exp & 1 == 1 {
                acc = acc.mul(&base);
            }
            exp >>= 1;
            if exp > 0 {
                base = base.mul(&base);
            }
        }
        acc
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.sign != other.sign {
            return self.sign.cmp(&other.sign);
        }
        if self.sign == 0 {
            return Ordering::Equal;
        }
        let c = Self::cmp_abs(&self.limbs, &other.limbs);
        if self.sign > 0 { c } else { c.reverse() }
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            return write!(f, "0");
        }
        if self.sign < 0 {
            write!(f, "-")?;
        }
        let last = self.limbs.len() - 1;
        write!(f, "{}", self.limbs[last])?;
        for i in (0..last).rev() {
            write!(f, "{:09}", self.limbs[i])?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct BigRat {
    pub num: BigInt,
    pub den: BigInt, // always > 0, gcd(|num|, den) == 1
}

impl BigRat {
    pub fn zero() -> Self {
        BigRat { num: BigInt::zero(), den: BigInt::one() }
    }

    pub fn one() -> Self {
        BigRat { num: BigInt::one(), den: BigInt::one() }
    }

    pub fn from_i64(n: i64) -> Self {
        BigRat { num: BigInt::from_i64(n), den: BigInt::one() }
    }

    pub fn new(num: BigInt, den: BigInt) -> Result<Self, String> {
        if den.is_zero() {
            return Err("rational denominator cannot be zero".to_string());
        }
        if num.is_zero() {
            return Ok(Self::zero());
        }
        let (mut n, mut d) = if den.is_neg() {
            (num.neg(), den.neg())
        } else {
            (num, den)
        };
        let g = BigInt::gcd(&n, &d);
        if !g.is_one() {
            let (nq, _) = n.div_rem(&g)?;
            let (dq, _) = d.div_rem(&g)?;
            n = nq;
            d = dq;
        }
        Ok(BigRat { num: n, den: d })
    }

    pub fn parse_str(s: &str) -> Result<Self, String> {
        let t = s.trim();
        if t.is_empty() {
            return Err("empty rational string".to_string());
        }
        if let Some(idx) = t.find('/') {
            let a = BigInt::parse_str(&t[..idx])?;
            let b = BigInt::parse_str(&t[idx + 1..])?;
            return Self::new(a, b);
        }
        // Scientific or decimal notation: [+-]?digits(.digits)?([eE][+-]?digits)?
        let (sign, rest) = if let Some(r) = t.strip_prefix('-') {
            (-1i8, r)
        } else if let Some(r) = t.strip_prefix('+') {
            (1i8, r)
        } else {
            (1i8, t)
        };
        let (mantissa, exp10): (&str, i32) = if let Some(epos) = rest.find(|c| c == 'e' || c == 'E') {
            let e = rest[epos + 1..]
                .parse::<i32>()
                .map_err(|_| format!("invalid exponent in '{}'", s))?;
            (&rest[..epos], e)
        } else {
            (rest, 0)
        };
        let (digits_str, frac_len): (String, i32) = if let Some(dpos) = mantissa.find('.') {
            let int_part = &mantissa[..dpos];
            let frac_part = &mantissa[dpos + 1..];
            if int_part.is_empty() && frac_part.is_empty() {
                return Err(format!("invalid decimal '{}'", s));
            }
            if !int_part.bytes().all(|b| b.is_ascii_digit()) || !frac_part.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("invalid decimal '{}'", s));
            }
            let mut combined = String::with_capacity(int_part.len() + frac_part.len());
            combined.push_str(int_part);
            combined.push_str(frac_part);
            (combined, frac_part.len() as i32)
        } else {
            if mantissa.is_empty() || !mantissa.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("invalid number '{}'", s));
            }
            (mantissa.to_string(), 0)
        };
        let mut num = BigInt::parse_str(&digits_str)?;
        if sign < 0 {
            num = num.neg();
        }
        let net_exp = exp10 - frac_len;
        if net_exp.abs() > 10000 {
            return Err("exponent magnitude exceeds limit (10000)".to_string());
        }
        let ten = BigInt::from_i64(10);
        if net_exp >= 0 {
            let factor = ten.pow_u32(net_exp as u32);
            Self::new(num.mul(&factor), BigInt::one())
        } else {
            let den = ten.pow_u32((-net_exp) as u32);
            Self::new(num, den)
        }
    }

    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    pub fn neg(&self) -> Self {
        BigRat { num: self.num.neg(), den: self.den.clone() }
    }

    pub fn abs(&self) -> Self {
        BigRat { num: self.num.abs(), den: self.den.clone() }
    }

    pub fn add(&self, other: &Self) -> Self {
        let n = self.num.mul(&other.den).add(&other.num.mul(&self.den));
        let d = self.den.mul(&other.den);
        Self::new(n, d).unwrap()
    }

    pub fn sub(&self, other: &Self) -> Self {
        let n = self.num.mul(&other.den).sub(&other.num.mul(&self.den));
        let d = self.den.mul(&other.den);
        Self::new(n, d).unwrap()
    }

    pub fn mul(&self, other: &Self) -> Self {
        let n = self.num.mul(&other.num);
        let d = self.den.mul(&other.den);
        Self::new(n, d).unwrap()
    }

    pub fn div(&self, other: &Self) -> Result<Self, String> {
        if other.is_zero() {
            return Err("division by zero".to_string());
        }
        let n = self.num.mul(&other.den);
        let d = self.den.mul(&other.num);
        Self::new(n, d)
    }

    pub fn pow_i32(&self, exp: i32) -> Result<Self, String> {
        if !(-10000..=10000).contains(&exp) {
            return Err("exponent magnitude exceeds limit (10000)".to_string());
        }
        if exp == 0 {
            return Ok(Self::one());
        }
        if exp > 0 {
            let e = exp as u32;
            Self::new(self.num.pow_u32(e), self.den.pow_u32(e))
        } else {
            if self.is_zero() {
                return Err("zero cannot be raised to a negative power".to_string());
            }
            let e = (-exp) as u32;
            Self::new(self.den.pow_u32(e), self.num.pow_u32(e))
        }
    }

    pub fn to_f64(&self) -> f64 {
        if self.is_zero() {
            return 0.0;
        }
        // High-precision decimal string parse to avoid overflow when both num and den are large
        let dec = self.to_decimal_string(20);
        dec.parse::<f64>().unwrap_or_else(|_| self.num.to_f64() / self.den.to_f64())
    }

    pub fn to_decimal_string(&self, digits: usize) -> String {
        let digits = digits.min(200);
        let neg = self.num.is_neg();
        let n_abs = self.num.abs();
        let (int_part, mut rem) = n_abs.div_rem(&self.den).unwrap();
        let mut out = String::new();
        if neg && (!int_part.is_zero() || !rem.is_zero()) {
            out.push('-');
        }
        out.push_str(&int_part.to_string());
        if digits == 0 {
            return out;
        }
        out.push('.');
        for _ in 0..digits {
            rem = rem.mul_u32(10);
            let (q, r) = rem.div_rem(&self.den).unwrap();
            let d = q.to_i64().unwrap_or(0);
            out.push((b'0' + (d as u8)) as char);
            rem = r;
        }
        out
    }
}

impl Ord for BigRat {
    fn cmp(&self, other: &Self) -> Ordering {
        let lhs = self.num.mul(&other.den);
        let rhs = other.num.mul(&self.den);
        lhs.cmp(&rhs)
    }
}

impl PartialOrd for BigRat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for BigRat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den.is_one() {
            write!(f, "{}", self.num)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

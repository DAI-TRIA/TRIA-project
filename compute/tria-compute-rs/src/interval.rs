#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundKind {
    ExactPoint,
    Enclosed,
}

impl BoundKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            BoundKind::ExactPoint => "EXACT_POINT",
            BoundKind::Enclosed => "ENCLOSED",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    pub lo: f64,
    pub hi: f64,
    pub kind: BoundKind,
}

// Portable 1-ULP outward rounding without relying on Rust 1.83+ next_up/next_down
fn ulp_down(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    if x == 0.0 {
        return -f64::from_bits(1);
    }
    let bits = x.to_bits();
    if x > 0.0 {
        f64::from_bits(bits - 1)
    } else {
        f64::from_bits(bits + 1)
    }
}

fn ulp_up(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    if x == 0.0 {
        return f64::from_bits(1);
    }
    let bits = x.to_bits();
    if x > 0.0 {
        f64::from_bits(bits + 1)
    } else {
        f64::from_bits(bits - 1)
    }
}

impl Interval {
    pub fn new(lo: f64, hi: f64) -> Result<Self, String> {
        if !lo.is_finite() || !hi.is_finite() {
            return Err("interval endpoints must be finite".to_string());
        }
        if lo > hi {
            return Err(format!("invalid interval: lo ({}) > hi ({})", lo, hi));
        }
        let kind = if lo == hi {
            BoundKind::ExactPoint
        } else {
            BoundKind::Enclosed
        };
        Ok(Interval { lo, hi, kind })
    }

    pub fn from_center_tol(center: f64, abs_tol: f64) -> Result<Self, String> {
        if !center.is_finite() || !abs_tol.is_finite() || abs_tol < 0.0 {
            return Err("center must be finite and tolerance must be >= 0".to_string());
        }
        if abs_tol == 0.0 {
            return Self::new(center, center);
        }
        let lo = ulp_down(center - abs_tol);
        let hi = ulp_up(center + abs_tol);
        Ok(Interval {
            lo,
            hi,
            kind: BoundKind::Enclosed,
        })
    }

    pub fn contains_zero(&self) -> bool {
        self.lo <= 0.0 && self.hi >= 0.0
    }

    pub fn width(&self) -> f64 {
        self.hi - self.lo
    }

    pub fn midpoint(&self) -> f64 {
        0.5 * (self.lo + self.hi)
    }

    pub fn add(&self, other: &Self) -> Result<Self, String> {
        let lo = ulp_down(self.lo + other.lo);
        let hi = ulp_up(self.hi + other.hi);
        if !lo.is_finite() || !hi.is_finite() {
            return Err("interval overflow in add".to_string());
        }
        Ok(Interval {
            lo,
            hi,
            kind: BoundKind::Enclosed,
        })
    }

    pub fn sub(&self, other: &Self) -> Result<Self, String> {
        let lo = ulp_down(self.lo - other.hi);
        let hi = ulp_up(self.hi - other.lo);
        if !lo.is_finite() || !hi.is_finite() {
            return Err("interval overflow in sub".to_string());
        }
        Ok(Interval {
            lo,
            hi,
            kind: BoundKind::Enclosed,
        })
    }

    pub fn mul(&self, other: &Self) -> Result<Self, String> {
        let p1 = self.lo * other.lo;
        let p2 = self.lo * other.hi;
        let p3 = self.hi * other.lo;
        let p4 = self.hi * other.hi;
        let min_v = p1.min(p2).min(p3).min(p4);
        let max_v = p1.max(p2).max(p3).max(p4);
        let lo = ulp_down(min_v);
        let hi = ulp_up(max_v);
        if !lo.is_finite() || !hi.is_finite() {
            return Err("interval overflow in mul".to_string());
        }
        Ok(Interval {
            lo,
            hi,
            kind: BoundKind::Enclosed,
        })
    }

    pub fn div(&self, other: &Self) -> Result<Self, String> {
        if other.contains_zero() {
            return Err("ZERO_CROSSING: interval division by an interval containing zero".to_string());
        }
        let inv = Interval {
            lo: ulp_down(1.0 / other.hi),
            hi: ulp_up(1.0 / other.lo),
            kind: BoundKind::Enclosed,
        };
        self.mul(&inv)
    }

    pub fn sqrt(&self) -> Result<Self, String> {
        if self.lo < 0.0 {
            return Err("DOMAIN_ERROR: sqrt of interval containing negative values".to_string());
        }
        let lo = if self.lo == 0.0 { 0.0 } else { ulp_down(self.lo.sqrt()) };
        let hi = ulp_up(self.hi.sqrt());
        Ok(Interval {
            lo,
            hi,
            kind: BoundKind::Enclosed,
        })
    }

    pub fn pow_u32(&self, n: u32) -> Result<Self, String> {
        if n == 0 {
            return Self::new(1.0, 1.0);
        }
        if n == 1 {
            return Ok(*self);
        }
        let e = n as i32;
        if n % 2 == 1 {
            let lo = ulp_down(self.lo.powi(e));
            let hi = ulp_up(self.hi.powi(e));
            if !lo.is_finite() || !hi.is_finite() {
                return Err("interval overflow in pow".to_string());
            }
            Ok(Interval { lo, hi, kind: BoundKind::Enclosed })
        } else {
            let a = self.lo.powi(e);
            let b = self.hi.powi(e);
            let lo = if self.contains_zero() { 0.0 } else { ulp_down(a.min(b)) };
            let hi = ulp_up(a.max(b));
            if !lo.is_finite() || !hi.is_finite() {
                return Err("interval overflow in pow".to_string());
            }
            Ok(Interval { lo, hi, kind: BoundKind::Enclosed })
        }
    }
}

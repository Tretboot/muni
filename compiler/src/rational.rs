//! Exact rational numbers.
//!
//! Every operation is checked. On overflow it returns `None`, and callers must
//! treat that as "not proved" or "stop". Nothing in Muni ever rounds silently.

use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rat {
    num: i128,
    den: i128, // always > 0, and gcd(num, den) == 1
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Rat {
    pub const ZERO: Rat = Rat { num: 0, den: 1 };
    pub const ONE: Rat = Rat { num: 1, den: 1 };

    pub const fn int(n: i64) -> Rat {
        Rat { num: n as i128, den: 1 }
    }

    pub fn new(num: i128, den: i128) -> Option<Rat> {
        if den == 0 || num == i128::MIN || den == i128::MIN {
            return None;
        }
        let g = gcd(num.unsigned_abs(), den.unsigned_abs()) as i128;
        let s = if den < 0 { -1 } else { 1 };
        Some(Rat { num: s * (num / g), den: s * (den / g) })
    }

    pub fn numer(self) -> i128 {
        self.num
    }
    pub fn denom(self) -> i128 {
        self.den
    }

    pub fn add(self, o: Rat) -> Option<Rat> {
        let g = gcd(self.den as u128, o.den as u128) as i128;
        let l = self.num.checked_mul(o.den / g)?;
        let r = o.num.checked_mul(self.den / g)?;
        Rat::new(l.checked_add(r)?, self.den.checked_mul(o.den / g)?)
    }
    pub fn neg(self) -> Rat {
        // `new` never lets i128::MIN in, so this cannot overflow.
        Rat { num: -self.num, den: self.den }
    }
    pub fn sub(self, o: Rat) -> Option<Rat> {
        self.add(o.neg())
    }
    pub fn mul(self, o: Rat) -> Option<Rat> {
        // Cancel first, so that intermediate products stay small.
        let a = Rat::new(self.num, o.den)?;
        let b = Rat::new(o.num, self.den)?;
        Rat::new(a.num.checked_mul(b.num)?, a.den.checked_mul(b.den)?)
    }
    pub fn div(self, o: Rat) -> Option<Rat> {
        if o.num == 0 {
            return None;
        }
        self.mul(Rat::new(o.den, o.num)?)
    }
    pub fn checked_cmp(self, o: Rat) -> Option<Ordering> {
        Some(self.sub(o)?.num.cmp(&0))
    }

    pub fn is_zero(self) -> bool {
        self.num == 0
    }
    pub fn is_pos(self) -> bool {
        self.num > 0
    }
    pub fn is_neg(self) -> bool {
        self.num < 0
    }

    /// Reads a plain decimal such as `12`, `0.8` or `-3.25`.
    pub fn parse_decimal(s: &str) -> Option<Rat> {
        let (neg, body) = match s.strip_prefix('-') {
            Some(r) => (true, r),
            None => (false, s),
        };
        let (whole, frac) = body.split_once('.').unwrap_or((body, ""));
        if whole.is_empty() || !whole.bytes().chain(frac.bytes()).all(|b| b.is_ascii_digit()) {
            return None;
        }
        let den = 10i128.checked_pow(u32::try_from(frac.len()).ok()?)?;
        let num: i128 = format!("{whole}{frac}").parse().ok()?;
        Rat::new(if neg { -num } else { num }, den)
    }

    /// Converts a measured float to an exact value, rounded to nine decimals.
    /// Returns `None` for NaN, infinities and values too large to represent.
    pub fn from_f64(x: f64) -> Option<Rat> {
        if !x.is_finite() || x.abs() > 1e24 {
            return None;
        }
        Rat::new((x * 1e9).round() as i128, 1_000_000_000)
    }

    pub fn to_f64(self) -> f64 {
        self.num as f64 / self.den as f64
    }

    /// `Some` if the value has a finite decimal form of at most `max` places.
    pub fn exact_decimal(self, max: u32) -> Option<String> {
        for places in 0..=max {
            let scale = 10i128.checked_pow(places)?;
            if scale % self.den == 0 {
                let n = self.num.checked_mul(scale / self.den)?;
                let (q, r) = (n.unsigned_abs() / scale as u128, n.unsigned_abs() % scale as u128);
                let sign = if n < 0 { "-" } else { "" };
                return Some(if places == 0 {
                    format!("{sign}{q}")
                } else {
                    format!("{sign}{q}.{r:0width$}", width = places as usize)
                });
            }
        }
        None
    }
}

impl fmt::Display for Rat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.exact_decimal(9) {
            Some(s) => f.write_str(&s),
            None => write!(f, "~{:.6}", self.to_f64()),
        }
    }
}

impl fmt::Debug for Rat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.num, self.den)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(s: &str) -> Rat {
        Rat::parse_decimal(s).unwrap()
    }

    #[test]
    fn decimals_are_exact() {
        assert_eq!(r("0.1").add(r("0.2")).unwrap(), r("0.3"));
        assert_eq!(r("-1.50").to_string(), "-1.5");
        assert_eq!(r("0.05").to_string(), "0.05");
        assert_eq!(Rat::new(1, 3).unwrap().to_string(), "~0.333333");
        assert!(Rat::parse_decimal("1.").is_some());
        assert!(Rat::parse_decimal(".5").is_none());
        assert!(Rat::parse_decimal("1e3").is_none());
    }

    #[test]
    fn overflow_is_reported_not_wrapped() {
        let big = Rat::new(i128::MAX, 1).unwrap();
        assert_eq!(big.add(Rat::ONE), None);
        assert_eq!(big.mul(Rat::int(2)), None);
        assert_eq!(Rat::ONE.div(Rat::ZERO), None);
        assert_eq!(Rat::from_f64(f64::NAN), None);
        assert_eq!(Rat::from_f64(f64::INFINITY), None);
    }
}

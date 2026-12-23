//! Physical dimensions and units. Values are stored in base units
//! (metre, kilogram, second, degree), so `80cm` and `0.8m` are the same number.

use crate::rational::Rat;
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Dim {
    pub length: i8,
    pub mass: i8,
    pub time: i8,
    pub angle: i8,
}

const fn dim(length: i8, mass: i8, time: i8, angle: i8) -> Dim {
    Dim { length, mass, time, angle }
}

pub const RATIO: Dim = dim(0, 0, 0, 0);

/// Quantity type name, its dimension, and the unit used when printing it.
const TYPES: &[(&str, Dim, &str)] = &[
    ("ratio", RATIO, ""),
    ("length", dim(1, 0, 0, 0), "m"),
    ("mass", dim(0, 1, 0, 0), "kg"),
    ("time", dim(0, 0, 1, 0), "s"),
    ("angle", dim(0, 0, 0, 1), "deg"),
    ("speed", dim(1, 0, -1, 0), "m/s"),
    ("acceleration", dim(1, 0, -2, 0), "m/s2"),
    ("turn_rate", dim(0, 0, -1, 1), "deg/s"),
    ("force", dim(1, 1, -2, 0), "N"),
    ("torque", dim(2, 1, -2, 0), "Nm"),
];

/// Unit name, numerator and denominator of its size in base units, dimension.
const UNITS: &[(&str, i64, i64, Dim)] = &[
    ("m", 1, 1, dim(1, 0, 0, 0)),
    ("cm", 1, 100, dim(1, 0, 0, 0)),
    ("mm", 1, 1000, dim(1, 0, 0, 0)),
    ("km", 1000, 1, dim(1, 0, 0, 0)),
    ("kg", 1, 1, dim(0, 1, 0, 0)),
    ("g", 1, 1000, dim(0, 1, 0, 0)),
    ("s", 1, 1, dim(0, 0, 1, 0)),
    ("ms", 1, 1000, dim(0, 0, 1, 0)),
    ("deg", 1, 1, dim(0, 0, 0, 1)),
    ("m/s", 1, 1, dim(1, 0, -1, 0)),
    ("cm/s", 1, 100, dim(1, 0, -1, 0)),
    ("m/s2", 1, 1, dim(1, 0, -2, 0)),
    ("deg/s", 1, 1, dim(0, 0, -1, 1)),
    ("N", 1, 1, dim(1, 1, -2, 0)),
    ("Nm", 1, 1, dim(2, 1, -2, 0)),
    ("%", 1, 100, RATIO),
];

pub fn unit(name: &str) -> Option<(Rat, Dim)> {
    let u = UNITS.iter().find(|u| u.0 == name)?;
    Some((Rat::new(u.1 as i128, u.2 as i128)?, u.3))
}
pub fn unit_names() -> impl Iterator<Item = &'static str> {
    UNITS.iter().map(|u| u.0)
}
pub fn type_named(name: &str) -> Option<Dim> {
    TYPES.iter().find(|t| t.0 == name).map(|t| t.1)
}
pub fn type_names() -> impl Iterator<Item = &'static str> {
    TYPES.iter().map(|t| t.0)
}

impl Dim {
    fn zip(self, o: Dim, f: fn(i8, i8) -> Option<i8>) -> Option<Dim> {
        Some(Dim {
            length: f(self.length, o.length)?,
            mass: f(self.mass, o.mass)?,
            time: f(self.time, o.time)?,
            angle: f(self.angle, o.angle)?,
        })
    }
    pub fn mul(self, o: Dim) -> Option<Dim> {
        self.zip(o, i8::checked_add)
    }
    pub fn div(self, o: Dim) -> Option<Dim> {
        self.zip(o, i8::checked_sub)
    }
    /// The unit suffix used when printing a value of this dimension.
    pub fn suffix(self) -> &'static str {
        TYPES.iter().find(|t| t.1 == self).map_or("", |t| t.2)
    }
    pub fn show(self, v: Rat) -> String {
        format!("{v}{}", self.suffix())
    }
}

impl fmt::Display for Dim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(t) = TYPES.iter().find(|t| t.1 == *self) {
            return f.write_str(t.0);
        }
        let parts = [("m", self.length), ("kg", self.mass), ("s", self.time), ("deg", self.angle)];
        let text: Vec<String> =
            parts.iter().filter(|p| p.1 != 0).map(|(n, e)| format!("{n}^{e}")).collect();
        f.write_str(&text.join("*"))
    }
}

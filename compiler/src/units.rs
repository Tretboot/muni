//! Physical dimensions and units. Values are stored in base units
//! (metre, kilogram, second, degree, degree Celsius, ampere, joule, byte), so `80cm`
//! and `0.8m` are the same number.

use crate::rational::Rat;
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Dim {
    pub length: i8,
    pub mass: i8,
    pub time: i8,
    pub angle: i8,
    /// Degrees Celsius. There is no kelvin, because its zero is somewhere else.
    pub temperature: i8,
    pub current: i8,
    /// Physics gives energy and torque the same dimension. Here they are different,
    /// so that one cannot be used for the other by accident.
    pub energy: i8,
    pub data: i8,
}

const NONE: Dim = Dim { length: 0, mass: 0, time: 0, angle: 0, temperature: 0, current: 0, energy: 0, data: 0 };

const fn dim(length: i8, mass: i8, time: i8, angle: i8) -> Dim {
    Dim { length, mass, time, angle, ..NONE }
}
const fn energy(energy: i8, time: i8, current: i8) -> Dim {
    Dim { energy, time, current, ..NONE }
}
const fn heat(temperature: i8, time: i8) -> Dim {
    Dim { temperature, time, ..NONE }
}
const fn data(data: i8, time: i8) -> Dim {
    Dim { data, time, ..NONE }
}

pub const RATIO: Dim = NONE;

/// Quantity type name, its dimension, and the unit used when printing it.
const TYPES: &[(&str, Dim, &str)] = &[
    ("ratio", RATIO, ""),
    ("length", dim(1, 0, 0, 0), "m"),
    ("area", dim(2, 0, 0, 0), "m2"),
    ("volume", dim(3, 0, 0, 0), "L"),
    ("mass", dim(0, 1, 0, 0), "kg"),
    ("time", dim(0, 0, 1, 0), "s"),
    ("frequency", dim(0, 0, -1, 0), "Hz"),
    ("angle", dim(0, 0, 0, 1), "deg"),
    ("speed", dim(1, 0, -1, 0), "m/s"),
    ("acceleration", dim(1, 0, -2, 0), "m/s2"),
    ("turn_rate", dim(0, 0, -1, 1), "deg/s"),
    ("flow", dim(3, 0, -1, 0), "L/min"),
    ("force", dim(1, 1, -2, 0), "N"),
    ("torque", dim(2, 1, -2, 0), "Nm"),
    ("pressure", dim(-1, 1, -2, 0), "kPa"),
    ("temperature", heat(1, 0), "degC"),
    ("warming", heat(1, -1), "degC/h"),
    ("energy", energy(1, 0, 0), "kWh"),
    ("power", energy(1, -1, 0), "W"),
    ("current", energy(0, 0, 1), "A"),
    ("voltage", energy(1, -1, -1), "V"),
    ("data", data(1, 0), "MB"),
    ("data_rate", data(1, -1), "MB/s"),
];

/// Unit name, numerator and denominator of its size in base units, dimension.
const UNITS: &[(&str, i64, i64, Dim)] = &[
    ("m", 1, 1, dim(1, 0, 0, 0)),
    ("cm", 1, 100, dim(1, 0, 0, 0)),
    ("mm", 1, 1000, dim(1, 0, 0, 0)),
    ("km", 1000, 1, dim(1, 0, 0, 0)),
    ("m2", 1, 1, dim(2, 0, 0, 0)),
    ("m3", 1, 1, dim(3, 0, 0, 0)),
    ("L", 1, 1000, dim(3, 0, 0, 0)),
    ("mL", 1, 1_000_000, dim(3, 0, 0, 0)),
    ("kg", 1, 1, dim(0, 1, 0, 0)),
    ("g", 1, 1000, dim(0, 1, 0, 0)),
    ("s", 1, 1, dim(0, 0, 1, 0)),
    ("ms", 1, 1000, dim(0, 0, 1, 0)),
    ("min", 60, 1, dim(0, 0, 1, 0)),
    ("h", 3600, 1, dim(0, 0, 1, 0)),
    ("Hz", 1, 1, dim(0, 0, -1, 0)),
    ("deg", 1, 1, dim(0, 0, 0, 1)),
    ("m/s", 1, 1, dim(1, 0, -1, 0)),
    ("cm/s", 1, 100, dim(1, 0, -1, 0)),
    ("km/h", 5, 18, dim(1, 0, -1, 0)),
    ("m/s2", 1, 1, dim(1, 0, -2, 0)),
    ("deg/s", 1, 1, dim(0, 0, -1, 1)),
    ("L/s", 1, 1000, dim(3, 0, -1, 0)),
    ("L/min", 1, 60_000, dim(3, 0, -1, 0)),
    ("L/h", 1, 3_600_000, dim(3, 0, -1, 0)),
    ("mL/h", 1, 3_600_000_000, dim(3, 0, -1, 0)),
    ("m3/h", 1, 3600, dim(3, 0, -1, 0)),
    ("N", 1, 1, dim(1, 1, -2, 0)),
    ("Nm", 1, 1, dim(2, 1, -2, 0)),
    ("Pa", 1, 1, dim(-1, 1, -2, 0)),
    ("kPa", 1000, 1, dim(-1, 1, -2, 0)),
    ("bar", 100_000, 1, dim(-1, 1, -2, 0)),
    ("degC", 1, 1, heat(1, 0)),
    ("degC/h", 1, 3600, heat(1, -1)),
    ("degC/min", 1, 60, heat(1, -1)),
    ("J", 1, 1, energy(1, 0, 0)),
    ("kJ", 1000, 1, energy(1, 0, 0)),
    ("Wh", 3600, 1, energy(1, 0, 0)),
    ("kWh", 3_600_000, 1, energy(1, 0, 0)),
    ("W", 1, 1, energy(1, -1, 0)),
    ("kW", 1000, 1, energy(1, -1, 0)),
    ("A", 1, 1, energy(0, 0, 1)),
    ("mA", 1, 1000, energy(0, 0, 1)),
    ("V", 1, 1, energy(1, -1, -1)),
    ("kB", 1000, 1, data(1, 0)),
    ("MB", 1_000_000, 1, data(1, 0)),
    ("GB", 1_000_000_000, 1, data(1, 0)),
    ("MB/s", 1_000_000, 1, data(1, -1)),
    ("%", 1, 100, RATIO),
    ("ppm", 1, 1_000_000, RATIO),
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
            temperature: f(self.temperature, o.temperature)?,
            current: f(self.current, o.current)?,
            energy: f(self.energy, o.energy)?,
            data: f(self.data, o.data)?,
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
    /// How many base units the printing unit has: 3 600 000 J for `kWh`.
    pub fn scale(self) -> Rat {
        unit(self.suffix()).map_or(Rat::ONE, |u| u.0)
    }
    pub fn show(self, v: Rat) -> String {
        // A quotient that does not fit has no short form in either unit.
        format!("{}{}", v.div(self.scale()).unwrap_or(v), self.suffix())
    }
}

impl fmt::Display for Dim {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(t) = TYPES.iter().find(|t| t.1 == *self) {
            return f.write_str(t.0);
        }
        let parts = [
            ("m", self.length),
            ("kg", self.mass),
            ("s", self.time),
            ("deg", self.angle),
            ("degC", self.temperature),
            ("A", self.current),
            ("J", self.energy),
            ("byte", self.data),
        ];
        let text: Vec<String> =
            parts.iter().filter(|p| p.1 != 0).map(|(n, e)| format!("{n}^{e}")).collect();
        f.write_str(&text.join("*"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_type_prints_in_a_unit_that_reads_back() {
        for (name, d, suffix) in TYPES {
            assert_eq!(type_named(name), Some(*d));
            assert_eq!(TYPES.iter().filter(|t| t.1 == *d).count(), 1, "{name} has the dimension of another type");
            if !suffix.is_empty() {
                assert_eq!(unit(suffix).map(|u| u.1), Some(*d), "{name}");
            }
            let v = d.scale().mul(Rat::new(5, 2).unwrap()).unwrap();
            assert_eq!(d.show(v), format!("2.5{suffix}"));
        }
        for (name, _, _, d) in UNITS {
            assert!(TYPES.iter().any(|t| t.1 == *d), "`{name}` has no type");
        }
    }

    #[test]
    fn units_of_different_fields_fit_together() {
        let get = |n: &str| unit(n).unwrap();
        // Volt times ampere times hour is watt hour, and litre per minute times minute is litre.
        for (a, b, c) in [("V", "A", "W"), ("W", "h", "Wh"), ("L/min", "min", "L"), ("km/h", "h", "km"), ("MB/s", "s", "MB"), ("degC/h", "h", "degC")] {
            let ((x, dx), (y, dy)) = (get(a), get(b));
            assert_eq!((x.mul(y), dx.mul(dy)), (Some(get(c).0), Some(get(c).1)), "{a} * {b}");
        }
        assert_ne!(get("J").1, get("Nm").1);
    }
}

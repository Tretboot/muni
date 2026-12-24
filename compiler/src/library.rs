//! The standard library: parts that come with the compiler.
//!
//! They are ordinary Muni source, and nothing here is trusted. A part is copied
//! into the agent that uses it, and the whole agent is proved afterwards.

use crate::ast::Part;
use crate::parser;

/// Module names and their source, as used in `std.<module>.<part>`.
pub const MODULES: &[(&str, &str)] = &[
    ("space", include_str!("../std/space.muni")),
    ("people", include_str!("../std/people.muni")),
    ("motion", include_str!("../std/motion.muni")),
    ("touch", include_str!("../std/touch.muni")),
    ("climate", include_str!("../std/climate.muni")),
    ("energy", include_str!("../std/energy.muni")),
    ("water", include_str!("../std/water.muni")),
    ("signal", include_str!("../std/signal.muni")),
];

/// The parts of a module, or `None` if there is no such module.
pub fn module(name: &str) -> Option<Vec<Part>> {
    let (_, src) = MODULES.iter().find(|m| m.0 == name)?;
    // A test makes sure that every module can be parsed.
    Some(parser::parse(src).map(|f| f.parts).unwrap_or_default())
}

/// A part as people read it.
pub struct Entry {
    /// Such as `std.space.keep_distance`.
    pub path: String,
    /// The comment above the part, on one line.
    pub about: String,
    pub source: &'static str,
}

pub fn entries() -> Vec<Entry> {
    let mut out = vec![];
    for (name, src) in MODULES {
        for p in module(name).unwrap_or_default() {
            let above: Vec<&str> = src[..p.span.start].trim_end().lines().rev().collect();
            let mut about: Vec<&str> =
                above.iter().map_while(|l| l.trim().strip_prefix("//")).map(str::trim).collect();
            about.reverse();
            let start = src[..p.span.start].trim_end().len() - above[..about.len()].iter().map(|l| l.len() + 1).sum::<usize>();
            out.push(Entry {
                path: format!("std.{name}.{}", p.name.text),
                about: about.join(" "),
                source: src[start..p.span.end].trim(),
            });
        }
    }
    out
}

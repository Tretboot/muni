//! What RFC 0004 promises to programs and engines. If one of these fails, the
//! change is one that others can notice, so read the RFC before changing the test.

use muni_compiler::library::MODULES;
use muni_compiler::{parser, IntentState};

const LANGUAGE: &str = include_str!("../../spec/language.md");
const LIBRARY: &str = include_str!("../../spec/standard-library.md");
const CHANGES: &str = include_str!("../../CHANGELOG.md");

#[test]
fn the_list_of_intent_states_is_the_one_in_the_specification() {
    let (_, section) = LANGUAGE.split_once("## Intent states").unwrap();
    let section = section.split("\n## ").next().unwrap();
    let written: Vec<&str> = section.lines().filter(|l| l.starts_with("| `")).collect();
    let real: Vec<String> = IntentState::all().map(|i| format!("| `{i}` | {} |", i.meaning())).collect();
    assert_eq!(written, real);
}

#[test]
fn the_parameters_of_the_library_are_the_ones_in_the_specification() {
    let (_, section) = LIBRARY.split_once("## Parameters").unwrap();
    for (module, src) in MODULES {
        for p in parser::parse(src).unwrap().parts {
            let start = format!("| `{}` | ", p.name.text);
            let row = section.lines().find(|l| l.starts_with(&start)).unwrap_or_else(|| panic!("std.{module}: {start}"));
            let row = row[start.len()..].trim_end_matches(" |");
            // Defaults are written as in the source: `nearest: length = 0.8m`.
            let real: Vec<String> = (p.params.iter())
                .map(|x| match &x.default {
                    None => format!("`{}`", x.name.text),
                    Some(d) => format!("`{}` {}", x.name.text, &src[d.span().start..d.span().end]),
                })
                .collect();
            assert_eq!(row, real.join(", "));
        }
    }
}

#[test]
fn this_version_is_in_the_change_log() {
    assert!(CHANGES.contains(concat!("\n## ", env!("CARGO_PKG_VERSION"), "\n")));
}

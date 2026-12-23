use muni_interfaces::{CueQuery, IntuitionLayer, Reading};

/// A small, predictable intuition layer for trying out programs and for tests.
///
/// It looks for a word of strength in the cue, such as "subtle" or "strong",
/// and compares that with how strong the signal is. It knows nothing about
/// people, context or time. Use a real engine for that.
#[derive(Clone, Debug, Default)]
pub struct ReferenceLayer;

const WORDS: &[(&[&str], f64)] = &[
    (&["no", "none", "absent", "calm"], 0.0),
    (&["faint", "subtle", "slight", "little", "small"], 0.25),
    (&["mild", "low", "some"], 0.35),
    (&["moderate", "medium", "clear"], 0.5),
    (&["strong", "high", "large", "wide"], 0.75),
    (&["very", "extreme", "intense", "full"], 0.95),
];
/// How far the signal can be from the cue before the match reaches zero.
const REACH: f64 = 0.4;

impl IntuitionLayer for ReferenceLayer {
    fn name(&self) -> String {
        "reference".into()
    }
    fn read(&mut self, q: &CueQuery) -> Option<Reading> {
        let cue = q.cue.to_lowercase();
        let expected = cue
            .split(|c: char| !c.is_alphanumeric())
            .find_map(|w| WORDS.iter().find(|(words, _)| words.contains(&w)).map(|x| x.1))
            .unwrap_or(0.5);
        let degree = (1.0 - (q.level - expected).abs() / REACH).max(0.0);
        Some(Reading { degree, intensity: q.level, state: q.intent })
    }
}

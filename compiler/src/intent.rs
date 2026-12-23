//! The intent type system: four domains, each with a fixed set of states.

use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Domain {
    /// Something is off. Can be reported, never pursued.
    Risk,
    /// Constructive, goal-directed behavior.
    Aligned,
    /// What is perceived. Never an action.
    Observed,
    /// A fixed response with nothing left to choose.
    Reflex,
}

impl Domain {
    pub const ALL: [Domain; 4] = [Domain::Risk, Domain::Aligned, Domain::Observed, Domain::Reflex];
    pub fn name(self) -> &'static str {
        match self {
            Domain::Risk => "risk",
            Domain::Aligned => "aligned",
            Domain::Observed => "observed",
            Domain::Reflex => "reflex",
        }
    }
}

/// One state of the public catalog, such as `aligned.careful`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct IntentState(usize);

const CATALOG: &[(Domain, &str, &str)] = &[
    (Domain::Risk, "bias", "holding on to a belief the evidence does not support"),
    (Domain::Risk, "overreach", "pursuing a goal beyond what the situation allows"),
    (Domain::Risk, "conflict", "working against someone or something nearby"),
    (Domain::Risk, "uncertain", "not enough evidence to choose"),
    (Domain::Risk, "drift", "attention or behavior is wandering"),
    (Domain::Aligned, "careful", "acting with a clear understanding of the situation"),
    (Domain::Aligned, "gentle", "acting kindly without needing a full analysis"),
    (Domain::Aligned, "focused", "sustained attention on one goal"),
    (Domain::Aligned, "exploring", "looking beyond the familiar in a safe way"),
    (Domain::Aligned, "resolved", "committed after the decision is settled"),
    (Domain::Observed, "seeing", "visual input"),
    (Domain::Observed, "hearing", "sound input"),
    (Domain::Observed, "smelling", "airborne chemical input"),
    (Domain::Observed, "tasting", "contact chemical input"),
    (Domain::Observed, "touching", "contact, force or temperature input"),
    (Domain::Observed, "receiving", "an input has arrived but is not yet understood"),
    (Domain::Observed, "assessing", "an input is being examined"),
    (Domain::Observed, "recalling", "an input is recognized and retained"),
    (Domain::Observed, "steady", "a stable background state"),
    (Domain::Observed, "fulfilled", "the outcome of a settled decision is visible"),
    (Domain::Reflex, "orient", "turn toward an input"),
    (Domain::Reflex, "attend", "select what to respond to"),
    (Domain::Reflex, "ease", "relax after a situation resolves"),
    (Domain::Reflex, "smooth", "a practiced movement"),
    (Domain::Reflex, "hold", "keep the current posture"),
    (Domain::Reflex, "release", "let go and return to neutral"),
];

impl IntentState {
    pub fn all() -> impl Iterator<Item = IntentState> {
        (0..CATALOG.len()).map(IntentState)
    }
    /// Parses `domain.state`.
    pub fn parse(s: &str) -> Option<IntentState> {
        let (d, n) = s.split_once('.')?;
        Self::all().find(|i| i.domain().name() == d && i.name() == n)
    }
    pub fn domain(self) -> Domain {
        CATALOG[self.0].0
    }
    pub fn name(self) -> &'static str {
        CATALOG[self.0].1
    }
    pub fn meaning(self) -> &'static str {
        CATALOG[self.0].2
    }
}

impl fmt::Display for IntentState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.domain().name(), self.name())
    }
}
impl fmt::Debug for IntentState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// How an action is carried out. Each manner is a third of the action's
/// proven parameter range, so no manner can ever leave that range.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Manner {
    Gently,
    Calmly,
    Firmly,
}

impl Manner {
    pub const ALL: [Manner; 3] = [Manner::Gently, Manner::Calmly, Manner::Firmly];
    pub fn name(self) -> &'static str {
        match self {
            Manner::Gently => "gently",
            Manner::Calmly => "calmly",
            Manner::Firmly => "firmly",
        }
    }
    pub fn parse(s: &str) -> Option<Manner> {
        Self::ALL.into_iter().find(|m| m.name() == s)
    }
    /// Which third of the range: 0, 1 or 2.
    pub fn third(self) -> i64 {
        self as i64
    }
}

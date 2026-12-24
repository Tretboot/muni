//! Turns an agent into proof obligations and discharges them.
//!
//! The argument is induction over ticks. If the invariants hold when the agent
//! starts, and every action keeps them whenever it is allowed to run, then they
//! hold at every tick, no matter which allowed action is picked each time. That
//! is why the intuition layer that picks them needs no trust.

pub mod kernel;
pub mod prover;
mod team;

pub use team::prove_team;

use crate::diag::{Diagnostic, Span};
use crate::linear::{Atom, Lin, Var};
use crate::model::{Action, Agent, Assert, Condition, Kind};
use crate::rational::Rat;
use kernel::{Certificate, Problem, Split};
use prover::Outcome;
use std::collections::BTreeMap;

/// Something that was proved, with the certificate the kernel accepted.
#[derive(Clone, Debug)]
pub struct Proof {
    /// What was proved, in plain words.
    pub claim: String,
    pub problem: Problem,
    pub certificate: Certificate,
}

/// What an obligation is about, for messages.
struct Claim<'a> {
    text: &'a str,
    span: Span,
    /// `None` for the start of the agent.
    action: Option<&'a Action>,
    /// What to do if it cannot be proved, if there is something better to say.
    help: Option<String>,
}

/// Returns the proofs that succeeded, and adds a message for each that failed.
pub fn prove(agent: &Agent, diags: &mut Vec<Diagnostic>) -> Vec<Proof> {
    let mut proofs = vec![];
    if prove_all(agent, diags, &mut proofs).is_none() {
        diags.push(too_large(agent.span));
    }
    proofs
}

fn too_large(span: Span) -> Diagnostic {
    Diagnostic::error(span, "not proved: this proof is too large or its numbers are too precise")
}

fn prove_all(agent: &Agent, diags: &mut Vec<Diagnostic>, proofs: &mut Vec<Proof>) -> Option<()> {
    let start = start_problem(agent)?;
    if matches!(prover::solve(&start), Outcome::Refuted(_)) {
        let span = agent.start.first().map_or(agent.span, |c| c.span);
        diags.push(Diagnostic::error(span, "this agent can never start: its start conditions contradict each other"));
        return Some(());
    }
    for a in &agent.asserts {
        let claim = Claim { text: &a.claim.text, span: a.claim.span, action: None, help: None };
        goal(agent, &start, &a.claim.atom, &a.when, |v| v, claim, diags, proofs)?;
    }
    for (text, span, atom) in var_ranges(agent, Var::Now)? {
        goal(agent, &start, &atom, &[], |v| v, Claim { text: &text, span, action: None, help: None }, diags, proofs)?;
    }

    // Each action: the invariants hold before it, and must hold after it.
    for action in &agent.actions {
        let mut step = Problem::default();
        step.atoms.extend(ranges(agent, Var::Now, false)?);
        for a in &agent.asserts {
            assume(a, &mut step)?;
        }
        step.atoms.extend(action.requires.iter().map(|c| c.atom.clone()));
        for (i, p) in action.params.iter().enumerate() {
            let v = Lin::var(Var::Param(i));
            step.atoms.push(Atom::ge(&v, &Lin::constant(p.lo))?);
            step.atoms.push(Atom::ge(&Lin::constant(p.hi), &v)?);
        }
        if matches!(prover::solve(&step), Outcome::Refuted(_)) {
            diags.push(
                Diagnostic::warning(action.span, format!("`{}` can never run", action.name))
                    .help("its `requires` contradicts the invariants or the declared ranges"),
            );
        }
        transition(agent, action, &mut step, |_| true)?;

        let next = |v| match v {
            Var::Now(i) => Var::Next(i),
            other => other,
        };
        for a in &agent.asserts {
            let claim = Claim { text: &a.claim.text, span: a.claim.span, action: Some(action), help: None };
            goal(agent, &step, &a.claim.atom, &a.when, next, claim, diags, proofs)?;
        }
        for (text, span, atom) in var_ranges(agent, Var::Next)? {
            let claim = Claim { text: &text, span, action: Some(action), help: None };
            goal(agent, &step, &atom, &[], |v| v, claim, diags, proofs)?;
        }
    }
    Some(())
}

/// What is known at the start: sensed values are in range and satisfy the
/// `start` conditions, and variables have their initial values.
fn start_problem(agent: &Agent) -> Option<Problem> {
    let mut p = Problem { atoms: ranges(agent, Var::Now, true)?, splits: vec![] };
    for (i, q) in agent.quantities.iter().enumerate() {
        if let Kind::Var { init } = q.kind {
            p.atoms.push(Atom::eq(&Lin::var(Var::Now(i)), &Lin::constant(init))?);
        }
    }
    p.atoms.extend(agent.start.iter().map(|c| c.atom.clone()));
    Some(p)
}

/// What is known about ranges. A variable's range is an obligation, so at the
/// start it must not be assumed.
fn ranges(agent: &Agent, var: fn(usize) -> Var, senses_only: bool) -> Option<Vec<Atom>> {
    let mut out = vec![];
    for (i, q) in agent.quantities.iter().enumerate() {
        if let (Some((lo, hi)), false) = (q.range, senses_only && matches!(q.kind, Kind::Var { .. })) {
            out.push(Atom::ge(&Lin::var(var(i)), &Lin::constant(lo))?);
            out.push(Atom::ge(&Lin::constant(hi), &Lin::var(var(i)))?);
        }
    }
    Some(out)
}

fn var_ranges(agent: &Agent, var: fn(usize) -> Var) -> Option<Vec<(String, Span, Atom)>> {
    let mut out = vec![];
    for (i, q) in agent.quantities.iter().enumerate() {
        if let (Some((lo, hi)), Kind::Var { .. }) = (q.range, &q.kind) {
            let v = Lin::var(var(i));
            let low = Atom::ge(&v, &Lin::constant(lo))?;
            let high = Atom::ge(&Lin::constant(hi), &v)?;
            out.push((format!("{} >= {}", q.name, q.dim.show(lo)), q.span, low));
            out.push((format!("{} <= {}", q.name, q.dim.show(hi)), q.span, high));
        }
    }
    Some(out)
}

/// Adds `claim when conditions` to what is known.
fn assume(a: &Assert, p: &mut Problem) -> Option<()> {
    if a.when.is_empty() {
        p.atoms.push(a.claim.atom.clone());
        return Some(());
    }
    let mut cases = vec![vec![a.claim.atom.clone()]];
    for w in &a.when {
        cases.extend(w.atom.negations()?.into_iter().map(|n| vec![n]));
    }
    p.splits.push(Split { cases });
    Some(())
}

/// Describes every value after the action. A sensor that reaches the end of its
/// range stays there, which gives three cases. Leaving out a quantity that nobody
/// asks about is always correct: less is known then.
fn transition(agent: &Agent, action: &Action, p: &mut Problem, about: impl Fn(usize) -> bool) -> Option<()> {
    for (i, q) in agent.quantities.iter().enumerate().filter(|(i, _)| about(*i)) {
        let (now, next) = (Lin::var(Var::Now(i)), Lin::var(Var::Next(i)));
        let effect = action.effects.iter().find(|e| e.target == i);
        let moved = match effect {
            None => now,
            Some(e) if e.set => e.value.clone(),
            Some(e) => now.add(&e.value)?,
        };
        let (drift, range) = match (&q.kind, q.range) {
            (Kind::Var { .. }, _) | (Kind::Sense { .. }, None) => {
                p.atoms.push(Atom::eq(&next, &moved)?);
                continue;
            }
            (Kind::Sense { drift }, Some(r)) => (*drift, r),
        };
        let (lo, hi) = (Lin::constant(range.0), Lin::constant(range.1));
        let Some(d) = drift else {
            p.atoms.push(Atom::ge(&next, &lo)?);
            p.atoms.push(Atom::ge(&hi, &next)?);
            continue;
        };
        let raw = if d.is_zero() {
            moved
        } else {
            let v = Lin::var(Var::Drift(i));
            p.atoms.push(Atom::ge(&v, &Lin::constant(d.neg()))?);
            p.atoms.push(Atom::ge(&Lin::constant(d), &v)?);
            moved.add(&v)?
        };
        p.splits.push(Split {
            cases: vec![
                vec![Atom::eq(&next, &raw)?, Atom::ge(&raw, &lo)?, Atom::ge(&hi, &raw)?],
                vec![Atom::eq(&next, &lo)?, Atom::ge(&lo, &raw)?],
                vec![Atom::eq(&next, &hi)?, Atom::ge(&raw, &hi)?],
            ],
        });
    }
    Some(())
}

/// Proves one claim by refuting its opposite.
#[allow(clippy::too_many_arguments)]
fn goal(
    agent: &Agent,
    known: &Problem,
    claim_atom: &Atom,
    when: &[Condition],
    rename: impl Fn(Var) -> Var,
    claim: Claim,
    diags: &mut Vec<Diagnostic>,
    proofs: &mut Vec<Proof>,
) -> Option<()> {
    let mut p = known.clone();
    p.atoms.extend(when.iter().map(|w| w.atom.rename(&rename)));
    let mut opposite = claim_atom.rename(&rename).negations()?;
    if opposite.len() == 1 {
        p.atoms.append(&mut opposite);
    } else {
        p.splits.push(Split { cases: opposite.into_iter().map(|a| vec![a]).collect() });
    }
    let place = match claim.action {
        None => "when the agent starts".to_string(),
        Some(a) => format!("after `{}`", a.name),
    };
    match prover::solve(&p) {
        Outcome::Refuted(certificate) => match kernel::check(&p, &certificate) {
            Ok(()) => proofs.push(Proof {
                claim: format!("`{}` holds {place}", claim.text),
                problem: p,
                certificate,
            }),
            Err(why) => diags.push(Diagnostic::error(
                claim.span,
                format!("internal error: the kernel rejected a proof ({why:?}), so this is not proved"),
            )),
        },
        Outcome::Possible(model) => {
            let help = claim.help.unwrap_or_else(|| match claim.action {
                None => "add what must be true at the beginning, as in `start when ...`".to_string(),
                Some(a) if a.requires.is_empty() && !a.is_reflex() => {
                    format!("add `requires ...` to `{}` so that it only runs when this is safe", a.name)
                }
                Some(a) => format!("tighten `{}`, or the ranges and drift it relies on", a.name),
            });
            diags.push(
                Diagnostic::error(claim.span, format!("cannot prove that `{}` holds {place}", claim.text))
                    .note(format!("counterexample: {}", describe(agent, claim.action, &p, &model)))
                    .help(help),
            );
        }
        Outcome::GaveUp => diags.push(too_large(claim.span)),
    }
    Some(())
}

/// Lists the values that matter: those that occur in the counterexample.
fn describe(agent: &Agent, action: Option<&Action>, p: &Problem, model: &BTreeMap<Var, Rat>) -> String {
    let relevant = relevant(p);
    let mut parts = vec![];
    for (v, value) in model.iter().filter(|(v, _)| relevant.contains(v)) {
        parts.push(match *v {
            Var::Now(i) => format!("{} = {}", agent.quantities[i].name, agent.quantities[i].dim.show(*value)),
            Var::Next(i) => {
                format!("{} becomes {}", agent.quantities[i].name, agent.quantities[i].dim.show(*value))
            }
            Var::Param(i) => match action {
                Some(a) => format!("{} = {}", a.params[i].name, a.params[i].dim.show(*value)),
                None => continue,
            },
            Var::Drift(i) => {
                format!("{} drifts by {}", agent.quantities[i].name, agent.quantities[i].dim.show(*value))
            }
        });
    }
    // `Next` sorts between `Now` and `Param`, but reads best at the end.
    parts.sort_by_key(|s| s.contains(" becomes "));
    parts.join(", ")
}

/// Variables connected to the failed claim, which is the last thing added.
fn relevant(p: &Problem) -> std::collections::BTreeSet<Var> {
    let last = p.atoms.last().into_iter().chain(p.splits.last().into_iter().flat_map(|s| s.cases.iter().flatten()));
    let mut seen: std::collections::BTreeSet<Var> = match p.atoms.last() {
        Some(a) if !a.expr.is_constant() => a.expr.terms.keys().copied().collect(),
        _ => last.flat_map(|a| a.expr.terms.keys().copied()).collect(),
    };
    loop {
        let before = seen.len();
        let groups = (p.atoms.iter().map(std::slice::from_ref))
            .chain(p.splits.iter().flat_map(|s| s.cases.iter().map(Vec::as_slice)));
        for g in groups {
            for a in g {
                if a.expr.terms.keys().any(|v| seen.contains(v)) {
                    seen.extend(a.expr.terms.keys().copied());
                }
            }
        }
        if seen.len() == before {
            return seen;
        }
    }
}

/// Values for every quantity that satisfy the start conditions, if there are any.
pub fn starting_point(agent: &Agent) -> Option<Vec<Rat>> {
    match prover::solve(&start_problem(agent)?) {
        Outcome::Possible(m) => {
            Some((0..agent.quantities.len()).map(|i| m.get(&Var::Now(i)).copied().unwrap_or(Rat::ZERO)).collect())
        }
        _ => None,
    }
}

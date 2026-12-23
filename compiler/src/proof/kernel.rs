//! The proof kernel: the only code that decides whether something is proved.
//!
//! To prove a claim we show that its opposite is impossible. A problem is a
//! list of comparisons with zero that all hold, plus case splits of which at
//! least one case holds. A certificate shows that no assignment satisfies them:
//!
//! - `Combine` multiplies some of the comparisons by numbers and adds them up,
//!   so that every variable cancels and a false statement such as `-1 >= 0`
//!   is left.
//! - `Split` picks a case split and refutes every one of its cases.
//!
//! The prover that finds certificates is not trusted. It can be slow, wrong or
//! replaced, but a certificate that this file accepts is a proof.

use crate::linear::{Atom, Lin, Rel};
use crate::rational::Rat;

/// At least one of the cases holds. Each case is a list of comparisons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split {
    pub cases: Vec<Vec<Atom>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Problem {
    pub atoms: Vec<Atom>,
    pub splits: Vec<Split>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Certificate {
    /// Pairs of a comparison's index and its multiplier.
    Combine(Vec<(usize, Rat)>),
    /// Inside a case, its comparisons are added to the end of the list.
    Split { split: usize, cases: Vec<Certificate> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejected {
    UnknownIndex,
    NegativeMultiplier,
    NotContradictory,
    WrongNumberOfCases,
    Overflow,
}

/// Accepts only if `cert` shows that `problem` has no solution.
pub fn check(problem: &Problem, cert: &Certificate) -> Result<(), Rejected> {
    check_in(&mut problem.atoms.clone(), &problem.splits, cert)
}

fn check_in(atoms: &mut Vec<Atom>, splits: &[Split], cert: &Certificate) -> Result<(), Rejected> {
    match cert {
        Certificate::Combine(parts) => {
            let mut sum = Lin::default();
            let mut strict = false;
            for (i, k) in parts {
                let atom = atoms.get(*i).ok_or(Rejected::UnknownIndex)?;
                // Multiplying by a negative number flips an inequality.
                if k.is_neg() && atom.rel != Rel::Eq {
                    return Err(Rejected::NegativeMultiplier);
                }
                strict |= k.is_pos() && atom.rel == Rel::Gt;
                sum = sum.add_scaled(*k, &atom.expr).ok_or(Rejected::Overflow)?;
            }
            // The comparisons imply `sum >= 0`, or `sum > 0` if one was strict.
            let false_sum = sum.constant.is_neg() || (strict && sum.constant.is_zero());
            if sum.is_constant() && false_sum {
                Ok(())
            } else {
                Err(Rejected::NotContradictory)
            }
        }
        Certificate::Split { split, cases } => {
            let split = splits.get(*split).ok_or(Rejected::UnknownIndex)?;
            if split.cases.len() != cases.len() {
                return Err(Rejected::WrongNumberOfCases);
            }
            for (case, cert) in split.cases.iter().zip(cases) {
                let before = atoms.len();
                atoms.extend(case.iter().cloned());
                let result = check_in(atoms, splits, cert);
                atoms.truncate(before);
                result?;
            }
            Ok(())
        }
    }
}

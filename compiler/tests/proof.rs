//! Tests the prover and the kernel against each other and against brute force.

use muni_compiler::linear::{Atom, Lin, Rel, Var};
use muni_compiler::proof::kernel::{check, Certificate, Problem, Rejected, Split};
use muni_compiler::proof::prover::{solve, Outcome};
use muni_compiler::Rat;

struct Rng(u64);
impl Rng {
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        lo + (self.0 % (hi - lo + 1) as u64) as i64
    }
    fn atom(&mut self, vars: usize) -> Atom {
        let mut e = Lin::constant(Rat::int(self.range(-6, 6)));
        for v in 0..vars {
            e = e.add_scaled(Rat::int(self.range(-3, 3)), &Lin::var(Var::Now(v))).unwrap();
        }
        Atom::new(e, [Rel::Ge, Rel::Ge, Rel::Gt, Rel::Eq][self.range(0, 3) as usize])
    }
}

fn satisfied(p: &Problem, value: impl Fn(Var) -> Rat + Copy) -> bool {
    let holds = |a: &Atom| a.holds(value).unwrap();
    p.atoms.iter().all(holds) && p.splits.iter().all(|s| s.cases.iter().any(|c| c.iter().all(holds)))
}

#[test]
fn random_problems_agree_with_brute_force() {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut refuted, mut possible) = (0, 0);
    for _ in 0..4000 {
        let p = Problem {
            atoms: (0..rng.range(1, 6)).map(|_| rng.atom(3)).collect(),
            splits: (0..rng.range(0, 3))
                .map(|_| Split {
                    cases: (0..rng.range(1, 3)).map(|_| (0..rng.range(1, 2)).map(|_| rng.atom(3)).collect()).collect(),
                })
                .collect(),
        };
        match solve(&p) {
            Outcome::Refuted(cert) => {
                refuted += 1;
                assert_eq!(check(&p, &cert), Ok(()), "{p:?}");
                // Half steps from -3 to 3 in every direction.
                for i in 0..13i64.pow(3) {
                    let at = |v: Var| {
                        let Var::Now(k) = v else { unreachable!() };
                        Rat::new((i / 13i64.pow(k as u32) % 13 - 6) as i128, 2).unwrap()
                    };
                    assert!(!satisfied(&p, at), "refuted, but has a solution: {p:?}");
                }
            }
            Outcome::Possible(model) => {
                possible += 1;
                assert!(satisfied(&p, |v| model.get(&v).copied().unwrap_or(Rat::ZERO)), "{p:?} {model:?}");
            }
            Outcome::GaveUp => panic!("gave up on a small problem: {p:?}"),
        }
    }
    assert!(refuted > 500 && possible > 500, "unbalanced: {refuted} {possible}");
}

#[test]
fn the_kernel_rejects_bad_certificates() {
    // x >= 1 and -x >= 0 contradict each other.
    let x = Lin::var(Var::Now(0));
    let one = Lin::constant(Rat::ONE);
    let p = Problem {
        atoms: vec![Atom::ge(&x, &one).unwrap(), Atom::ge(&Lin::default(), &x).unwrap()],
        splits: vec![],
    };
    let combine = |a: i64, b: i64| Certificate::Combine(vec![(0, Rat::int(a)), (1, Rat::int(b))]);
    assert_eq!(check(&p, &combine(1, 1)), Ok(()));
    assert_eq!(check(&p, &combine(1, 2)), Err(Rejected::NotContradictory));
    assert_eq!(check(&p, &combine(0, 0)), Err(Rejected::NotContradictory));
    assert_eq!(check(&p, &combine(-1, -1)), Err(Rejected::NegativeMultiplier));
    assert_eq!(check(&p, &Certificate::Combine(vec![(9, Rat::ONE)])), Err(Rejected::UnknownIndex));
    assert_eq!(check(&p, &Certificate::Split { split: 0, cases: vec![] }), Err(Rejected::UnknownIndex));

    // A case split must refute every case.
    let p = Problem { atoms: vec![], splits: vec![Split { cases: vec![p.atoms.clone(), vec![]] }] };
    let short = Certificate::Split { split: 0, cases: vec![combine(1, 1)] };
    assert_eq!(check(&p, &short), Err(Rejected::WrongNumberOfCases));
    let bad = Certificate::Split { split: 0, cases: vec![combine(1, 1), Certificate::Combine(vec![])] };
    assert_eq!(check(&p, &bad), Err(Rejected::NotContradictory));
}

#[test]
fn a_zero_sum_is_only_false_if_something_was_strict() {
    // x >= 0 and -x >= 0 is possible (x = 0), but x > 0 and -x >= 0 is not.
    let x = Lin::var(Var::Now(0));
    let minus = x.scale(Rat::int(-1)).unwrap();
    let cert = Certificate::Combine(vec![(0, Rat::ONE), (1, Rat::ONE)]);
    for (rel, expected) in [(Rel::Ge, Err(Rejected::NotContradictory)), (Rel::Gt, Ok(()))] {
        let p = Problem {
            atoms: vec![Atom::new(x.clone(), rel), Atom::new(minus.clone(), Rel::Ge)],
            splits: vec![],
        };
        assert_eq!(check(&p, &cert), expected);
    }
}

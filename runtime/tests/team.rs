//! Teams keep their promises, whatever the intuition layer says.

use muni_compiler::{check, IntentState, Rat, Report};
use muni_interfaces::{Command, CueQuery, IntuitionLayer, Reading, TeamRecord, World};
use muni_runtime::{Disturbance, ReferenceLayer, SimWorld, TeamExecutor};

const GARAGE: &str = include_str!("../../examples/garage.muni");

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }
}

/// Answers at random, and remembers whose signals it was asked about.
struct Wild(Rng, Vec<String>);
impl IntuitionLayer for Wild {
    fn name(&self) -> String {
        "wild".into()
    }
    fn read(&mut self, q: &CueQuery) -> Option<Reading> {
        self.1.push(q.signal.clone());
        let mut roll = || self.0.below(1001) as f64 / 1000.0;
        Some(Reading { degree: roll(), intensity: roll(), state: IntentState::parse("aligned.careful").unwrap() })
    }
}

fn run(report: &Report, d: Disturbance, seed: u64, ticks: usize, layer: &mut dyn IntuitionLayer) -> Vec<TeamRecord> {
    let team = &report.proved_program().unwrap().teams[0];
    let mut world = SimWorld::new(&team.joint, d, seed).unwrap();
    let mut ex = TeamExecutor::start(report, None, &mut world).unwrap();
    (0..ticks).map(|_| ex.step(&mut world, layer).unwrap()).collect()
}

#[track_caller]
fn assert_safe(records: &[TeamRecord], source: &str) {
    for r in records {
        let members = r.members.values().all(|m| m.invariants_hold && m.breaches.is_empty());
        assert!(r.invariants_hold && members, "{r:#?}\n{source}");
    }
}

#[test]
fn two_chargers_share_a_fuse() {
    let report = check(GARAGE);
    let mut wild = Wild(Rng(5), vec![]);
    for seed in 0..10 {
        assert_safe(&run(&report, Disturbance::Random, seed, 300, &mut wild), GARAGE);
    }
    assert!(wild.1.iter().any(|s| s == "left.driver.hurry") && wild.1.iter().any(|s| s == "right.driver.hurry"));

    let records = run(&report, Disturbance::Random, 1, 500, &mut ReferenceLayer);
    assert_safe(&records, GARAGE);
    let charged = records.iter().filter(|r| r.members.values().all(|m| m.goal_gap == 0.0)).count();
    assert!(charged > 400, "both cars charged in only {charged} of 500 ticks");
    // Each of them sees at once what the other one did.
    for r in &records {
        assert_eq!(r.members["left"].values["neighbor.draw"], r.members["right"].values["draw"]);
        assert!(r.members["left"].values["draw"] + r.members["right"].values["draw"] <= 24.0);
    }
    assert!(records.iter().any(|r| r.members["left"].values["draw"] + r.members["right"].values["draw"] > 20.0));
}

/// Random corridors, in which carts and the floor move by random amounts.
#[test]
fn accepted_random_teams_are_safe() {
    let mut rng = Rng(11);
    let (mut accepted, mut rejected) = (0, 0);
    for case in 0..300 {
        let mut n = |lo: u64, hi: u64| lo + rng.below(hi - lo + 1);
        let (step, back, floor, assumed, margin) = (n(1, 4), n(0, 4), n(0, 2), n(2, 8), n(12, 24));
        let agent = |name: &str| {
            format!(
                r#"agent {name} {{
  state: observed.seeing intent: aligned.careful
  sense gap: length in 0m..5m drift {assumed}dm
  sense mood: ratio in 0..1
  start when gap >= 2m
  reflex back {{ gap += {back}dm }}
  action near(by: length in 0m..{step}dm) requires gap >= {margin}dm {{ gap -= by }}
  action wait {{}}
  fallback back
  perceive all {{
    when mood is sensed with "a" {{ intend near }}
    when mood is sensed with "b" {{ intend wait }}
  }}
}}
"#
            )
        };
        let source = format!(
            "{}{}team T {{ agent a: A agent b: B agent c: A link a.gap = b.gap = c.gap drift {floor}dm invariant apart {{ assert a.gap >= 1m }} }}",
            agent("A"),
            agent("B")
        )
        .replace("dm", " * 0.1m");
        let report = check(&source);
        assert!(report.program.is_some(), "{:?}\n{source}", report.diagnostics);
        if !report.is_proved() {
            rejected += 1;
            continue;
        }
        accepted += 1;
        for d in [Disturbance::Worst, Disturbance::Random] {
            assert_safe(&run(&report, d, case, 60, &mut Wild(Rng(case + 1), vec![])), &source);
        }
    }
    assert!(accepted > 20 && rejected > 20, "unbalanced: {accepted} {rejected}");
}

/// A world in which the fuse of the left charger is shorted: a reading goes missing.
struct Broken(SimWorld, u32);
impl World for Broken {
    fn sense(&mut self, q: &str) -> Option<Rat> {
        if self.1 >= 5 && q == "left.driver.hurry" { None } else { self.0.sense(q) }
    }
    fn act(&mut self, c: &Command) {
        self.1 += 1;
        self.0.act(c);
    }
}

#[test]
fn a_broken_assumption_of_one_holds_back_all() {
    let report = check(GARAGE);
    let team = &report.proved_program().unwrap().teams[0];
    let mut world = Broken(SimWorld::new(&team.joint, Disturbance::None, 1).unwrap(), 0);
    let mut ex = TeamExecutor::start(&report, None, &mut world).unwrap();
    for tick in 0..8 {
        let r = ex.step(&mut world, &mut ReferenceLayer).unwrap();
        assert_eq!(r.members.values().all(|m| m.fallback), tick >= 5, "{r:#?}");
    }
}

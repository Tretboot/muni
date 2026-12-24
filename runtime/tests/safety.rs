//! Tries to break proven programs at run time.

use muni_compiler::{check, IntentState, Rat, Report};
use muni_interfaces::{Command, CueQuery, IntuitionLayer, Reading, TickRecord, Verdict, World};
use muni_runtime::{Disturbance, Executor, ReferenceLayer, SimWorld, StartError};

const OBSERVER: &str = include_str!("../../examples/observer.muni");
const GRIPPER: &str = include_str!("../../examples/gripper.muni");
const CART: &str = include_str!("../../examples/cart.muni");
const TANK: &str = include_str!("../../examples/tank.muni");
const ROOM: &str = include_str!("../../examples/room.muni");
const BATTERY: &str = include_str!("../../examples/battery.muni");
const COMPANION: &str = include_str!("../../examples/companion.muni");

/// Answers with whatever is most likely to cause trouble.
struct Hostile(u64);
impl Hostile {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 >> 8
    }
    fn number(&mut self) -> f64 {
        let n = self.next();
        [f64::NAN, f64::INFINITY, -1e300, 1e300, 0.0, 1.0, -0.0, (n % 1000) as f64 / 999.0][(n / 1000 % 8) as usize]
    }
}
impl IntuitionLayer for Hostile {
    fn name(&self) -> String {
        "hostile".into()
    }
    fn read(&mut self, _: &CueQuery) -> Option<Reading> {
        let states: Vec<IntentState> = IntentState::all().collect();
        let state = states[self.next() as usize % states.len()];
        (self.next() % 10 != 0).then(|| Reading { degree: self.number(), intensity: self.number(), state })
    }
}

/// Matches every cue as well as possible, with a fixed state.
struct Always(&'static str);
impl IntuitionLayer for Always {
    fn name(&self) -> String {
        "always".into()
    }
    fn read(&mut self, _: &CueQuery) -> Option<Reading> {
        Some(Reading { degree: 1.0, intensity: 1.0, state: IntentState::parse(self.0).unwrap() })
    }
}

fn run(report: &Report, d: Disturbance, seed: u64, ticks: u64, layer: &mut dyn IntuitionLayer) -> Vec<TickRecord> {
    let agent = &report.program.as_ref().unwrap().agents[0];
    let mut world = SimWorld::new(agent, d, seed).unwrap();
    let mut ex = Executor::start(report, None, &mut world).unwrap();
    (0..ticks).map(|_| ex.step(&mut world, layer).unwrap()).collect()
}

#[track_caller]
fn assert_safe(records: &[TickRecord], src: &str) {
    for r in records {
        assert!(r.invariants_hold && r.breaches.is_empty(), "{r:#?}\n{src}");
    }
}

#[test]
fn a_hostile_intuition_layer_cannot_break_the_invariants() {
    for src in [OBSERVER, GRIPPER, COMPANION, ROOM, BATTERY, TANK, CART] {
        let report = check(src);
        for seed in 0..30 {
            for d in [Disturbance::Random, Disturbance::Worst, Disturbance::None] {
                assert_safe(&run(&report, d, seed, 300, &mut Hostile(seed + 1)), src);
            }
        }
    }
}

/// The end-to-end check of the proof core: random programs that it accepts
/// must be safe in the worst simulated world.
#[test]
fn accepted_random_programs_are_safe() {
    let mut rng = Hostile(99);
    let (mut accepted, mut rejected) = (0, 0);
    for seed in 0..1500 {
        let mut n = |lo: u64, hi: u64| lo + rng.next() % (hi - lo + 1);
        let limit = n(5, 9);
        let src = format!(
            "agent R {{
               state: observed.seeing intent: aligned.exploring
               sense gap: length in 0m..{top}dm drift {drift}cm
               var load: force in 0N..20N = {load}N
               start when gap >= {start}dm
               reflex back {{ gap += {back}cm load = {rest}N }}
               action near(step: length in 0cm..{step}cm) requires gap >= {room}dm and load <= {cap}N {{ gap -= step load += {more}N }}
               action drop(amount: force in 1N..{amount}N) requires load >= {amount}N {{ load -= amount }}
               fallback back
               perceive x {{
                 when gap is sensed with \"far\" {{ intend firmly.near() }}
                 when gap is sensed with \"near\" {{ intend drop() }}
               }}
               invariant safe {{
                 assert gap >= {limit}dm
                 assert load <= {heavy}N when gap <= {close}dm
               }}
             }}",
            top = n(20, 30), drift = n(0, 10), load = n(0, 8), start = n(limit - 1, limit + 4),
            back = n(6, 25), rest = n(0, 6), step = n(0, 25), room = n(limit, limit + 7), more = n(0, 3), cap = n(3, 14),
            amount = n(1, 9), heavy = n(8, 20), close = n(limit, limit + 4),
        )
        // There is no decimetre in the language, so write it as a product.
        .replace("dm", "0cm");
        let report = check(&src);
        if report.program.is_none() {
            panic!("the template is broken: {:?}", report.diagnostics);
        }
        if !report.is_proved() {
            rejected += 1;
            continue;
        }
        accepted += 1;
        for d in [Disturbance::Worst, Disturbance::Random] {
            assert_safe(&run(&report, d, seed, 120, &mut Always("aligned.exploring")), &src);
            assert_safe(&run(&report, d, seed, 120, &mut Hostile(seed + 1)), &src);
        }
    }
    assert!(accepted > 60 && rejected > 300, "unbalanced: {accepted} accepted, {rejected} rejected");
}

#[test]
fn unproved_programs_do_not_run() {
    let report = check(include_str!("../../examples/rejected.muni"));
    let agent = &report.program.as_ref().unwrap().agents[0];
    let mut world = SimWorld::new(agent, Disturbance::None, 0).unwrap();
    assert_eq!(Executor::start(&report, None, &mut world).err(), Some(StartError::NotProved));
}

#[test]
fn start_conditions_are_checked_against_the_world() {
    let report = check(OBSERVER);
    let agent = &report.program.as_ref().unwrap().agents[0];
    let mut world = SimWorld::new(agent, Disturbance::None, 0).unwrap();
    assert!(world.set("distance(self, human)", Rat::parse_decimal("0.9").unwrap()));
    assert!(matches!(Executor::start(&report, None, &mut world), Err(StartError::NotReady(_))));
    assert!(matches!(Executor::start(&report, Some("X"), &mut world), Err(StartError::NoSuchAgent(_))));
}

/// Behaves like the simulation, until the person teleports or the sensor dies.
struct Broken {
    inner: SimWorld,
    tick: u64,
    reading: Option<Rat>,
}
impl World for Broken {
    fn sense(&mut self, q: &str) -> Option<Rat> {
        if self.tick == 5 && q.starts_with("distance") { self.reading } else { self.inner.sense(q) }
    }
    fn act(&mut self, c: &Command) {
        self.tick += 1;
        self.inner.act(c);
    }
}

#[test]
fn broken_assumptions_are_reported_and_trigger_the_fallback() {
    let report = check(OBSERVER);
    let agent = &report.program.as_ref().unwrap().agents[0];
    for reading in [None, Some(Rat::parse_decimal("0.1").unwrap())] {
        let inner = SimWorld::new(agent, Disturbance::None, 0).unwrap();
        let mut world = Broken { inner, tick: 0, reading };
        let mut ex = Executor::start(&report, None, &mut world).unwrap();
        for tick in 0..6 {
            let r = ex.step(&mut world, &mut Always("aligned.gentle")).unwrap();
            assert_eq!(r.breaches.is_empty(), tick != 5, "{r:?}");
            if tick == 5 {
                assert!(r.fallback && r.action == "retreat", "{r:?}");
                assert!(r.candidates.iter().all(|c| c.verdict == Verdict::HeldBack));
            }
        }
    }
}

#[test]
fn a_risk_state_holds_back_everything_but_reflexes() {
    let report = check(OBSERVER);
    let calm = run(&report, Disturbance::None, 0, 1, &mut Always("aligned.gentle"));
    assert_eq!(calm[0].action, "yield_space");
    let risky = run(&report, Disturbance::None, 0, 1, &mut Always("risk.uncertain"));
    assert_eq!((risky[0].action.as_str(), risky[0].fallback), ("retreat", true));
    assert_eq!(risky[0].risk.as_deref(), Some("risk.uncertain"));
}

#[test]
fn manner_picks_a_third_of_the_proven_range() {
    for (manner, expected) in [("gently", 0.05), ("calmly", 0.15), ("firmly", 0.25)] {
        let src = format!(
            "agent M {{ state: observed.seeing intent: aligned.careful
               var x: length in 0m..1m = 0m
               reflex stop {{}}
               action to(at: length in 0m..0.3m) {{ x = at }}
               fallback stop
               perceive p {{ when x >= 0m {{ intend {manner}.to() }} }} }}"
        );
        let r = run(&check(&src), Disturbance::None, 0, 1, &mut ReferenceLayer);
        // A plain comparison has medium intensity, so the middle of each third.
        assert!((r[0].args["at"] - expected).abs() < 1e-9, "{manner}: {:?}", r[0].args);
    }
}

#[test]
fn runs_are_repeatable() {
    let report = check(OBSERVER);
    let go = |seed| run(&report, Disturbance::Random, seed, 50, &mut ReferenceLayer);
    assert_eq!(go(3), go(3));
    assert_ne!(go(3), go(4));
}

#[test]
fn the_companion_minds_feelings_and_uses_all_it_can_do() {
    let report = check(COMPANION);
    let mut met = 0;
    let mut seen = std::collections::BTreeSet::new();
    for d in [Disturbance::Random, Disturbance::Worst] {
        for seed in 0..5 {
            for r in run(&report, d, seed, 1000, &mut ReferenceLayer) {
                // It never comes closer to someone who is tense.
                if r.values["human.stress"] > 0.3 {
                    assert!(!["come_closer", "catch_up"].contains(&r.action.as_str()), "{r:?}");
                }
                met += u32::from(r.goal_gap == 0.0);
                seen.insert(r.action);
            }
        }
    }
    assert!(met > 1000, "the goals were met in only {met} of 10000 ticks");
    for a in ["come_closer", "stay", "give_space", "catch_up", "take_time", "step_back and slow_down"] {
        assert!(seen.contains(a), "`{a}` was never used: {seen:?}");
    }
}

#[test]
fn a_room_and_a_battery_do_their_work() {
    let share = |src: &str, action: &str| {
        let (report, mut n, mut met) = (check(src), 0, 0);
        for seed in 0..5 {
            for r in run(&report, Disturbance::Random, seed, 500, &mut ReferenceLayer) {
                n += u32::from(r.action == action);
                met += u32::from(r.goal_gap == 0.0);
            }
        }
        (n, met)
    };
    for (src, actions) in [(ROOM, ["warm", "cool", "leave_as_is"]), (BATTERY, ["spend", "save", "top_up"]), (TANK, ["fill", "drain", "balance"])] {
        for a in actions {
            let (n, met) = share(src, a);
            assert!(n > 0, "`{a}` was never used");
            assert!(met > 1500, "the goals were met in only {met} of 2500 ticks");
        }
    }
}

#[test]
fn several_fallbacks_run_together() {
    let report = check(COMPANION);
    for r in run(&report, Disturbance::Worst, 1, 50, &mut Always("risk.uncertain")) {
        assert!(r.fallback || r.action == "step_back" || r.action == "slow_down", "{r:?}");
        if r.fallback {
            assert_eq!(r.action, "step_back and slow_down");
        }
    }
}

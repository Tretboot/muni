//! Agents in worlds that are separate programs.
#![cfg(unix)]

use muni_compiler::{check, Report};
use muni_interfaces::TickRecord;
use muni_runtime::{Executor, ExternalWorld, ReferenceLayer};
use std::path::Path;
use std::time::{Duration, Instant};

const ROOM: &str = include_str!("../../examples/room.muni");
const CART: &str = include_str!("../../examples/cart.muni");
const BATTERY: &str = include_str!("../../examples/battery.muni");

fn world(report: &Report, program: &str, args: &[&str]) -> std::io::Result<ExternalWorld> {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    ExternalWorld::start(program, &args, &report.program.as_ref().unwrap().agents[0], Duration::from_millis(5000))
}

fn bridge(file: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../bridges").join(file).to_string_lossy().into()
}

fn run(source: &str, args: &[&str], ticks: usize) -> Vec<TickRecord> {
    let report = check(source);
    let mut world = world(&report, "python3", args).unwrap();
    let mut ex = Executor::start(&report, None, &mut world).unwrap();
    let records = (0..ticks).map(|_| ex.step(&mut world, &mut ReferenceLayer).unwrap()).collect();
    assert_eq!(world.failure(), None);
    records
}

fn broken(records: &[TickRecord]) -> usize {
    records.iter().filter(|r| !r.breaches.is_empty()).count()
}

#[test]
fn a_simulated_room_stays_livable_and_pleasant() {
    let room = bridge("room.py");
    let mild = run(ROOM, &[&room], 500);
    assert!(mild.iter().all(|r| r.invariants_hold && r.breaches.is_empty()), "{:?}", mild.iter().find(|r| !r.breaches.is_empty()));
    assert!(mild.iter().filter(|r| r.goal_gap == 0.0).count() > 450);
    assert!(mild.iter().any(|r| r.action == "warm"));
    // The walls lose more than the program assumed, and nobody hides it.
    assert!(broken(&run(ROOM, &[&room, "--outside", "-25"], 50)) > 0);
}

#[test]
#[ignore = "needs `pip install mujoco`"]
fn a_cart_with_real_physics_keeps_its_distance() {
    let cart = bridge("mujoco_cart.py");
    for seed in ["1", "2", "3"] {
        let light = run(CART, &[&cart, "--seed", seed], 300);
        assert!(light.iter().all(|r| r.invariants_hold && r.breaches.is_empty()), "{:?}", light.iter().find(|r| !r.breaches.is_empty()));
        for action in ["come_closer", "give_space", "stay"] {
            assert!(light.iter().any(|r| r.action == action), "`{action}` was never used");
        }
        // Too heavy for the motor. The proof does not know, but the runtime notices.
        assert!(broken(&run(CART, &[&cart, "--seed", seed, "--load", "400"], 300)) > 0);
    }
}

const HELLO: &str = r#"read l; echo '{"type":"hello","protocol":1,"name":"test","new":1,"values":{"home.charge":5,"sun.power":2000,"owner.worry":0.1,"extra":1}}';"#;

#[test]
fn values_are_exchanged_in_the_units_that_people_use() {
    // Answers only if the question is the expected one.
    let script = format!(
        r#"{HELLO} read l; case "$l" in *'"args":{{"amount":'0.*'"expected":{{"home.charge":'0.*) echo '{{"type":"values","id":1,"values":{{"home.charge":5.2,"sun.power":0,"owner.worry":0}}}}';; esac; read l"#
    );
    let report = check(BATTERY);
    let mut w = world(&report, "sh", &["-c", &script]).unwrap();
    let mut ex = Executor::start(&report, None, &mut w).unwrap();
    let first = ex.step(&mut w, &mut ReferenceLayer).unwrap();
    assert_eq!((first.action.as_str(), first.values["home.charge"]), ("save", 5.0 * 3.6e6));
    assert_eq!(w.failure(), None);
    let second = ex.step(&mut w, &mut ReferenceLayer).unwrap();
    assert_eq!((second.values["home.charge"], second.breaches.len()), (5.2 * 3.6e6, 0));
}

#[test]
fn a_failing_world_is_noticed_and_never_waited_for() {
    let report = check(BATTERY);
    for (after, reason) in [
        ("sleep 30", "took longer"),
        ("exit 1", "the simulator"),
        ("read l; echo nonsense; sleep 1", "bad answer"),
        (r#"read l; echo '{"type":"error","message":"out of paper"}'; sleep 1"#, "out of paper"),
    ] {
        let args = ["-c".to_string(), format!("{HELLO} {after}")];
        let agent = &report.program.as_ref().unwrap().agents[0];
        let mut w = ExternalWorld::start("sh", &args, agent, Duration::from_millis(300)).unwrap();
        let mut ex = Executor::start(&report, None, &mut w).unwrap();
        let started = Instant::now();
        ex.step(&mut w, &mut ReferenceLayer).unwrap();
        for _ in 0..3 {
            let r = ex.step(&mut w, &mut ReferenceLayer).unwrap();
            assert!(r.fallback && r.breaches.len() == 3, "{r:?}");
        }
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(w.failure().unwrap().contains(reason), "{:?}", w.failure());
    }
    // Another version, and a first value that is missing.
    assert!(world(&report, "sh", &["-c", r#"read l; echo '{"type":"hello","protocol":2,"name":"x","values":{}}'"#]).is_err());
    let mut empty = world(&report, "sh", &["-c", r#"read l; echo '{"type":"hello","protocol":1,"name":"x","values":{}}'; read l"#]).unwrap();
    assert!(Executor::start(&report, None, &mut empty).is_err());
}

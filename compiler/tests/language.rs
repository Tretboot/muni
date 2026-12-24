use muni_compiler::{check, Severity};

const OBSERVER: &str = include_str!("../../examples/observer.muni");
const GRIPPER: &str = include_str!("../../examples/gripper.muni");
const CART: &str = include_str!("../../examples/cart.muni");
const TANK: &str = include_str!("../../examples/tank.muni");
const ROOM: &str = include_str!("../../examples/room.muni");
const BATTERY: &str = include_str!("../../examples/battery.muni");
const COMPANION: &str = include_str!("../../examples/companion.muni");
const REJECTED: &str = include_str!("../../examples/rejected.muni");

/// Uses everything that parts can contain.
const PARTS: &str = r#"
const NEAR = 1m
part keep(what: name, least: length = NEAR, step: length = 2 * least / 10) {
  sense gap(self, what): length in 0m..5m drift 0.1m
  start when gap(self, what) >= least
  guard gap(self, what) >= least + 0.1m
  reflex back { gap(self, what) += step }
  action near(by: length in 0m..step) requires gap(self, what) >= least + (step + 0.1m) { gap(self, what) -= by }
  action rest {}
  fallback back
  perceive space {
    when gap(self, what) is sensed with "wide open" { intend gently.near() }
    when gap(self, what) < 2m { intend near(step / 2) }
  }
  invariant safe { assert gap(self, what) >= least }
  goal close { prefer gap(self, what) <= 2 * least }
}
agent A {
  state: observed.seeing
  intent: aligned.careful
  use keep(what = human.hand)
}
"#;

/// A small valid agent. Tests replace parts of it.
const BASE: &str = r#"
agent A {
  state: observed.seeing
  intent: aligned.careful
  sense gap: length in 0m..5m drift 0.1m
  var push: force in 0N..10N = 0N
  start when gap >= 1m
  reflex back { gap += 0.2m push = 0N }
  action near(step: length in 0m..0.2m) requires gap >= 1.3m { gap -= step }
  fallback back
  perceive space { when gap is sensed with "wide open" { intend gently.near() } }
  invariant safe { assert gap >= 1m }
}
"#;

fn messages(src: &str) -> String {
    check(src).diagnostics.iter().map(|d| d.render("t.muni", src)).collect()
}

#[track_caller]
fn rejects(from: &str, to: &str, expected: &str) {
    assert!(BASE.contains(from), "the base program has no `{from}`");
    let src = BASE.replace(from, to);
    let r = check(&src);
    assert!(!r.is_proved(), "accepted: {src}");
    let text = messages(&src);
    assert!(text.contains(expected), "expected `{expected}` in:\n{text}");
}

#[test]
fn examples_behave_as_documented() {
    assert!(check(BASE).is_proved(), "{}", messages(BASE));
    for src in [OBSERVER, GRIPPER, COMPANION, ROOM, BATTERY, TANK, CART] {
        assert!(check(src).is_proved(), "{}", messages(src));
        assert!(check(src).diagnostics.is_empty(), "{}", messages(src));
    }
    let text = messages(REJECTED);
    assert!(text.contains("holds after `approach`") && text.contains("counterexample"), "{text}");
}

#[test]
fn unsafe_actions_are_rejected() {
    // `gap >= 1.3m` in the base program is exactly enough. A hair less is not.
    rejects("gap >= 1.3m", "gap >= 1.299m", "cannot prove that `gap >= 1m` holds after `near`");
    rejects("requires gap >= 1.3m", "", "add `requires");
    // The fallback itself must beat the drift.
    rejects("gap += 0.2m", "gap += 0.09m", "holds after `back`");
    // A sensor that can jump cannot be held to anything.
    rejects(" drift 0.1m\n", "\n", "this quantity can jump");
    rejects("start when gap >= 1m", "", "when the agent starts");
    rejects("start when gap >= 1m", "start when gap >= 1m and gap < 1m", "can never start");
    // The range of a variable is checked like an invariant.
    rejects("push = 0N }", "push = 11N }", "`push <= 10N` holds after `back`");
    rejects("force in 0N..10N = 0N", "force in 0N..10N = 11N", "when the agent starts");
}

#[test]
fn a_sensor_at_the_end_of_its_range_is_handled() {
    // Moving away at the far end keeps the reading at 5m, which is still fine.
    assert!(check(&BASE.replace("assert gap >= 1m", "assert gap >= 1m assert gap <= 5m")).is_proved());
    // The saturated case is real: this is only false when the reading sticks.
    rejects("assert gap >= 1m", "assert gap >= 1m assert gap < 5m", "cannot prove");
}

#[test]
fn intent_types_are_enforced() {
    rejects("intent: aligned.careful", "intent: risk.overreach", "must start with `aligned.`");
    rejects("state: observed.seeing", "state: aligned.careful", "must start with `observed.`");
    rejects("near(step: length in 0m..0.2m)", "near(step: length in 0m..0.2m): risk.bias", "constructive intent");
    rejects("near(step: length in 0m..0.2m)", "near(step: length in 0m..0.2m): reflex.hold", "constructive intent");
    rejects("reflex back", "reflex back(x: length in 0m..1m)", "cannot have parameters");
    rejects("fallback back", "fallback near", "cannot be the fallback");
    rejects("reflex back {", "reflex back requires gap > 2m {", "cannot be the fallback");
    rejects("aligned.careful", "aligned.carefull", "did you mean `aligned.careful`");
}

#[test]
fn units_and_names_are_checked() {
    rejects("assert gap >= 1m", "assert gap >= 1N", "expected length, found force");
    rejects("assert gap >= 1m", "assert gap >= 1", "expected length, found ratio");
    rejects("assert gap >= 1m", "assert gpa >= 1m", "did you mean `gap`");
    rejects("assert gap >= 1m", "assert gap * gap >= 1m", "multiply two changing values");
    rejects("1.3m", "1.3mm2", "unknown unit");
    rejects("gently.near()", "softly.near()", "unknown manner");
    rejects("gently.near()", "near(0.3m)", "must be in 0m..0.2m");
    rejects("gently.near()", "naer()", "did you mean `near`");
    rejects("gap -= step", "gap = step", "cannot be set directly");
    rejects("fallback back", "", "has no `fallback`");
    rejects("sense gap", "sense push", "defined twice");
    rejects("0m..5m", "5m..0m", "range is empty");
    // Different units of one dimension are the same number.
    assert!(check(&BASE.replace("1.3m", "130cm")).is_proved());
}

#[test]
fn an_action_that_can_never_run_is_a_warning() {
    let r = check(&BASE.replace("requires gap >= 1.3m", "requires gap >= 6m"));
    assert!(r.is_proved());
    assert!(r.diagnostics.iter().any(|d| d.severity == Severity::Warning && d.message.contains("never run")));
}

#[test]
fn conditional_invariants_are_used_and_proved() {
    let src = GRIPPER.replace("requires object.wear <= 40%", "requires object.wear <= 49%");
    assert!(check(&src).is_proved(), "{}", messages(&src));
    let src = GRIPPER.replace("requires object.wear <= 40%", "requires object.wear <= 49.1%");
    assert!(!check(&src).is_proved());
}

#[test]
fn damaged_input_never_panics() {
    let mut seed = 7u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n as u64) as usize
    };
    let extra: Vec<char> = "{}()\"..+-*/=<>é무0m9%\n ".chars().collect();
    for src in [OBSERVER, GRIPPER, COMPANION, PARTS, REJECTED] {
        for _ in 0..400 {
            let mut chars: Vec<char> = src.chars().collect();
            for _ in 0..=next(4) {
                let i = next(chars.len());
                match next(3) {
                    0 => { chars.remove(i); }
                    1 => chars.insert(i, extra[next(extra.len())]),
                    _ => { let end = (i + next(80)).min(chars.len()); chars.drain(i..end); }
                }
            }
            let s: String = chars.into_iter().collect();
            messages(&s);
        }
    }
    for s in ["(".repeat(100_000), "-".repeat(100_000), format!("1{}", "+1".repeat(100_000)), "9".repeat(80)] {
        assert!(!check(&format!("const X = {s}")).is_proved());
    }
}

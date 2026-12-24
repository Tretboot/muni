//! Misbehaving engine processes must never stop or hang an agent.
#![cfg(unix)]

use muni_compiler::IntentState;
use muni_interfaces::protocol::serve;
use muni_interfaces::{CueQuery, IntuitionLayer};
use muni_runtime::{ExternalEngine, ReferenceLayer};
use std::time::{Duration, Instant};

const HELLO: &str = r#"read l; echo '{"type":"hello","protocol":1,"name":"test"}';"#;

fn query() -> CueQuery {
    CueQuery {
        tick: 0,
        signal: "human.stress".into(),
        level: 0.3,
        cue: "subtle \"hesitation\"\n망설임".into(),
        state: IntentState::parse("observed.seeing").unwrap(),
        intent: IntentState::parse("aligned.careful").unwrap(),
    }
}

fn start(script: &str) -> std::io::Result<ExternalEngine> {
    ExternalEngine::start("sh", &["-c".into(), script.into()], Duration::from_millis(300))
}

#[test]
fn a_working_engine_is_used() {
    let script = format!(
        r#"{HELLO} n=1; while read l; do echo "{{\"type\":\"reading\",\"id\":$n,\"degree\":0.5,\"intensity\":0.25,\"state\":\"aligned.gentle\"}}"; n=$((n+1)); done"#
    );
    let mut e = start(&script).unwrap();
    assert_eq!(e.name(), "test");
    for _ in 0..3 {
        let r = e.read(&query()).unwrap();
        assert_eq!((r.degree, r.intensity, r.state.to_string().as_str()), (0.5, 0.25, "aligned.gentle"));
    }
    assert_eq!(e.failure(), None);
}

#[test]
fn a_failing_engine_has_no_opinion() {
    for (after, reason) in [
        ("sleep 30", "took longer"),
        ("exit 1", "the engine"),
        ("read l; echo nonsense; sleep 1", "bad answer"),
        (r#"read l; echo '{"type":"reading","id":1,"degree":1,"intensity":1,"state":"x.y"}'; sleep 1"#, "unknown state"),
    ] {
        let mut e = start(&format!("{HELLO} {after}")).unwrap();
        let t = Instant::now();
        assert_eq!(e.read(&query()), None);
        assert_eq!(e.read(&query()), None);
        assert!(t.elapsed() < Duration::from_secs(2));
        assert!(e.failure().unwrap().contains(reason), "{:?}", e.failure());
    }
}

#[test]
fn an_engine_with_another_protocol_version_is_refused() {
    assert!(start(r#"read l; echo '{"type":"hello","protocol":2,"name":"new"}'"#).is_err());
    assert!(start("exit 0").is_err());
    assert!(ExternalEngine::start("/no/such/program", &[], Duration::from_secs(1)).is_err());
}

/// Version 1 can get new optional fields, so both sides ignore unknown ones.
#[test]
fn unknown_fields_are_ignored() {
    let mut e = start(
        r#"read l; echo '{"type":"hello","protocol":1,"name":"new","colour":"red"}'; read l; echo '{"type":"reading","id":1,"degree":0.5,"intensity":0.5,"state":"aligned.gentle","why":["x"]}'; sleep 1"#,
    )
    .unwrap();
    assert!(e.read(&query()).is_some(), "{:?}", e.failure());

    let input = r#"{"type":"read","id":7,"tick":0,"signal":"s","level":0.25,"cue":"subtle","state":"observed.seeing","intent":"aligned.careful","mood":1}"#;
    let mut out = vec![];
    serve(&mut ReferenceLayer, input.as_bytes(), &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().contains("\"reading\""));
}

#[test]
fn serve_answers_every_line() {
    let input = concat!(
        r#"{"type":"hello","protocol":1}"#, "\n\n",
        r#"{"type":"read","id":7,"tick":0,"signal":"s","level":0.25,"cue":"subtle","state":"observed.seeing","intent":"aligned.careful"}"#, "\n",
        r#"{"type":"read","id":8,"tick":0,"signal":"s","level":0.25,"cue":"subtle","state":"nope","intent":"aligned.careful"}"#, "\n",
        "garbage\n",
    );
    let mut out = vec![];
    serve(&mut ReferenceLayer, input.as_bytes(), &mut out).unwrap();
    let out = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 4, "{out}");
    assert!(lines[0].contains("\"hello\""));
    assert!(lines[1].contains("\"id\":7") && lines[1].contains("\"degree\":1.0"), "{}", lines[1]);
    assert!(lines[2].contains("\"error\"") && lines[3].contains("\"error\""));
}

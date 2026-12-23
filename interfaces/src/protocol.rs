//! The engine protocol, version 1: one JSON object per line over stdin/stdout.
//!
//! ```text
//! runtime: {"type":"hello","protocol":1}
//! engine:  {"type":"hello","protocol":1,"name":"my-engine 0.1"}
//! runtime: {"type":"read","id":1,"tick":0,"signal":"human.stress","level":0.3,
//!           "cue":"subtle hesitation","state":"observed.seeing","intent":"aligned.careful"}
//! engine:  {"type":"reading","id":1,"degree":0.9,"intensity":0.3,"state":"aligned.gentle"}
//! ```
//!
//! An engine without an opinion answers `{"type":"none","id":1}`.

use crate::{CueQuery, IntuitionLayer};
use muni_compiler::IntentState;
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead, Write};

pub const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    Hello { protocol: u32 },
    Read { id: u64, tick: u64, signal: String, level: f64, cue: String, state: String, intent: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    Hello { protocol: u32, name: String },
    Reading { id: u64, degree: f64, intensity: f64, state: String },
    None { id: u64 },
    Error { message: String },
}

impl Request {
    pub fn read(id: u64, q: &CueQuery) -> Request {
        Request::Read {
            id,
            tick: q.tick,
            signal: q.signal.clone(),
            level: q.level,
            cue: q.cue.clone(),
            state: q.state.to_string(),
            intent: q.intent.to_string(),
        }
    }
}

/// Runs an intuition layer as an engine until its input ends.
pub fn serve(engine: &mut dyn IntuitionLayer, input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str(&line) {
            Ok(request) => answer(engine, request),
            Err(e) => Response::Error { message: format!("not a valid request: {e}") },
        };
        serde_json::to_writer(&mut output, &response)?;
        output.write_all(b"\n")?;
        output.flush()?;
    }
    Ok(())
}

fn answer(engine: &mut dyn IntuitionLayer, request: Request) -> Response {
    match request {
        Request::Hello { protocol: VERSION } => Response::Hello { protocol: VERSION, name: engine.name() },
        Request::Hello { protocol } => {
            Response::Error { message: format!("protocol {protocol} is not supported, only {VERSION}") }
        }
        Request::Read { id, tick, signal, level, cue, state, intent } => {
            let (Some(state), Some(intent)) = (IntentState::parse(&state), IntentState::parse(&intent)) else {
                return Response::Error { message: format!("unknown intent state in request {id}") };
            };
            match engine.read(&CueQuery { tick, signal, level, cue, state, intent }) {
                // JSON has no NaN, so leave those answers out.
                Some(r) if r.degree.is_finite() && r.intensity.is_finite() => {
                    Response::Reading { id, degree: r.degree, intensity: r.intensity, state: r.state.to_string() }
                }
                _ => Response::None { id },
            }
        }
    }
}

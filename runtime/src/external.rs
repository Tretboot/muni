use muni_compiler::model::{Agent, Kind};
use muni_compiler::{IntentState, Rat};
use muni_interfaces::protocol::{Request, Response, VERSION};
use muni_interfaces::world::{self, WorldRequest, WorldResponse};
use muni_interfaces::{Command, CueQuery, IntuitionLayer, Reading, World};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// Starting a program can take longer than answering one question.
const START_TIMEOUT: Duration = Duration::from_secs(10);

/// A program that answers one JSON object per line.
struct Process {
    /// What to call it in messages.
    what: &'static str,
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl Process {
    fn start(what: &'static str, program: &str, args: &[String]) -> io::Result<Process> {
        let mut child =
            std::process::Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().ok_or_else(|| io::Error::other(format!("the {what} has no output")))?;
        // Reading on another thread is what makes timeouts possible.
        let (send, lines) = sync_channel(64);
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Process { what, child, stdin, lines })
    }

    /// Sends a request and waits for the first answer that is `wanted`.
    fn ask<A: DeserializeOwned>(
        &mut self,
        request: &impl Serialize,
        timeout: Duration,
        wanted: impl Fn(&A) -> bool,
    ) -> Result<A, String> {
        let what = self.what;
        let line = serde_json::to_string(request).map_err(|e| e.to_string())?;
        let stdin = self.stdin.as_mut().ok_or("it has no input")?;
        writeln!(stdin, "{line}").and_then(|_| stdin.flush()).map_err(|e| format!("the {what} is gone: {e}"))?;
        let deadline = Instant::now() + timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let line = self.lines.recv_timeout(left).map_err(|e| match e {
                RecvTimeoutError::Timeout => format!("the {what} took longer than {timeout:?}"),
                RecvTimeoutError::Disconnected => format!("the {what} exited"),
            })?;
            let answer = serde_json::from_str(&line).map_err(|e| format!("the {what} sent a bad answer: {e}"))?;
            if wanted(&answer) {
                return Ok(answer);
            }
        }
    }

    fn stop(&mut self) {
        let _ = self.child.kill();
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // Closing the input asks the engine to finish. Do not wait on one that hangs.
        self.stdin = None;
        let deadline = Instant::now() + Duration::from_millis(500);
        while Instant::now() < deadline {
            if !matches!(self.child.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// An intuition layer in a separate process, reached over the engine protocol.
///
/// If the engine crashes, answers nonsense or takes too long, it is stopped and
/// treated as having no opinion from then on. The agent keeps running safely.
pub struct ExternalEngine {
    name: String,
    process: Process,
    timeout: Duration,
    next_id: u64,
    failure: Option<String>,
}

impl ExternalEngine {
    /// Starts `program` and checks that it speaks this protocol version.
    pub fn start(program: &str, args: &[String], timeout: Duration) -> io::Result<ExternalEngine> {
        let mut process = Process::start("engine", program, args)?;
        let hello = process.ask(&Request::Hello { protocol: VERSION }, START_TIMEOUT, |r| {
            matches!(r, Response::Hello { .. } | Response::Error { .. })
        });
        match hello {
            Ok(Response::Hello { protocol: VERSION, name }) => {
                Ok(ExternalEngine { name, process, timeout, next_id: 1, failure: None })
            }
            Ok(other) => Err(io::Error::other(format!("the engine refused to start: {other:?}"))),
            Err(e) => Err(io::Error::other(e)),
        }
    }

    /// Why the engine was stopped, if it was.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
}

impl IntuitionLayer for ExternalEngine {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn read(&mut self, query: &CueQuery) -> Option<Reading> {
        if self.failure.is_some() {
            return None;
        }
        let id = self.next_id;
        self.next_id += 1;
        let answer = self.process.ask(&Request::read(id, query), self.timeout, |r| match r {
            Response::Reading { id: i, .. } | Response::None { id: i } => *i == id,
            Response::Error { .. } => true,
            Response::Hello { .. } => false,
        });
        let result = match answer {
            Ok(Response::Reading { degree, intensity, state, .. }) => match IntentState::parse(&state) {
                Some(state) => Ok(Some(Reading { degree, intensity, state })),
                None => Err(format!("the engine answered with an unknown state `{state}`")),
            },
            Ok(Response::Error { message }) => Err(message),
            Ok(_) => Ok(None),
            Err(e) => Err(e),
        };
        result.unwrap_or_else(|e| {
            self.failure = Some(e);
            self.process.stop();
            None
        })
    }
}

/// A world in a separate process, such as a physics simulator or a building,
/// reached over the world protocol.
///
/// If it crashes, answers nonsense or takes too long, it is stopped, and every
/// sensor counts as failed from then on. The runtime then runs the fallback and
/// says that the proof no longer covers what happens.
pub struct ExternalWorld {
    name: String,
    process: Process,
    timeout: Duration,
    next_id: u64,
    failure: Option<String>,
    values: BTreeMap<String, Rat>,
    /// Base units per shown unit, for each sensed quantity.
    scales: BTreeMap<String, Rat>,
    /// The same for each parameter of each action.
    args: BTreeMap<(String, String), Rat>,
}

impl ExternalWorld {
    /// Starts `program` and tells it what `agent` senses and does.
    pub fn start(program: &str, args: &[String], agent: &Agent, timeout: Duration) -> io::Result<ExternalWorld> {
        let mut process = Process::start("simulator", program, args)?;
        let hello: Result<WorldResponse, _> = process.ask(&hello(agent), START_TIMEOUT.max(timeout), |r| {
            matches!(r, WorldResponse::Hello { .. } | WorldResponse::Error { .. })
        });
        let (name, first) = match hello {
            Ok(WorldResponse::Hello { protocol: world::VERSION, name, values }) => (name, values),
            Ok(other) => return Err(io::Error::other(format!("the simulator refused to start: {other:?}"))),
            Err(e) => return Err(io::Error::other(e)),
        };
        let scales = agent.quantities.iter().map(|q| (q.name.clone(), q.dim.scale())).collect();
        let args = (agent.actions.iter())
            .flat_map(|a| a.params.iter().map(|p| ((a.name.clone(), p.name.clone()), p.dim.scale())))
            .collect();
        let mut w = ExternalWorld {
            name,
            process,
            timeout,
            next_id: 1,
            failure: None,
            values: BTreeMap::new(),
            scales,
            args,
        };
        w.receive(first);
        Ok(w)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Why the simulator was stopped, if it was.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    /// A value that is missing or not a number is a sensor that failed.
    fn receive(&mut self, shown: BTreeMap<String, f64>) {
        self.values.clear();
        for (name, v) in shown {
            let exact = self.scales.get(&name).and_then(|scale| Rat::from_f64(v)?.mul(*scale));
            if let Some(v) = exact {
                self.values.insert(name, v);
            }
        }
    }
}

fn hello(agent: &Agent) -> WorldRequest {
    let shown = |v: Rat, scale: Rat| v.div(scale).unwrap_or(v).to_f64();
    let senses = agent.quantities.iter().filter(|q| matches!(q.kind, Kind::Sense { .. }));
    WorldRequest::Hello {
        protocol: world::VERSION,
        agent: agent.name.clone(),
        tick: agent.tick.map(Rat::to_f64),
        senses: senses
            .map(|q| {
                let (low, high) = q.range.unwrap_or((Rat::ZERO, Rat::ZERO));
                let scale = q.dim.scale();
                let unit = q.dim.suffix().to_string();
                world::Sensor { name: q.name.clone(), unit, low: shown(low, scale), high: shown(high, scale) }
            })
            .collect(),
    }
}

impl World for ExternalWorld {
    fn sense(&mut self, quantity: &str) -> Option<Rat> {
        self.values.get(quantity).copied()
    }

    fn act(&mut self, command: &Command) {
        if self.failure.is_some() {
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        let shown = |v: &Rat, scale: Option<&Rat>| scale.and_then(|s| v.div(*s)).unwrap_or(*v).to_f64();
        let action = &command.action;
        let request = WorldRequest::Act {
            id,
            action: action.clone(),
            args: (command.args.iter())
                .map(|(n, v)| {
                    // Members of a team act together, as in `left.warm + right.wait`.
                    let scale = action.split(" + ").find_map(|a| self.args.get(&(a.to_string(), n.clone())));
                    (n.clone(), shown(v, scale))
                })
                .collect(),
            expected: command.expected.iter().map(|(n, v)| (n.clone(), shown(v, self.scales.get(n)))).collect(),
        };
        let answer = self.process.ask(&request, self.timeout, |r| match r {
            WorldResponse::Values { id: i, .. } => *i == id,
            WorldResponse::Error { .. } => true,
            WorldResponse::Hello { .. } => false,
        });
        let why = match answer {
            Ok(WorldResponse::Values { values, .. }) => return self.receive(values),
            Ok(WorldResponse::Error { message }) => message,
            Ok(_) => "the simulator sent a bad answer".into(),
            Err(e) => e,
        };
        self.failure = Some(why);
        self.values.clear();
        self.process.stop();
    }
}

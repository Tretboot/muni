use muni_compiler::IntentState;
use muni_interfaces::protocol::{Request, Response, VERSION};
use muni_interfaces::{CueQuery, IntuitionLayer, Reading};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// An intuition layer in a separate process, reached over the engine protocol.
///
/// If the engine crashes, answers nonsense or takes too long, it is stopped and
/// treated as having no opinion from then on. The agent keeps running safely.
pub struct ExternalEngine {
    name: String,
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    timeout: Duration,
    next_id: u64,
    failure: Option<String>,
}

/// Starting a program can take longer than answering one question.
const START_TIMEOUT: Duration = Duration::from_secs(10);

impl ExternalEngine {
    /// Starts `program` and checks that it speaks this protocol version.
    pub fn start(program: &str, args: &[String], timeout: Duration) -> io::Result<ExternalEngine> {
        let mut child =
            Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take().ok_or_else(|| io::Error::other("the engine has no output"))?;
        // Reading on another thread is what makes timeouts possible.
        let (send, lines) = sync_channel(64);
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        let mut engine = ExternalEngine {
            name: program.into(),
            child,
            stdin,
            lines,
            timeout,
            next_id: 1,
            failure: None,
        };
        let hello = engine.ask(&Request::Hello { protocol: VERSION }, START_TIMEOUT, |r| {
            matches!(r, Response::Hello { .. } | Response::Error { .. })
        });
        match hello {
            Ok(Response::Hello { protocol: VERSION, name }) => {
                engine.name = name;
                Ok(engine)
            }
            Ok(other) => Err(io::Error::other(format!("the engine refused to start: {other:?}"))),
            Err(e) => Err(io::Error::other(e)),
        }
    }

    /// Why the engine was stopped, if it was.
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    fn ask(&mut self, request: &Request, timeout: Duration, wanted: impl Fn(&Response) -> bool) -> Result<Response, String> {
        let line = serde_json::to_string(request).map_err(|e| e.to_string())?;
        let stdin = self.stdin.as_mut().ok_or("the engine has no input")?;
        writeln!(stdin, "{line}").and_then(|_| stdin.flush()).map_err(|e| format!("the engine is gone: {e}"))?;
        let deadline = Instant::now() + timeout;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let line = self.lines.recv_timeout(left).map_err(|e| match e {
                RecvTimeoutError::Timeout => format!("the engine took longer than {timeout:?}"),
                RecvTimeoutError::Disconnected => "the engine exited".to_string(),
            })?;
            let response: Response =
                serde_json::from_str(&line).map_err(|e| format!("the engine sent a bad answer: {e}"))?;
            if wanted(&response) {
                return Ok(response);
            }
        }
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
        let answer = self.ask(&Request::read(id, query), self.timeout, |r| match r {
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
            let _ = self.child.kill();
            None
        })
    }
}

impl Drop for ExternalEngine {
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

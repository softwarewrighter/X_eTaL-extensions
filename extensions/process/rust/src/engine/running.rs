//! A started program.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Instant;

use super::drain::{drain, feed};
use super::groups;
use super::outcome::Outcome;
use super::spec::Spec;
use super::watch::{Watched, watch};

/// Why a program could not be started.
#[derive(Debug, PartialEq, Eq)]
pub enum StartError {
    /// No such program: the name is not on `PATH`, or the path is not
    /// a file that can be run.
    NoProgram(String),
    /// The working directory is not a directory.
    NoDirectory(String),
    /// Anything else the system said.
    Other(String),
}

impl StartError {
    /// The error code a program traps it by.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            StartError::NoProgram(_) => "no-program",
            StartError::NoDirectory(_) => "no-directory",
            StartError::Other(_) => "start",
        }
    }
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartError::NoProgram(p) => write!(f, "cannot run `{p}`: no such program"),
            StartError::NoDirectory(d) => write!(f, "`{d}` is not a directory"),
            StartError::Other(m) => write!(f, "{m}"),
        }
    }
}

/// A program that was started: running, or finished and not yet asked
/// about.
pub struct Running {
    result: Receiver<Outcome>,
    stop: Arc<AtomicBool>,
    done: Option<Outcome>,
}

/// Starts a program. It runs whether or not it is waited for, and its
/// timeout holds either way.
pub fn start(spec: &Spec) -> Result<Running, StartError> {
    if let Some(dir) = spec.dir.as_ref().filter(|d| !d.is_dir()) {
        return Err(StartError::NoDirectory(dir.display().to_string()));
    }
    let started = Instant::now();
    let mut child = spec.command().spawn().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => {
            StartError::NoProgram(spec.program.clone())
        }
        _ => StartError::Other(format!("cannot run `{}`: {e}", spec.program)),
    })?;
    groups::enter(i32::try_from(child.id()).unwrap_or(i32::MAX));
    if let (Some(stdin), Some(input)) = (child.stdin.take(), spec.input.clone()) {
        feed(stdin, input);
    }
    let pipes = (child.stdout.take(), child.stderr.take());
    let (Some(out), Some(err)) = pipes else {
        return Err(StartError::Other(
            "the program's output is not piped".into(),
        ));
    };
    let stop = Arc::new(AtomicBool::new(false));
    let watched = Watched {
        child,
        started,
        timeout: spec.timeout,
        stop: stop.clone(),
        out: drain(out, spec.bound),
        err: drain(err, spec.bound),
    };
    let (send, result) = channel();
    std::thread::spawn(move || {
        let _ = send.send(watch(watched));
    });
    Ok(Running {
        result,
        stop,
        done: None,
    })
}

impl Running {
    /// Whether it has finished. Never waits.
    pub fn done(&mut self) -> bool {
        if self.done.is_none() {
            match self.result.try_recv() {
                Ok(outcome) => self.done = Some(outcome),
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => {}
            }
        }
        self.done.is_some()
    }

    /// Asks it to end: SIGTERM, then SIGKILL if it has not gone.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// Waits until it has finished and gives how it ended.
    pub fn wait(mut self) -> Result<Outcome, StartError> {
        if let Some(outcome) = self.done.take() {
            return Ok(outcome);
        }
        self.result
            .recv()
            .map_err(|_| StartError::Other("the program's watcher failed".into()))
    }
}

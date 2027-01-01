//! The watcher: one thread a program, which waits for it, enforces its
//! timeout and a stop, reaps it and gathers its output.

use std::process::{Child, ExitStatus};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;

use super::drain::{Shared, snapshot};
use super::groups;
use super::outcome::{Outcome, Why};

/// How long a program has to end after SIGTERM before SIGKILL.
const GRACE: Duration = Duration::from_millis(500);
/// How long the output of an ended program is waited for (something it
/// started may still hold the stream open).
const LINGER: Duration = Duration::from_secs(2);

/// What the watcher holds.
pub struct Watched {
    pub child: Child,
    pub started: Instant,
    pub timeout: Option<Duration>,
    pub stop: Arc<AtomicBool>,
    pub out: (Shared, JoinHandle<()>),
    pub err: (Shared, JoinHandle<()>),
}

/// Waits for the program to end, ending it at its timeout or on a
/// stop; then reaps it, ends what is left of its group, and gathers
/// its output.
pub fn watch(mut w: Watched) -> Outcome {
    let group = i32::try_from(w.child.id()).unwrap_or(i32::MAX);
    let mut ended: Option<(Why, Instant)> = None;
    let mut nap = Duration::from_micros(200);
    let status = loop {
        match w.child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {}
            Err(_) => break None,
        }
        ended = press(group, ended, &w);
        std::thread::sleep(nap);
        nap = (nap * 2).min(Duration::from_millis(5));
    };
    let elapsed = w.started.elapsed();
    groups::signal(group, Signal::SIGKILL);
    groups::leave(group);
    let (why, status) = verdict(status, ended.map(|(why, _)| why));
    Outcome {
        why,
        status,
        out: gather(w.out),
        err: gather(w.err),
        elapsed,
    }
}

/// Ends a program that is past its timeout or was asked to stop:
/// SIGTERM first, SIGKILL after the grace. Gives why and since when.
fn press(group: i32, ended: Option<(Why, Instant)>, w: &Watched) -> Option<(Why, Instant)> {
    match ended {
        Some((why, since)) => {
            if since.elapsed() >= GRACE {
                groups::signal(group, Signal::SIGKILL);
            }
            Some((why, since))
        }
        None => {
            let why = if w.stop.load(Ordering::SeqCst) {
                Why::Stopped
            } else if w.timeout.is_some_and(|t| w.started.elapsed() >= t) {
                Why::Timeout
            } else {
                return None;
            };
            groups::signal(group, Signal::SIGTERM);
            Some((why, Instant::now()))
        }
    }
}

/// Why it stopped and its status: the exit status, or the signal's
/// number negated.
fn verdict(status: Option<ExitStatus>, ended: Option<Why>) -> (Why, i32) {
    use std::os::unix::process::ExitStatusExt;
    let Some(status) = status else {
        return (ended.unwrap_or(Why::Signal), -1);
    };
    match (ended, status.code(), status.signal()) {
        (Some(why), code, signal) => (why, signal.map_or(code.unwrap_or(-1), |s| -s)),
        (None, Some(code), _) => (Why::Exit, code),
        (None, None, signal) => (Why::Signal, -signal.unwrap_or(1)),
    }
}

/// A stream's capture once its reader is done, or what it holds after
/// the linger when something still holds the stream open.
fn gather((shared, reader): (Shared, JoinHandle<()>)) -> super::outcome::Capture {
    let until = Instant::now() + LINGER;
    while !reader.is_finished() && Instant::now() < until {
        std::thread::sleep(Duration::from_micros(200));
    }
    if reader.is_finished() {
        let _ = reader.join();
    }
    snapshot(&shared)
}

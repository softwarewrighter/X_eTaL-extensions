//! The process groups of the programs now running, so that each can be
//! ended with everything it started, and all of them when this process
//! is interrupted.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;

static LIVE: Mutex<BTreeSet<i32>> = Mutex::new(BTreeSet::new());

fn groups() -> std::sync::MutexGuard<'static, BTreeSet<i32>> {
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Records a started program's group.
pub(super) fn enter(group: i32) {
    groups().insert(group);
}

/// Forgets a group whose program has been reaped.
pub(super) fn leave(group: i32) {
    groups().remove(&group);
}

/// Sends a signal to a group; one that is already gone is not an error.
pub(super) fn signal(group: i32, signal: Signal) {
    let _ = killpg(Pid::from_raw(group), signal);
}

/// How many started programs have not been reaped yet.
#[must_use]
pub fn live() -> usize {
    groups().len()
}

/// Ends every running program at once (for an interrupt of this
/// process). Their watchers reap them.
pub fn stop_all() {
    for group in groups().iter() {
        signal(*group, Signal::SIGKILL);
    }
}

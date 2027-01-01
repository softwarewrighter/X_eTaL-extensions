//! Starting programs and waiting for them.

use std::time::Duration;

use xetal_ext_sdk::{OwnedError, Value, float_vector};

use crate::args::{bad, failure, handle};
use crate::engine::{self, StartError};
use crate::state::{ENDED, RUNS, SPECS, lock};

fn start_error(e: &StartError) -> OwnedError {
    failure(e.code(), e.to_string())
}

/// Starts a spec's program; the spec is used up. Gives the run.
pub fn start(a: &[Value]) -> Result<Value, OwnedError> {
    let spec = lock(&SPECS).take(handle(&a[0])?, "a spec")?;
    let running = engine::start(&spec).map_err(|e| start_error(&e))?;
    Ok(Value::Int(lock(&RUNS).keep(running)))
}

/// Whether a run has finished: a finished one moves to the ended
/// table under the same handle.
fn finished(h: i64) -> Result<bool, OwnedError> {
    if lock(&ENDED).at(h, "a run").is_ok() {
        return Ok(true);
    }
    let mut runs = lock(&RUNS);
    if !runs.at(h, "a run")?.done() {
        return Ok(false);
    }
    let outcome = runs.take(h, "a run")?.wait().map_err(|e| start_error(&e))?;
    lock(&ENDED).put(h, outcome);
    Ok(true)
}

/// 1 when the run has finished, else 0; never waits.
pub fn done(a: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Int(i64::from(finished(handle(&a[0])?)?)))
}

/// Waits until one of the runs has finished and gives it.
pub fn any(a: &[Value]) -> Result<Value, OwnedError> {
    let (_, handles) = float_vector(&a[0])?;
    let handles: Vec<i64> = handles
        .iter()
        .map(|h| handle(&Value::Float(*h)))
        .collect::<Result<_, _>>()?;
    if handles.is_empty() {
        return Err(bad("no-runs", "waiting for one of no runs would never end"));
    }
    let mut nap = Duration::from_micros(200);
    loop {
        for h in &handles {
            if finished(*h)? {
                return Ok(Value::Int(*h));
            }
        }
        std::thread::sleep(nap);
        nap = (nap * 2).min(Duration::from_millis(5));
    }
}

/// Waits until the run has finished; gives its status.
pub fn wait(a: &[Value]) -> Result<Value, OwnedError> {
    let h = handle(&a[0])?;
    if lock(&ENDED).at(h, "a run").is_err() {
        let running = lock(&RUNS).take(h, "a run")?;
        let outcome = running.wait().map_err(|e| start_error(&e))?;
        lock(&ENDED).put(h, outcome);
    }
    Ok(Value::Int(i64::from(lock(&ENDED).at(h, "a run")?.status)))
}

/// Asks a run to end (SIGTERM, then SIGKILL); gives the run.
pub fn stop(a: &[Value]) -> Result<Value, OwnedError> {
    let h = handle(&a[0])?;
    if lock(&ENDED).at(h, "a run").is_err() {
        lock(&RUNS).at(h, "a run")?.stop();
    }
    Ok(Value::Int(h))
}

/// Frees a finished run.
pub fn free(a: &[Value]) -> Result<Value, OwnedError> {
    let h = handle(&a[0])?;
    lock(&ENDED).take(h, "a finished run")?;
    Ok(Value::Int(h))
}

/// How many specs, running programs and finished runs are kept.
pub fn kept(_: &[Value]) -> Result<Value, OwnedError> {
    let counts = [
        lock(&SPECS).len(),
        lock(&RUNS).len(),
        lock(&ENDED).len(),
        engine::live(),
    ];
    let ints = counts
        .iter()
        .map(|n| i64::try_from(*n).unwrap_or(i64::MAX))
        .collect();
    xetal_ext_sdk::Array::vector(xetal_ext_sdk::ArrayData::Int(ints))
        .map(Value::Array)
        .map_err(|e| OwnedError::failure(e.to_string()))
}

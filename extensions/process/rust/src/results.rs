//! Reading a finished run.

use xetal_ext_sdk::{OwnedError, Value, byte_vector};

use crate::args::handle;
use crate::engine::Outcome;
use crate::state::{ENDED, lock};

/// Something read from a finished run.
fn read<T>(a: &[Value], f: impl FnOnce(&Outcome) -> T) -> Result<T, OwnedError> {
    let h = handle(&a[0])?;
    let mut ended = lock(&ENDED);
    let outcome = ended.at(h, "a finished run (wait for it first)")?;
    Ok(f(outcome))
}

/// `exit`, `signal`, `timeout` or `stopped`.
pub fn why(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Text(o.why.word().to_owned()))
}

/// The exit status, or the signal's number negated.
pub fn status(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Int(i64::from(o.status)))
}

/// Standard output as text (bytes that are not UTF-8 replaced).
pub fn out(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Text(o.out.text()))
}

/// Standard error as text.
pub fn err(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Text(o.err.text()))
}

/// Standard output as the bytes it was.
pub fn out_bytes(a: &[Value]) -> Result<Value, OwnedError> {
    byte_vector(read(a, |o| o.out.bytes.clone())?)
}

/// Standard error as the bytes it was.
pub fn err_bytes(a: &[Value]) -> Result<Value, OwnedError> {
    byte_vector(read(a, |o| o.err.bytes.clone())?)
}

/// How many bytes of output were written beyond the bound and dropped.
pub fn cut(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| {
        Value::Int(i64::try_from(o.out.lost() + o.err.lost()).unwrap_or(i64::MAX))
    })
}

/// How long it ran, in seconds.
pub fn seconds(a: &[Value]) -> Result<Value, OwnedError> {
    read(a, |o| Value::Float(o.elapsed.as_secs_f64()))
}

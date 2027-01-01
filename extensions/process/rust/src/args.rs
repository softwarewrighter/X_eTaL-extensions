//! Arguments and errors shared by the handlers. Every error has a code
//! of its own, which a program traps it by.

use xetal_ext_sdk::{OwnedError, Value, number};

/// An argument that cannot be used, under `code`.
pub fn bad(code: &str, m: impl Into<String>) -> OwnedError {
    OwnedError::invalid_argument(m).coded(code)
}

/// Something that went wrong while doing what was asked, under `code`.
pub fn failure(code: &str, m: impl Into<String>) -> OwnedError {
    OwnedError::failure(m).coded(code)
}

/// A handle from an argument: a whole number from 1.
pub fn handle(v: &Value) -> Result<i64, OwnedError> {
    let n = number(v).map_err(|e| e.coded("no-handle"))?;
    if n.fract() != 0.0 || !(1.0..9.0e15).contains(&n) {
        return Err(bad("no-handle", format!("{n} is not a handle")));
    }
    Ok(n as i64)
}

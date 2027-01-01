//! Filling a spec: each setter takes the spec's handle on the left and
//! gives it back.

use std::time::Duration;

use xetal_ext_sdk::{OwnedError, Value, bytes, float_vector, number, text};

use crate::args::{bad, handle};
use crate::engine::Spec;
use crate::state::{SPECS, lock};

/// A spec for a program: a path, or a name looked up on PATH.
pub fn spec(a: &[Value]) -> Result<Value, OwnedError> {
    let program = text(&a[0])?;
    if program.is_empty() || program.contains('\0') {
        return Err(bad(
            "bad-program",
            "a program's name is not empty and holds no NUL",
        ));
    }
    Ok(Value::Int(lock(&SPECS).keep(Spec::new(program))))
}

/// The arguments joined into one text; `lengths` then cuts it.
pub fn args(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, joined) = (handle(&a[0])?, text(&a[1])?);
    if joined.contains('\0') {
        return Err(bad("bad-arguments", "an argument holds no NUL"));
    }
    lock(&SPECS).at(h, "a spec")?.args = vec![joined];
    Ok(Value::Int(h))
}

/// The length of each argument, in characters: cuts the joined text
/// into the arguments, some of them empty.
pub fn lengths(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, (_, lengths)) = (handle(&a[0])?, float_vector(&a[1])?);
    let wrong = || {
        bad(
            "bad-lengths",
            "the lengths are not whole numbers that add up to the arguments' text",
        )
    };
    let mut specs = lock(&SPECS);
    let spec = specs.at(h, "a spec")?;
    let joined: Vec<char> = spec.args.concat().chars().collect();
    let mut cut = Vec::with_capacity(lengths.len());
    let mut at = 0_usize;
    for length in lengths {
        if !(length >= 0.0 && length.fract() == 0.0 && length <= joined.len() as f64) {
            return Err(wrong());
        }
        let end = at + length as usize;
        if end > joined.len() {
            return Err(wrong());
        }
        cut.push(joined[at..end].iter().collect::<String>());
        at = end;
    }
    if at != joined.len() {
        return Err(wrong());
    }
    spec.args = cut;
    Ok(Value::Int(h))
}

/// The directory the program runs in.
pub fn dir(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, dir) = (handle(&a[0])?, text(&a[1])?);
    lock(&SPECS).at(h, "a spec")?.dir = Some(dir.into());
    Ok(Value::Int(h))
}

/// A variable's name: not empty, no `=`, no NUL.
pub fn variable(name: &str) -> Result<(), OwnedError> {
    if name.is_empty() || name.contains(['=', '\0']) {
        return Err(bad(
            "bad-name",
            format!("{name:?} is not the name of an environment variable"),
        ));
    }
    Ok(())
}

/// `NAME=value`: the program sees this variable with this value.
pub fn set(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, pair) = (handle(&a[0])?, text(&a[1])?);
    let (name, value) = pair.split_once('=').unwrap_or((&pair, ""));
    variable(name)?;
    if !pair.contains('=') || value.contains('\0') {
        return Err(bad(
            "bad-name",
            format!("{pair:?} is not NAME=value with no NUL"),
        ));
    }
    let change = (name.to_owned(), Some(value.to_owned()));
    lock(&SPECS).at(h, "a spec")?.env.push(change);
    Ok(Value::Int(h))
}

/// The program does not see this variable.
pub fn unset(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, name) = (handle(&a[0])?, text(&a[1])?);
    variable(&name)?;
    lock(&SPECS).at(h, "a spec")?.env.push((name, None));
    Ok(Value::Int(h))
}

/// Text for the program's standard input.
pub fn input(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, input) = (handle(&a[0])?, text(&a[1])?);
    lock(&SPECS).at(h, "a spec")?.input = Some(input.into_bytes());
    Ok(Value::Int(h))
}

/// Bytes for the program's standard input, as they are.
pub fn input_bytes(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, (_, input)) = (handle(&a[0])?, bytes(&a[1])?);
    lock(&SPECS).at(h, "a spec")?.input = Some(input);
    Ok(Value::Int(h))
}

/// How long the program may run, in seconds.
pub fn timeout(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, seconds) = (handle(&a[0])?, number(&a[1])?);
    if !(seconds > 0.0 && seconds <= 1.0e9) {
        return Err(bad(
            "bad-timeout",
            format!("a timeout is seconds above 0, got {seconds}"),
        ));
    }
    lock(&SPECS).at(h, "a spec")?.timeout = Some(Duration::from_secs_f64(seconds));
    Ok(Value::Int(h))
}

/// How many bytes of each output stream are kept.
pub fn bound(a: &[Value]) -> Result<Value, OwnedError> {
    let (h, bytes) = (handle(&a[0])?, number(&a[1])?);
    if !((0.0..=4.0e9).contains(&bytes) && bytes.fract() == 0.0) {
        return Err(bad(
            "bad-bound",
            format!("a bound is a whole number of bytes, got {bytes}"),
        ));
    }
    lock(&SPECS).at(h, "a spec")?.bound = bytes as usize;
    Ok(Value::Int(h))
}

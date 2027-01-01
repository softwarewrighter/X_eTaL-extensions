//! The environment and temporary directories.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use xetal_ext_sdk::{OwnedError, Value, text};

use crate::args::{bad, failure};
use crate::specs::variable;

/// A variable's value; empty when it is not set.
pub fn env(a: &[Value]) -> Result<Value, OwnedError> {
    let name = text(&a[0])?;
    variable(&name)?;
    match std::env::var(&name) {
        Ok(value) => Ok(Value::Text(value)),
        Err(std::env::VarError::NotPresent) => Ok(Value::Text(String::new())),
        Err(std::env::VarError::NotUnicode(_)) => Err(failure(
            "not-text",
            format!("the value of {name} is not UTF-8"),
        )),
    }
}

/// 1 when the variable is set (even to nothing), else 0.
pub fn has(a: &[Value]) -> Result<Value, OwnedError> {
    let name = text(&a[0])?;
    variable(&name)?;
    Ok(Value::Int(i64::from(std::env::var_os(name).is_some())))
}

/// A program's path: the name itself when it has a `/`, else the
/// first directory of PATH that holds it as a file that may be run;
/// empty when there is none.
pub fn which(a: &[Value]) -> Result<Value, OwnedError> {
    use std::os::unix::fs::PermissionsExt;
    let program = text(&a[0])?;
    let runs = |p: &Path| {
        std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    let found = if program.contains('/') {
        Some(PathBuf::from(&program)).filter(|p| runs(p))
    } else {
        std::env::var_os("PATH").and_then(|path| {
            std::env::split_paths(&path)
                .map(|d| d.join(&program))
                .find(|p| !program.is_empty() && runs(p))
        })
    };
    Ok(Value::Text(
        found.map_or_else(String::new, |p| p.display().to_string()),
    ))
}

/// The temporary directories this process made and has not cleared.
static MADE: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
static COUNT: AtomicU64 = AtomicU64::new(0);

/// A new directory under the system's temporary directory, its name
/// beginning with the prefix (letters, digits, `-`, `_` and `.`); only
/// its owner may read it. Gives its path.
pub fn temp(a: &[Value]) -> Result<Value, OwnedError> {
    use std::os::unix::fs::DirBuilderExt;
    let prefix = text(&a[0])?;
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    if prefix.is_empty() || prefix.starts_with('.') || !prefix.chars().all(plain) {
        return Err(bad(
            "bad-prefix",
            format!("{prefix:?} is not a prefix of letters, digits, - _ and ."),
        ));
    }
    let base = std::env::temp_dir();
    for _ in 0..1000 {
        let n = COUNT.fetch_add(1, Ordering::SeqCst);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let dir = base.join(format!("{prefix}-{}-{n}-{stamp:09}", std::process::id()));
        match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => {
                let text = dir.display().to_string();
                MADE.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(dir);
                return Ok(Value::Text(text));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => {
                return Err(failure(
                    "no-temp",
                    format!("cannot make a directory in {}: {e}", base.display()),
                ));
            }
        }
    }
    Err(failure(
        "no-temp",
        "no unused name for a temporary directory",
    ))
}

/// Removes a directory `temp` made in this process, with what is in
/// it; any other path is refused. Gives 1.
pub fn clear(a: &[Value]) -> Result<Value, OwnedError> {
    let dir = PathBuf::from(text(&a[0])?);
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    if !made.contains(&dir) {
        return Err(bad(
            "not-temp",
            format!(
                "{} is not a directory pr:t_emp made in this run",
                dir.display()
            ),
        ));
    }
    std::fs::remove_dir_all(&dir)
        .map_err(|e| failure("no-temp", format!("cannot remove {}: {e}", dir.display())))?;
    made.remove(&dir);
    Ok(Value::Int(1))
}

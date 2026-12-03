//! Running this program again with `XETAL_PATH` extended, rather than
//! changing its own environment: `std::env::set_var` is unsafe once
//! threads may exist (edition 2024), and the vendored CLI reads
//! `XETAL_PATH` only from the environment.

use std::ffi::OsString;
use std::process::{Command, ExitCode};

/// Runs this executable again, with the same arguments and
/// `XETAL_PATH` set to `path`. On Unix the new run replaces this
/// process (`exec`); elsewhere this one waits for it and gives back
/// its exit status.
pub fn with_library_path(path: OsString) -> ExitCode {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => {
            eprintln!("error[ext]: cannot find this executable to run it again: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut command = Command::new(exe);
    command
        .args(std::env::args_os().skip(1))
        .env("XETAL_PATH", path);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let e = command.exec();
        eprintln!("error[ext]: cannot run this executable again: {e}");
        ExitCode::FAILURE
    }
    #[cfg(not(unix))]
    match command.status() {
        Ok(status) => ExitCode::from(status.code().unwrap_or(1).clamp(0, 255) as u8),
        Err(e) => {
            eprintln!("error[ext]: cannot run this executable again: {e}");
            ExitCode::FAILURE
        }
    }
}

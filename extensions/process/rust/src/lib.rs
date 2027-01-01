//! process: run other programs from X_eTaL. An executable and a list
//! of argument texts (never a shell's command line), a working
//! directory, changes to the environment, standard input as text or
//! bytes, a timeout; back the exit status or signal, both output
//! streams as text or bytes, and the elapsed time. Several programs
//! run at once, each named by an Int (ABI V1 has no handles). Also:
//! reading an environment variable, finding a program on PATH, and
//! temporary directories. Unix only (macOS and Linux).
//!
//! A function takes two arguments at most, so a program to run is a
//! spec filled in steps: `spec` gives a handle, the setters fill it,
//! `start` uses it up and gives the handle of the run.
//!
//! The engine (`engine/`) is X_eTaL-VizForge's `vizforge-proc` and the
//! functions follow its `vizforge-host-proc` and `vizforge-host-sys`
//! (same author, MIT), offered by its ask VE1.

mod args;
mod engine;
mod results;
mod runs;
mod specs;
mod state;
mod sys;

pub use engine::{live, stop_all};

use results::{cut, err, err_bytes, out, out_bytes, seconds, status, why};
use runs::{any, done, free, kept, start, stop, wait};
use specs::{args, bound, dir, input, input_bytes, lengths, set, spec, timeout, unset};
use sys::{clear, env, has, temp, which};

xetal_ext_sdk::xetal_extension! {
    name: "process",
    version: env!("CARGO_PKG_VERSION"),
    functions: {
        spec: 1, "Char -> Int", "A spec for a program: a path, or a name found on PATH.";
        args: 2, "Int -> Char -> Int", "The spec's arguments joined into one text; gives the spec.";
        lengths: 2, "Int -> Float -> Int", "Each argument's length in characters, cutting the joined text; gives the spec.";
        dir: 2, "Int -> Char -> Int", "The directory the program runs in; gives the spec.";
        set: 2, "Int -> Char -> Int", "NAME=value: an environment variable the program sees; gives the spec.";
        unset: 2, "Int -> Char -> Int", "An environment variable the program does not see; gives the spec.";
        input: 2, "Int -> Char -> Int", "Text for the program's standard input; gives the spec.";
        input_bytes: 2, "Int -> Byte -> Int", "Bytes for the program's standard input; gives the spec.";
        timeout: 2, "Int -> Float -> Int", "Seconds the program may run; gives the spec.";
        bound: 2, "Int -> Float -> Int", "Bytes of each output stream that are kept; gives the spec.";
        start: 1, "Int -> Int", "Starts the spec's program (the spec is used up); gives the run.";
        done: 1, "Int -> Int", "1 when the run has finished, else 0; never waits.";
        any: 1, "Int -> Int", "Waits until one of the runs has finished; gives it.";
        wait: 1, "Int -> Int", "Waits until the run has finished; gives its status.";
        stop: 1, "Int -> Int", "Asks the run to end (SIGTERM, then SIGKILL); gives the run.";
        why: 1, "Int -> Char", "How a finished run ended: exit, signal, timeout or stopped.";
        status: 1, "Int -> Int", "A finished run's exit status, or its signal's number negated.";
        out: 1, "Int -> Char", "A finished run's standard output as text.";
        err: 1, "Int -> Char", "A finished run's standard error as text.";
        out_bytes: 1, "Int -> Byte", "A finished run's standard output as bytes.";
        err_bytes: 1, "Int -> Byte", "A finished run's standard error as bytes.";
        cut: 1, "Int -> Int", "Bytes of output a finished run wrote beyond the bound.";
        seconds: 1, "Int -> Float", "How long a finished run ran.";
        free: 1, "Int -> Int", "Forgets a finished run; gives it.";
        kept: 0, "Unit -> Int", "How many specs, runs and finished runs are kept, and programs alive.";
        env: 1, "Char -> Char", "An environment variable's value; empty when not set.";
        has: 1, "Char -> Int", "1 when the environment variable is set, else 0.";
        which: 1, "Char -> Char", "The path of a program found on PATH; empty when there is none.";
        temp: 1, "Char -> Char", "Makes a new temporary directory whose name begins with the prefix; its path.";
        clear: 1, "Char -> Int", "Removes a temporary directory this run made with temp.";
    }
}

//! How a run ended.

use std::time::Duration;

/// Why a program stopped running.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// It ended by itself, with an exit status.
    Exit,
    /// A signal from elsewhere ended it.
    Signal,
    /// It ran past its timeout and was ended.
    Timeout,
    /// It was stopped on request.
    Stopped,
}

impl Why {
    /// The word for it: `exit`, `signal`, `timeout` or `stopped`.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Why::Exit => "exit",
            Why::Signal => "signal",
            Why::Timeout => "timeout",
            Why::Stopped => "stopped",
        }
    }
}

/// What a program wrote to one stream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Capture {
    /// The first bytes, up to the spec's bound.
    pub bytes: Vec<u8>,
    /// How many bytes it wrote in all.
    pub total: u64,
}

impl Capture {
    /// The kept bytes as text; bytes that are not UTF-8 are replaced.
    #[must_use]
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.bytes).into_owned()
    }

    /// How many bytes were written beyond those kept.
    #[must_use]
    pub fn lost(&self) -> u64 {
        self.total - self.bytes.len() as u64
    }
}

/// A finished run.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// Why it stopped.
    pub why: Why,
    /// Its exit status (0 to 255) when it ended by itself; otherwise
    /// the number of the signal that ended it, negated.
    pub status: i32,
    /// Its standard output.
    pub out: Capture,
    /// Its standard error.
    pub err: Capture,
    /// From its start until it was gone.
    pub elapsed: Duration,
}

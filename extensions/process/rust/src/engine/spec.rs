//! What to run.

use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

/// How many bytes of each stream are kept unless a spec says otherwise.
pub const DEFAULT_BOUND: usize = 16 * 1024 * 1024;

/// A program to run and how.
#[derive(Clone, Debug)]
pub struct Spec {
    /// The executable: a path, or a name looked up on `PATH`.
    pub program: String,
    /// Its arguments, each passed as it is; one may be empty.
    pub args: Vec<String>,
    /// The directory it runs in; none is this process's own.
    pub dir: Option<PathBuf>,
    /// Changes to the environment it inherits, applied in order: a
    /// name and its value, or a name and none to remove it.
    pub env: Vec<(String, Option<String>)>,
    /// The bytes of its standard input; none gives it an empty input.
    pub input: Option<Vec<u8>>,
    /// How long it may run; none is without limit.
    pub timeout: Option<Duration>,
    /// How many bytes of each output stream are kept.
    pub bound: usize,
}

impl Spec {
    /// A program with no arguments, run here, in this environment,
    /// with an empty input and no time limit.
    #[must_use]
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            dir: None,
            env: Vec::new(),
            input: None,
            timeout: None,
            bound: DEFAULT_BOUND,
        }
    }

    /// The command to start: piped output, input piped or empty, and a
    /// process group of its own.
    pub(super) fn command(&self) -> Command {
        use std::os::unix::process::CommandExt;
        let mut command = Command::new(&self.program);
        command.args(&self.args);
        if let Some(dir) = &self.dir {
            command.current_dir(dir);
        }
        for (name, value) in &self.env {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let input = if self.input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        };
        command
            .stdin(input)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0);
        command
    }
}

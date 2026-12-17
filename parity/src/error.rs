use std::error::Error;
use std::fmt;
use std::path::Path;

/// What kind of failure this is, so that a caller (the CLI's exit code) can tell
/// a question that cannot be answered yet from one that is wrongly asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// Bad arguments, an unknown selector, a missing or malformed input.
    Invalid,
    /// A well-formed check whose Rust producer (or reference) does not exist yet.
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParityError {
    kind: ErrorKind,
    message: String,
}

impl ParityError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Invalid,
            message: message.into(),
        }
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    pub fn is_unavailable(&self) -> bool {
        self.kind == ErrorKind::Unavailable
    }

    pub fn at(path: &Path, message: impl fmt::Display) -> Self {
        Self::new(format!("{}: {message}", path.display()))
    }

    pub fn unavailable(check: &str, milestone: &str) -> Self {
        Self {
            kind: ErrorKind::Unavailable,
            message: format!(
                "{check}: no Rust producer is wired yet (owned by {milestone}); \
                 pass `--actual <path>` to check an emitted candidate without claiming producer parity"
            ),
        }
    }

    /// The reference itself is not recorded yet (its milestone has not run).
    pub fn reference_unavailable(check: &str, milestone: &str) -> Self {
        Self {
            kind: ErrorKind::Unavailable,
            message: format!("{check}: no reference is recorded yet (owned by {milestone})"),
        }
    }
}

impl fmt::Display for ParityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for ParityError {}

pub type Result<T> = std::result::Result<T, ParityError>;

use std::error::Error;
use std::fmt;
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParityError {
    message: String,
}

impl ParityError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn at(path: &Path, message: impl fmt::Display) -> Self {
        Self::new(format!("{}: {message}", path.display()))
    }

    pub fn unavailable(check: &str, milestone: &str) -> Self {
        Self::new(format!(
            "{check}: no Rust producer is wired yet (owned by {milestone}); \
             pass `--actual <path>` to check an emitted candidate without claiming producer parity"
        ))
    }
}

impl fmt::Display for ParityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for ParityError {}

pub type Result<T> = std::result::Result<T, ParityError>;

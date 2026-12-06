use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Unsupported,
    Closed,
    NavigationFailed(String),
    ScriptFailed(String),
    CaptureFailed(String),
    HibernationFailed(String),
    Backend(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unsupported => write!(formatter, "operation unsupported by web engine"),
            Self::Closed => write!(formatter, "tab is closed"),
            Self::NavigationFailed(reason) => write!(formatter, "navigation failed: {reason}"),
            Self::ScriptFailed(reason) => write!(formatter, "script failed: {reason}"),
            Self::CaptureFailed(reason) => write!(formatter, "capture failed: {reason}"),
            Self::HibernationFailed(reason) => write!(formatter, "hibernation failed: {reason}"),
            Self::Backend(reason) => write!(formatter, "web engine error: {reason}"),
        }
    }
}

impl std::error::Error for Error {}

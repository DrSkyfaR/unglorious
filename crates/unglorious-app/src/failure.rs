//! Why something did not work, for people.

use std::{fmt, path::PathBuf};

use unglorious_core::Error;

use crate::{draft::Need, value::Target};

#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    /// The command line or a second window works with the keyboard.
    Busy,
    /// Something has to be decided first. Nothing was written.
    Blocked(Vec<Need>),
    /// Reading stopped. Nothing was written.
    Read(String),
    /// The write stopped in the middle. All changes are kept for another try.
    Interrupted {
        sent: usize,
        total: usize,
        reason: String,
    },
    /// Between two looks the keyboard was exchanged or connected again. Nothing
    /// was written, because its settings are not known yet.
    Exchanged,
    /// Everything was sent, but these values came back differently.
    NotStored(Vec<Target>),
    /// The settings file cannot be read or written. Nothing was sent.
    File { path: PathBuf, reason: String },
    /// The keyboard was changed, but the file was not.
    NotSaved { path: PathBuf, reason: String },
    /// The keyboard could not be opened, or the change is impossible.
    Other(String),
}

impl Failure {
    /// True if a write reached the keyboard at least partly.
    pub fn changed_the_keyboard(&self) -> bool {
        matches!(
            self,
            Self::Interrupted { .. } | Self::NotStored(_) | Self::NotSaved { .. }
        )
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Busy => Self::Busy,
            Error::Device(error) => Self::Other(error.to_string()),
            Error::CannotRead(reason) | Error::ReadStopped(reason) => Self::Read(reason),
            Error::Interrupted {
                sent,
                total,
                source,
            } => Self::Interrupted {
                sent,
                total,
                reason: source.to_string(),
            },
            Error::NotRemembered { path, source } => Self::NotSaved {
                path,
                reason: source.to_string(),
            },
            Error::Storage { path, source } => Self::File {
                path,
                reason: source.to_string(),
            },
            Error::Invalid(invalid) => Self::Other(invalid.to_string()),
            Error::Unknown(message) => Self::Other(message),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("Another program is using the keyboard."),
            Self::Blocked(_) => f.write_str("Something has to be decided first."),
            Self::Read(reason) => write!(f, "Reading from the keyboard failed: {reason}."),
            Self::Interrupted {
                sent,
                total,
                reason,
            } => write!(
                f,
                "Writing stopped after {sent} of {total} steps: {reason}. \
                 Your changes are kept, write them again."
            ),
            Self::Exchanged => f.write_str(
                "The keyboard was connected again and is read first. Then write once more.",
            ),
            Self::NotStored(targets) => write!(
                f,
                "The keyboard did not store {} of the new values.",
                targets.len()
            ),
            Self::File { path, reason } => {
                write!(f, "The settings file {}: {reason}.", path.display())
            }
            Self::NotSaved { path, reason } => write!(
                f,
                "The keyboard was changed, but {} was not: {reason}.",
                path.display()
            ),
            Self::Other(reason) => write!(f, "The keyboard cannot be used: {reason}."),
        }
    }
}

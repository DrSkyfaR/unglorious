//! Settings, storage and write sequences for supported keyboards.
//!
//! [`Settings`] holds what was last written, or read on request. Everything that
//! is not known is `None` and never guessed silently.

pub mod access;
pub mod backup;
mod keyboard;
mod reader;
mod remember;
pub mod report;
pub mod restore;
pub mod sequence;
mod settings;
#[cfg(feature = "simulator")]
pub mod simulator;
mod snapshot;
mod store;

pub use keyboard::{Access, Found, Keyboard, Readable, Transport, find};
pub use reader::{Scope, SlotSet};
pub use remember::{differences, remember};
pub use settings::{LayerKeys, Settings, Shown, SlotSettings};
pub use snapshot::Snapshot;
pub use store::{Pending, Store, directory, peek};

/// Product name shown to users. Change it here only.
pub const APP_NAME: &str = "Unglorious";

/// File name of the udev rule that gives access to keyboards.
pub const UDEV_RULE: &str = "70-unglorious.rules";

#[derive(Debug)]
pub enum Error {
    Invalid(gmmk_proto::Invalid),
    /// Writing would overwrite something on the keyboard that we do not know.
    Unknown(String),
    Device(std::io::Error),
    /// Another program of ours works with the keyboard.
    Busy,
    /// The first, harmless request was not answered as expected.
    CannotRead(String),
    /// Reading worked at first and then stopped. Nothing was written.
    ReadStopped(String),
    Interrupted {
        sent: usize,
        total: usize,
        source: std::io::Error,
    },
    /// The keyboard was changed, but the settings file was not.
    NotRemembered {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    Storage {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(error) => error.fmt(f),
            Self::Unknown(message) => f.write_str(message),
            Self::Device(error) => write!(f, "keyboard: {error}"),
            Self::Busy => f.write_str(
                "another program is using the keyboard. Nothing was changed, try again later.",
            ),
            Self::CannotRead(reason) => write!(
                f,
                "this firmware does not support reading settings back: {reason}. \
                 No setting was changed. `unglorious report` collects what we need to know \
                 about your keyboard."
            ),
            Self::ReadStopped(reason) => write!(
                f,
                "reading stopped: {reason}. No setting was changed, try again."
            ),
            Self::Interrupted {
                sent,
                total,
                source,
            } => write!(
                f,
                "writing stopped after {sent} of {total} steps: {source}. \
                 The change is incomplete, run the command again."
            ),
            Self::NotRemembered { path, source } => write!(
                f,
                "the keyboard was changed, but this could not be saved to {}: {source}. \
                 Run the command again.",
                path.display()
            ),
            Self::Storage { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Invalid(error) => Some(error),
            Self::Unknown(_) | Self::Busy | Self::CannotRead(_) | Self::ReadStopped(_) => None,
            Self::Device(source)
            | Self::Interrupted { source, .. }
            | Self::NotRemembered { source, .. }
            | Self::Storage { source, .. } => Some(source),
        }
    }
}

impl From<gmmk_proto::Invalid> for Error {
    fn from(error: gmmk_proto::Invalid) -> Self {
        Self::Invalid(error)
    }
}

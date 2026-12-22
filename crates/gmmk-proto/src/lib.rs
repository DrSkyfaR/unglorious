//! HID frames of the GMMK PRO family.
//!
//! Pure data, no I/O. The layouts come from `docs/protocol/gmmk-pro-gmmk2.md`.
//! What the keyboard does with a frame is in `gmmk-pro-firmware-behaviour.md`.
//! A [`Frame`] or [`ReadRequest`] can only be built by this crate, and only for
//! known commands. Bootloader and firmware commands cannot be expressed.

pub mod event;
pub mod frame;
pub mod keymap;
pub mod layout;
pub mod lighting;
pub mod macros;
pub mod model;
pub mod options;
pub mod reading;
pub mod state;
pub mod usage;

pub use event::Event;
pub use frame::{Command, Frame, REPORT_ID, REPORT_LEN, Slot};
pub use keymap::{Action, Keymap};
pub use layout::{Key, Layout};
pub use lighting::{Effect, KeyLight, KeyLights, Lighting, Rgb};
pub use macros::{Macro, MacroEvent, RepeatMode};
pub use model::{Firmware, Model};
pub use options::{Latency, Level, Options, Zones};
pub use reading::{Answer, Query, ReadRequest, Reading, Reply};

/// A value the protocol cannot express or that is not known to be safe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(pub String);

impl Invalid {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl std::fmt::Display for Invalid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Invalid {}

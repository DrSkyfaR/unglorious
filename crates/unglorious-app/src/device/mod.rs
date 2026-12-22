//! The connected keyboard, seen from the outside.

mod check;
mod host;
mod jobs;
mod service;
mod worker;

pub use host::{Host, Link, Scan, SystemHost, Unsupported, UnsupportedReason};
pub use service::{Command, Event, Service, Setup, Timing, WriteJob};

use unglorious_core::Found;

use crate::{failure::Failure, known::Board};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Reads all settings after the keyboard was connected.
    Reading,
    /// Reads what is about to be replaced.
    Checking,
    Writing,
    /// Reads back what was written.
    Verifying,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub phase: Phase,
    pub done: usize,
    pub total: usize,
}

impl Progress {
    /// Share of the whole job, 0-1. A write has three phases.
    pub fn fraction(self) -> f64 {
        let part = self.done as f64 / self.total.max(1) as f64;
        match self.phase {
            Phase::Reading => part,
            Phase::Checking => 0.2 * part,
            Phase::Writing => 0.2 + 0.6 * part,
            Phase::Verifying => 0.8 + 0.2 * part,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum State {
    /// Nothing was looked for yet, or the keyboard was plugged in just now.
    Searching,
    NoDevice,
    /// A device of the vendor that this program must not write to.
    Unsupported(Unsupported),
    /// The udev rule is missing.
    NoPermission,
    /// Waits for a firmware update or a repair. Never written to.
    Bootloader,
    /// Two keyboards of the same model. They have no serial number, so their
    /// settings would get mixed up.
    Twins,
    Reading(Progress),
    Ready,
    /// Cannot be cancelled. Closing the app waits for the end.
    Writing(Progress),
    /// See [`crate::App::retry`].
    Failed(Failure),
}

/// Whether the settings can be read from the keyboard.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum ReadBack {
    #[default]
    NotTried,
    Works,
    /// This firmware does not answer. All values come from our own file.
    Missing(String),
    /// The answers contradict each other in these values, so they are not used.
    Contradictory(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connected {
    pub name: String,
    /// `None` for the bootloader.
    pub board: Option<Board>,
    pub vendor_id: u16,
    pub product_id: u16,
    pub version: Option<u16>,
    /// USB port, for telling several keyboards apart.
    pub port: String,
}

impl From<&Found> for Connected {
    fn from(found: &Found) -> Self {
        Self {
            name: found.name.clone(),
            board: found.model.map(|model| Board {
                model,
                version: found.node.version,
            }),
            vendor_id: found.node.vendor_id,
            product_id: found.node.product_id,
            version: found.node.version,
            port: found.node.port.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    pub state: State,
    pub keyboard: Option<Connected>,
    /// All supported keyboards, if there are several to choose from.
    pub choices: Vec<Connected>,
    pub read_back: ReadBack,
}

impl Default for Status {
    fn default() -> Self {
        Self {
            state: State::Searching,
            keyboard: None,
            choices: Vec::new(),
            read_back: ReadBack::default(),
        }
    }
}

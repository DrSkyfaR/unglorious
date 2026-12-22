//! Requests that read settings back, and the check of raw answers.
//!
//! These are feature reports like a [`Frame`](crate::Frame), but of a type of
//! their own, so that a request can never end up in a write sequence.

use serde::Serialize;

use crate::{REPORT_ID, REPORT_LEN, Slot};

/// The keyboard clears this byte once the answer is complete.
const MARKER_OFFSET: usize = 4;
const MARKER: u8 = 0x5A;

/// Page of the key colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Page {
    First = 0,
    Second = 1,
    Third = 2,
}

impl Page {
    pub const ALL: [Page; 3] = [Page::First, Page::Second, Page::Third];
}

/// Everything that can be asked for. 0x82 is missing because the firmware
/// returns the wrong data for it; so colour and speed of an effect are unreadable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Query {
    Active,
    Keymap(Slot),
    MacroModes(Slot),
    MacroData(u8),
    KeyLights(Slot, Page),
    /// Properties of all nine slots.
    Slots,
    PollingRate,
}

impl Query {
    pub fn command(self) -> u8 {
        match self {
            Self::Active => 0x81,
            Self::Keymap(_) => 0x83,
            Self::MacroModes(_) => 0x84,
            Self::MacroData(_) => 0x85,
            Self::KeyLights(..) => 0x86,
            Self::Slots => 0x87,
            Self::PollingRate => 0x88,
        }
    }

    /// Bytes 2 and 3. The keyboard remembers them as the slot of the next effect
    /// frame, so they hold a valid slot even if the command does not need one.
    fn address(self) -> [u8; 2] {
        match self {
            Self::Keymap(slot) | Self::MacroModes(slot) | Self::KeyLights(slot, _) => {
                [slot.profile(), slot.layer()]
            }
            Self::MacroData(id) => [id, 1],
            Self::Active | Self::Slots | Self::PollingRate => [1, 1],
        }
    }
}

/// One read request, ready for hidraw.
#[derive(Clone, PartialEq, Eq)]
pub struct ReadRequest {
    query: Query,
    bytes: [u8; REPORT_LEN],
}

impl ReadRequest {
    pub fn new(query: Query) -> Self {
        let mut bytes = [0; REPORT_LEN];
        bytes[0] = REPORT_ID;
        bytes[1] = query.command();
        bytes[2..4].copy_from_slice(&query.address());
        bytes[MARKER_OFFSET] = MARKER;
        if let Query::KeyLights(_, page) = query {
            bytes[5] = page as u8;
        }
        Self { query, bytes }
    }

    pub fn as_bytes(&self) -> &[u8; REPORT_LEN] {
        &self.bytes
    }

    pub fn query(&self) -> Query {
        self.query
    }

    /// Sorts out what the keyboard returned. Byte 0 is not looked at: it is
    /// cleared too early, and keyboard LED reports overwrite it.
    pub fn check(&self, received: &[u8]) -> Reply {
        let Ok(bytes) = <[u8; REPORT_LEN]>::try_from(received) else {
            return Reply::Short;
        };
        if bytes[1..4] != self.bytes[1..4] || bytes[MARKER_OFFSET] != 0 {
            return Reply::NotReady;
        }
        Reply::Complete(Answer {
            query: self.query,
            bytes,
        })
    }
}

impl std::fmt::Debug for ReadRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} {:02X?}", self.query, &self.bytes[..8])
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::large_enum_variant, reason = "lives only for one check")]
pub enum Reply {
    Complete(Answer),
    /// Old data, or the request itself: ask for the answer again.
    NotReady,
    /// A Caps Lock LED report came in between: send the request again.
    Short,
}

/// A complete raw answer. The data in it is not checked yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    query: Query,
    bytes: [u8; REPORT_LEN],
}

impl Answer {
    pub fn query(&self) -> Query {
        self.query
    }

    pub fn as_bytes(&self) -> &[u8; REPORT_LEN] {
        &self.bytes
    }
}

/// A byte from the keyboard: understood, or kept as it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Reading<T> {
    Known(T),
    Raw { raw: u8 },
}

impl<T> Reading<T> {
    pub(crate) fn new(raw: u8, known: Option<T>) -> Self {
        known.map_or(Self::Raw { raw }, Self::Known)
    }

    pub fn known(self) -> Option<T> {
        match self {
            Self::Known(value) => Some(value),
            Self::Raw { .. } => None,
        }
    }
}

impl Reading<bool> {
    pub(crate) fn flag(raw: u8) -> Self {
        Self::new(
            raw,
            [Some(false), Some(true)]
                .get(usize::from(raw))
                .copied()
                .flatten(),
        )
    }

    /// For the Caps Lock indicator, where 0 means on.
    pub(crate) fn inverted_flag(raw: u8) -> Self {
        match Self::flag(raw) {
            Self::Known(value) => Self::Known(!value),
            raw => raw,
        }
    }
}

//! The 256-byte feature report and its header commands.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{Effect, Invalid, Level, Options};

pub const REPORT_ID: u8 = 0x07;
/// Report length including the report ID at offset 0.
pub const REPORT_LEN: usize = 256;

const SHORT_WAIT: Duration = Duration::from_millis(100);
/// The keyboard still needs the received data after a sector erase, and gives
/// an erase up to 255 ms. A frame that comes earlier can damage what is stored.
const ERASE_WAIT: Duration = Duration::from_millis(400);
/// Several erases in a row, after which the keyboard is idle again.
pub const FULL_WAIT: Duration = Duration::from_millis(550);

/// Every command this crate can send. There is deliberately no other;
/// read requests have a type of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Command {
    Commit = 0x01,
    Effect = 0x02,
    Keymap = 0x03,
    MacroModes = 0x04,
    MacroData = 0x05,
    KeyLights = 0x06,
    Properties = 0x07,
}

/// One feature report, ready for hidraw, with the wait it needs afterwards.
#[derive(Clone, PartialEq, Eq)]
pub struct Frame {
    bytes: [u8; REPORT_LEN],
    command: Command,
    wait: Duration,
}

impl Frame {
    pub(crate) fn new(command: Command) -> Self {
        let mut bytes = [0; REPORT_LEN];
        bytes[0] = REPORT_ID;
        bytes[1] = command as u8;
        let wait = match command {
            Command::Effect | Command::KeyLights | Command::Properties => SHORT_WAIT,
            Command::MacroModes | Command::MacroData => ERASE_WAIT,
            Command::Commit | Command::Keymap => FULL_WAIT,
        };
        Self {
            bytes,
            command,
            wait,
        }
    }

    pub(crate) fn for_slot(command: Command, slot: Slot) -> Self {
        let mut frame = Self::new(command);
        frame.set(2, slot.profile);
        frame.set(3, slot.layer);
        frame
    }

    /// Writes a payload byte. Report ID and command are not reachable.
    pub(crate) fn set(&mut self, offset: usize, value: u8) {
        assert!((2..REPORT_LEN).contains(&offset), "payload offset {offset}");
        self.bytes[offset] = value;
    }

    pub fn as_bytes(&self) -> &[u8; REPORT_LEN] {
        &self.bytes
    }

    pub fn command(&self) -> Command {
        self.command
    }

    /// Time the keyboard gets before the next frame.
    pub fn wait(&self) -> Duration {
        self.wait
    }

    /// Selects profile and layer; also ends a group of changes.
    pub fn commit(slot: Slot) -> Self {
        Self::for_slot(Command::Commit, slot)
    }

    /// Effect, brightness and all options of a slot share one frame.
    pub fn properties(slot: Slot, effect: Effect, brightness: Level, options: &Options) -> Self {
        let mut frame = Self::for_slot(Command::Properties, slot);
        frame.set(4, effect as u8);
        frame.set(5, u8::from(options.win_lock));
        frame.set(6, u8::from(options.key_colours));
        // Inverted: 0 switches the indicator on.
        frame.set(7, u8::from(!options.caps_indicator));
        frame.set(8, brightness.get());
        frame.set(9, options.zones as u8);
        frame.set(10, options.latency.millis());
        frame
    }

    /// The frame erases a sector whose data is needed until the end.
    pub(crate) fn wait_for_erase(mut self) -> Self {
        self.wait = self.wait.max(ERASE_WAIT);
        self
    }

    /// Lets the keyboard finish completely before anything else is sent.
    pub fn wait_until_idle(mut self) -> Self {
        self.wait = FULL_WAIT;
        self
    }
}

impl std::fmt::Debug for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let used = self
            .bytes
            .iter()
            .rposition(|b| *b != 0)
            .map_or(0, |last| last + 1);
        write!(f, "{:?} {:02X?}", self.command, &self.bytes[..used])
    }
}

/// Profile and layer, both 1-3 as on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "RawSlot")]
pub struct Slot {
    profile: u8,
    layer: u8,
}

#[derive(Deserialize)]
struct RawSlot {
    profile: u8,
    layer: u8,
}

impl TryFrom<RawSlot> for Slot {
    type Error = Invalid;
    fn try_from(raw: RawSlot) -> Result<Self, Invalid> {
        Slot::new(raw.profile, raw.layer)
    }
}

impl Slot {
    pub const COUNT: u8 = 3;

    pub fn new(profile: u8, layer: u8) -> Result<Self, Invalid> {
        let valid = 1..=Self::COUNT;
        if !valid.contains(&profile) || !valid.contains(&layer) {
            return Err(Invalid::new(format!(
                "profile {profile}, layer {layer}: both must be 1-3"
            )));
        }
        Ok(Self { profile, layer })
    }

    pub fn profile(self) -> u8 {
        self.profile
    }

    pub fn layer(self) -> u8 {
        self.layer
    }

    /// All nine combinations.
    pub fn all() -> impl Iterator<Item = Slot> {
        (1..=Self::COUNT)
            .flat_map(|profile| (1..=Self::COUNT).map(move |layer| Slot { profile, layer }))
    }
}

impl Default for Slot {
    fn default() -> Self {
        Self {
            profile: 1,
            layer: 1,
        }
    }
}

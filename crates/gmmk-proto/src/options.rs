//! Values that go into the properties of a slot, and the scales of the keyboard.

use serde::{Deserialize, Serialize};

use crate::Invalid;

/// Brightness in the 20 steps of the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Level(u8);

impl Level {
    pub const MAX: Level = Level(20);

    /// Rounds down like the vendor application.
    pub fn from_percent(percent: u8) -> Self {
        Self(percent.min(100) / 5)
    }

    pub fn percent(self) -> u8 {
        self.0 * 5
    }

    pub(crate) fn get(self) -> u8 {
        self.0
    }
}

impl From<Level> for u8 {
    fn from(level: Level) -> u8 {
        level.0
    }
}

impl TryFrom<u8> for Level {
    type Error = Invalid;
    fn try_from(level: u8) -> Result<Self, Invalid> {
        if level > Self::MAX.0 {
            return Err(Invalid::new(format!("brightness {level}: use 0-20")));
        }
        Ok(Self(level))
    }
}

/// Which lights are on. Firmware before 0017 ignores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[repr(u8)]
pub enum Zones {
    #[default]
    All = 0,
    KeysOnly = 1,
    SidesOnly = 2,
}

impl Zones {
    pub fn from_wire(value: u8) -> Option<Self> {
        [Self::All, Self::KeysOnly, Self::SidesOnly]
            .into_iter()
            .find(|zones| *zones as u8 == value)
    }
}

/// Input latency in ms, 2-16: the time between two scans of the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub struct Latency(u8);

impl Latency {
    /// What the vendor and the Fn key offer. Others only come from a keyboard.
    pub const OFFERED: [u8; 3] = [2, 8, 16];

    pub fn millis(self) -> u8 {
        self.0
    }
}

impl Default for Latency {
    fn default() -> Self {
        Self(16)
    }
}

impl From<Latency> for u8 {
    fn from(latency: Latency) -> u8 {
        latency.0
    }
}

impl TryFrom<u8> for Latency {
    type Error = Invalid;
    fn try_from(millis: u8) -> Result<Self, Invalid> {
        if !(2..=16).contains(&millis) {
            return Err(Invalid::new(format!("latency {millis} ms: use 2-16")));
        }
        Ok(Self(millis))
    }
}

/// Settings of a slot that travel with every change of effect or brightness.
/// The default is what the vendor application sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Switches the Meta keys off.
    pub win_lock: bool,
    /// Draws the colours of single keys over the effect.
    pub key_colours: bool,
    /// Side lights blink while Caps Lock is on. One value for all slots.
    pub caps_indicator: bool,
    pub zones: Zones,
    pub latency: Latency,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            win_lock: false,
            key_colours: true,
            caps_indicator: true,
            zones: Zones::default(),
            latency: Latency::default(),
        }
    }
}

/// Speed 0-100 percent as the step time 20-1 that the firmware's own keys use.
pub fn speed_to_wire(percent: u8) -> u8 {
    let steps = (u16::from(percent.min(100)) * 19 + 50) / 100;
    20 - steps as u8
}

/// Inverse of [`speed_to_wire`]. `None` outside of the 20 steps.
pub fn speed_from_wire(value: u8) -> Option<u8> {
    (1..=20)
        .contains(&value)
        .then(|| ((u16::from(20 - value) * 100 + 9) / 19) as u8)
}

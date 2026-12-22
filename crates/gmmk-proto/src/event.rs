//! Input reports the keyboard sends on its event collection.

use crate::{Effect, Level, Reading, Rgb, Slot, layout::KEY_COUNT, options::speed_from_wire};

const EVENT_REPORT_ID: u8 = 0x04;
pub const EVENT_LEN: usize = 9;
const ACKNOWLEDGED: u8 = 0xAA;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Follows a frame from this computer. Ignore it to avoid loops.
    Host,
    Keyboard,
}

/// Colour of an effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectColour {
    Single(Rgb),
    Multicolour,
    /// A fixed colour of the firmware, by its number.
    Preset(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// A slot was selected, or one of its switches changed.
    SlotSelected {
        slot: Slot,
        effect: Reading<Effect>,
        win_lock: Reading<bool>,
        key_colours: Reading<bool>,
        caps_indicator: Reading<bool>,
        origin: Reading<Origin>,
    },
    LightingChanged {
        slot: Slot,
        effect: Reading<Effect>,
        /// Percent, higher is faster.
        speed: Reading<u8>,
        brightness: Reading<Level>,
    },
    /// A key with the launch action, by key index.
    LaunchKey {
        index: u8,
        pressed: bool,
    },
    /// The keyboard received a frame. It may still be working on it.
    Acknowledged {
        command: u8,
    },
    /// Only after another program switched these reports on.
    KeyPressed {
        index: u8,
    },
    ColourChanged {
        effect: Reading<Effect>,
        colour: EffectColour,
    },
    DirectionChanged {
        effect: Reading<Effect>,
        /// Which way is which is not known.
        reversed: Reading<bool>,
    },
    Unknown([u8; EVENT_LEN]),
}

impl Event {
    /// Decodes a report including its report ID. `None` for other reports.
    pub fn parse(report: &[u8]) -> Option<Self> {
        let raw: [u8; EVENT_LEN] = report.try_into().ok()?;
        if raw[0] != EVENT_REPORT_ID {
            return None;
        }
        Some(Self::known(raw).unwrap_or(Self::Unknown(raw)))
    }

    fn known(raw: [u8; EVENT_LEN]) -> Option<Self> {
        let [_, code, a, b, c, d, e, f, g] = raw;
        let effect = |id| Reading::new(id, Effect::from_wire(id));
        Some(match code {
            0xF1 => Self::SlotSelected {
                slot: Slot::new(a, b).ok()?,
                effect: effect(c),
                win_lock: Reading::flag(d),
                key_colours: Reading::flag(e),
                caps_indicator: Reading::inverted_flag(f),
                origin: match g {
                    1 => Reading::Known(Origin::Host),
                    2 => Reading::Known(Origin::Keyboard),
                    raw => Reading::Raw { raw },
                },
            },
            0xF2 => Self::LightingChanged {
                slot: Slot::new(a, b).ok()?,
                effect: effect(c),
                speed: Reading::new(d, speed_from_wire(d)),
                brightness: Reading::new(e, Level::try_from(e).ok()),
            },
            0xF7 => Self::LaunchKey {
                index: key_index(a, b)?,
                pressed: a & 0x80 != 0,
            },
            0xF8 if b == ACKNOWLEDGED => Self::Acknowledged { command: a },
            0xF8 if a & 0x80 != 0 => Self::KeyPressed {
                index: key_index(a, b)?,
            },
            0xF9 => Self::ColourChanged {
                effect: effect(a),
                colour: match b {
                    0 => EffectColour::Single(Rgb(c, d, e)),
                    1 => EffectColour::Multicolour,
                    preset => EffectColour::Preset(preset),
                },
            },
            0xFA => Self::DirectionChanged {
                effect: effect(a),
                reversed: Reading::flag(b),
            },
            _ => return None,
        })
    }
}

/// Bit 7 of the row only tells press from release.
fn key_index(row: u8, column: u8) -> Option<u8> {
    let index = usize::from(row & 0x7F) * 20 + usize::from(column);
    (column < 20 && index < KEY_COUNT).then_some(index as u8)
}

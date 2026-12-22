//! Meaning of the answers. The data is not trusted: what is out of range or
//! unknown stays visible as a raw value and is never guessed.

use serde::Serialize;

use crate::{
    Action, Answer, Effect, Invalid, Key, KeyLight, KeyLights, Latency, Layout, Level, MacroEvent,
    Query, Reading, Rgb, Slot, Zones, layout::KEY_COUNT,
};

fn wrong_answer() -> Invalid {
    Invalid::new("this is the answer to another request")
}

/// The slot in use. Parsed strictly, because this answer decides whether the
/// firmware understands read requests at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ActiveState {
    pub slot: Slot,
    pub effect: Effect,
    pub win_lock: bool,
    pub key_colours: bool,
    pub caps_indicator: bool,
}

impl ActiveState {
    pub fn parse(answer: &Answer) -> Result<Self, Invalid> {
        if answer.query() != Query::Active {
            return Err(wrong_answer());
        }
        let data = answer.as_bytes();
        let flag = |offset: usize| match data[offset] {
            0 => Ok(false),
            1 => Ok(true),
            other => Err(Invalid::new(format!("switch {offset} has value {other}"))),
        };
        Ok(Self {
            slot: Slot::new(data[8], data[9])?,
            effect: Effect::from_wire(data[10])
                .ok_or_else(|| Invalid::new(format!("effect {}", data[10])))?,
            win_lock: flag(11)?,
            key_colours: flag(12)?,
            caps_indicator: !flag(13)?,
        })
    }
}

/// Stored properties of one slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SlotState {
    pub effect: Reading<Effect>,
    pub brightness: Reading<Level>,
    pub win_lock: Reading<bool>,
    pub key_colours: Reading<bool>,
    pub key_brightness: Reading<Level>,
    pub zones: Reading<Zones>,
    pub latency: Reading<Latency>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotTable {
    /// `None` for a record that was erased and never written again.
    slots: [Option<SlotState>; 9],
    pub caps_indicator: Reading<bool>,
}

impl SlotTable {
    const RECORD: usize = 16;

    fn position(slot: Slot) -> usize {
        usize::from((slot.profile() - 1) * Slot::COUNT + slot.layer() - 1)
    }

    /// Fails if the records do not name their slots: then this is something else.
    pub fn parse(answer: &Answer) -> Result<Self, Invalid> {
        if answer.query() != Query::Slots {
            return Err(wrong_answer());
        }
        let data = answer.as_bytes();
        let mut slots = [None; 9];
        for slot in Slot::all() {
            let start = 8 + Self::RECORD * Self::position(slot);
            let record = &data[start..start + Self::RECORD];
            if record[..10].iter().all(|byte| *byte == 0xFF) {
                continue;
            }
            if record[..2] != [slot.profile(), slot.layer()] {
                return Err(Invalid::new(format!(
                    "the settings of profile {}, layer {} are not where they should be",
                    slot.profile(),
                    slot.layer()
                )));
            }
            let level = |raw: u8| Reading::new(raw, Level::try_from(raw).ok());
            slots[Self::position(slot)] = Some(SlotState {
                effect: Reading::new(record[2], Effect::from_wire(record[2])),
                win_lock: Reading::flag(record[3]),
                key_colours: Reading::flag(record[4]),
                key_brightness: level(record[6]),
                brightness: level(record[7]),
                zones: Reading::new(record[8], Zones::from_wire(record[8])),
                latency: Reading::new(record[9], Latency::try_from(record[9]).ok()),
            });
        }
        Ok(Self {
            slots,
            caps_indicator: Reading::inverted_flag(data[158]),
        })
    }

    pub fn get(&self, slot: Slot) -> Option<&SlotState> {
        self.slots[Self::position(slot)].as_ref()
    }
}

/// What a key does according to the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Assigned {
    Known(Action),
    Raw { kind: u8, value: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeymapState {
    table: [(u8, u8); KEY_COUNT],
}

impl KeymapState {
    pub fn parse(answer: &Answer) -> Result<Self, Invalid> {
        if !matches!(answer.query(), Query::Keymap(_)) {
            return Err(wrong_answer());
        }
        let data = answer.as_bytes();
        let entry = |index| (data[8 + index], data[8 + KEY_COUNT + index]);
        Ok(Self {
            table: std::array::from_fn(entry),
        })
    }

    /// Ids of all macros in the table, with repetitions.
    pub fn macros(&self) -> impl Iterator<Item = u8> + '_ {
        let entries = self.table.iter().filter(|(kind, _)| *kind == 5);
        entries.map(|(_, id)| *id)
    }

    /// Keys that differ from the factory. Positions without a key are left out,
    /// and so is Fn: the keyboard does not use their entries.
    pub fn changes(&self, layout: Layout) -> Vec<(&'static Key, Assigned)> {
        let keys = layout.keys().iter().filter(|key| !key.is_fn());
        keys.filter_map(|key| {
            let (kind, value) = self.table[usize::from(key.index)];
            let (factory_kind, factory_value) = key.default_wire();
            let action = Action::from_wire(kind, value);
            let same = match action {
                Some(action) => Some(action) == Action::from_wire(factory_kind, factory_value),
                None => (kind, value) == key.default_wire(),
            };
            let now = action.map_or(Assigned::Raw { kind, value }, Assigned::Known);
            (!same).then_some((key, now))
        })
        .collect()
    }
}

/// Raw repeat mode of each key index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacroModes([u16; KEY_COUNT]);

impl MacroModes {
    pub fn parse(answer: &Answer) -> Result<Self, Invalid> {
        if !matches!(answer.query(), Query::MacroModes(_)) {
            return Err(wrong_answer());
        }
        let data = answer.as_bytes();
        let mode = |i| u16::from_be_bytes([data[8 + 2 * i], data[9 + 2 * i]]);
        Ok(Self(std::array::from_fn(mode)))
    }

    pub fn get(&self, index: u8) -> Option<u16> {
        self.0.get(usize::from(index)).copied()
    }
}

/// Events of a macro up to the end mark. `None` if it was never written. Usages
/// are as stored; `Macro::check` tells whether they make sense.
pub fn macro_events(answer: &Answer) -> Result<Option<Vec<MacroEvent>>, Invalid> {
    if !matches!(answer.query(), Query::MacroData(_)) {
        return Err(wrong_answer());
    }
    let data = &answer.as_bytes()[8..];
    if data.iter().all(|byte| *byte == 0xFF) {
        return Ok(None);
    }
    let events = data
        .as_chunks::<3>()
        .0
        .iter()
        .take_while(|event| event[2] != 0)
        .map(|event| MacroEvent {
            usage: event[2],
            pressed: event[0] & 0x80 != 0,
            delay_ms: u16::from_be_bytes([event[0] & 0x7F, event[1]]),
        });
    Ok(Some(events.collect()))
}

/// Colour record of one light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum LightState {
    Known(KeyLight),
    Raw { raw: [u8; 5] },
}

/// Colours on one page by LED index. Lights without a colour are left out.
pub fn key_lights(answer: &Answer) -> Result<Vec<(u8, LightState)>, Invalid> {
    let Query::KeyLights(_, page) = answer.query() else {
        return Err(wrong_answer());
    };
    let first = page as u8 * KeyLights::PER_PAGE;
    let records = answer.as_bytes()[8..].as_chunks::<5>().0;
    let lights = (first..first + KeyLights::PER_PAGE)
        .zip(records)
        .filter(|(_, record)| record[0] != 0 && **record != [0xFF; 5]);
    let state = |(led, &raw): (u8, &[u8; 5])| {
        let [mode, index, r, g, b] = raw;
        let light = KeyLight {
            colour: Rgb(r, g, b),
            brightness: 100,
            breathing: mode != 0xFF,
        };
        let known = index == led;
        let state = if known {
            LightState::Known(light)
        } else {
            LightState::Raw { raw }
        };
        (led, state)
    };
    Ok(lights.map(state).collect())
}

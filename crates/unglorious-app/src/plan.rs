//! Turns pending changes into frames. Uses the sequences of the core as they
//! are, because they are the ones that were tried on a real keyboard.

use std::collections::BTreeSet;

use gmmk_proto::{Command, Frame, Invalid, Level, Lighting, Slot, lighting::ColourChoice};
use unglorious_core::{Error, LayerKeys, Settings, Shown, Snapshot, sequence};

use crate::{
    draft::{Need, WHITE, Wanted},
    value::{Group, Part, Target, Value},
};

const DEFAULT_SPEED: u8 = 50;

/// A value that has to be sent along although nobody knows the present one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Assumed {
    pub target: Target,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Empty if the keyboard already has everything.
    pub frames: Vec<Frame>,
    /// What we know after the write.
    pub settings: Settings,
    pub groups: BTreeSet<(Slot, Group)>,
    /// Slots that get colour and speed of the effect too.
    pub looks: BTreeSet<Slot>,
    pub assumed: Vec<Assumed>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Refusal {
    Needs(Vec<Need>),
    Invalid(Invalid),
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        match error {
            Error::Invalid(invalid) => Self::Invalid(invalid),
            other => Self::Invalid(Invalid(other.to_string())),
        }
    }
}

/// Plans all changed slots. The one in `view` comes last and is active then.
/// `keyboard` holds what was read just now, if this is possible.
pub fn plan(wanted: &Wanted<'_>, view: Slot, keyboard: Option<&Snapshot>) -> Result<Plan, Refusal> {
    let needs = wanted.open_needs(view);
    if !needs.is_empty() {
        return Err(Refusal::Needs(needs));
    }
    let groups = wanted.groups(view);
    let mut slots: Vec<Slot> = groups.iter().map(|(slot, _)| *slot).collect();
    slots.dedup();
    slots.sort_by_key(|slot| *slot == view);

    let mut settings = wanted.known.clone();
    if let Some(Value::Switch(on)) = wanted.get(Target::CapsIndicator) {
        settings.caps_indicator = Some(on);
    }
    let mut frames: Vec<Frame> = Vec::new();
    let mut looks = BTreeSet::new();
    let mut assumed = Vec::new();
    for slot in slots {
        let has = |group| groups.contains(&(slot, group));
        if has(Group::Keys) {
            keys(&mut settings, wanted, slot);
            let (layout, firmware) = (wanted.board.layout(), wanted.board.firmware());
            let sequence = sequence::keys(&settings, layout, firmware, slot)?;
            let mut sequence = match keyboard {
                Some(keyboard) => sequence::without_stored_macros(sequence, keyboard),
                None => sequence,
            };
            // The keyboard has each macro once, whichever slots play it.
            sequence.retain(|frame| {
                frame.command() != Command::MacroData || !frames.iter().any(|f| f == frame)
            });
            frames.extend(sequence);
        }
        if has(Group::KeyColours) {
            key_colours(&mut settings, wanted, slot)?;
            let layout = wanted.board.layout();
            frames.extend(sequence::key_lights(&settings, layout, slot, false)?);
        }
        if has(Group::Light) {
            let look = light(&mut settings, wanted, slot, &mut assumed);
            let before = settings.clone();
            settings.assume_options(slot);
            note_options(&before, wanted, slot, &mut assumed);
            if look {
                looks.insert(slot);
            }
            frames.extend(if look {
                sequence::lighting(&settings, slot)?
            } else {
                sequence::options(&settings, slot)?
            });
            // Sent because the frame has room for it, but the keyboard ignores it.
            let ignored = before.slot(slot).cloned().unwrap_or_default();
            let values = settings.slot_mut(slot);
            if !wanted.board.takes_latency() {
                values.latency = ignored.latency;
            }
            if !wanted.board.takes_zones() {
                values.zones = ignored.zones;
            }
        }
    }
    // Switching costs flash writes too, so it is done only if it is needed.
    let last = Frame::commit(view);
    let ends_there = match frames.last() {
        Some(frame) => frame.command() == Command::Commit && frame.as_bytes() == last.as_bytes(),
        None => wanted.known.active == Some(view),
    };
    if !ends_there {
        frames.extend(sequence::select(view));
    }
    settings.active = Some(view);
    Ok(Plan {
        frames,
        settings,
        groups,
        looks,
        assumed,
    })
}

fn part(wanted: &Wanted<'_>, slot: Slot, part: Part) -> Option<Value> {
    wanted.get(Target::Slot(slot, part))
}

fn keys(settings: &mut Settings, wanted: &Wanted<'_>, slot: Slot) {
    let mut keys = LayerKeys::new();
    for index in wanted.board.assignable() {
        let action = part(wanted, slot, Part::Key(index)).and_then(Value::action);
        if let Some(action) = action.flatten() {
            keys.insert(index, action);
            if let gmmk_proto::Action::Macro(id) = action
                && let Some(Value::Macro(Some(new))) = wanted.get(Target::Macro(id))
            {
                match settings.macros.iter_mut().find(|m| m.id == id) {
                    Some(old) => *old = new,
                    None => settings.macros.push(new),
                }
            }
        }
    }
    settings.slot_mut(slot).keys = Some(keys);
}

fn key_colours(settings: &mut Settings, wanted: &Wanted<'_>, slot: Slot) -> Result<(), Error> {
    let values = settings.slot_mut(slot);
    let mut lights = values.key_lights.take().unwrap_or_default();
    for led in wanted.board.leds() {
        let light = wanted.light(slot, led).flatten();
        lights.set(wanted.board.layout(), led, light)?;
    }
    values.key_lights = Some(lights);
    let brightness = part(wanted, slot, Part::KeyBrightness).and_then(Value::level);
    values.key_brightness = Some(brightness.unwrap_or(Level::MAX));
    Ok(())
}

/// Takes over effect and switches. True if colour and speed have to be sent.
fn light(
    settings: &mut Settings,
    wanted: &Wanted<'_>,
    slot: Slot,
    assumed: &mut Vec<Assumed>,
) -> bool {
    let mut assume = |part| {
        assumed.push(Assumed {
            target: Target::Slot(slot, part),
        });
    };
    let effect = wanted.effect(slot).expect("checked by the needs");
    let level = wanted.brightness(slot).unwrap_or_else(|| {
        assume(Part::Brightness);
        Level::MAX
    });
    let old = wanted.known.slot(slot).and_then(|v| v.lighting.clone());
    let lighting = wanted.sends_look(slot).then(|| {
        let speed = wanted.speed(slot).unwrap_or_else(|| {
            if wanted.has_speed(effect) {
                assume(Part::Speed);
            }
            DEFAULT_SPEED
        });
        let colour = match effect.colour_choice() {
            ColourChoice::None => wanted.colour(slot),
            ColourChoice::SingleOnly => Some(wanted.colour(slot).unwrap_or(WHITE)),
            ColourChoice::SingleOrMulti => {
                let single = wanted.multicolour(slot) != Some(true);
                wanted.colour(slot).filter(|_| single)
            }
        };
        Lighting {
            effect,
            brightness: level.percent(),
            speed,
            colour,
        }
    });
    // Brightness is part of the options. The frame of the effect has room for it
    // too, but the keyboard does not use it.
    let frame = |lighting: &Lighting| {
        let brightness = level.percent();
        let lighting = Lighting {
            brightness,
            ..lighting.clone()
        };
        lighting.effect_frame()
    };
    let incomplete = wanted.is_unfinished(slot, Group::Light);
    let sends_look = lighting
        .as_ref()
        .is_some_and(|new| incomplete || old.is_none_or(|old| frame(&old) != frame(new)));

    let values = settings.slot_mut(slot);
    values.shown = lighting.is_none().then_some(Shown {
        effect,
        brightness: level,
    });
    values.lighting = lighting;
    let switch = |name| part(wanted, slot, name).and_then(Value::switch);
    values.win_lock = switch(Part::WinLock);
    values.key_colours = switch(Part::KeyColoursShown);
    values.zones = part(wanted, slot, Part::Zones).and_then(Value::zones);
    values.latency = part(wanted, slot, Part::Latency).and_then(Value::latency);
    sends_look
}

/// Lists the switches that were unknown until now, unless the keyboard ignores
/// them anyway.
fn note_options(before: &Settings, wanted: &Wanted<'_>, slot: Slot, assumed: &mut Vec<Assumed>) {
    let values = before.slot(slot).cloned().unwrap_or_default();
    let mut note = |known: bool, target| {
        if !known {
            assumed.push(Assumed { target });
        }
    };
    note(before.caps_indicator.is_some(), Target::CapsIndicator);
    let mut option = |known, part| {
        if wanted.board.takes(part) {
            note(known, Target::Slot(slot, part));
        }
    };
    option(values.win_lock.is_some(), Part::WinLock);
    option(values.key_colours.is_some(), Part::KeyColoursShown);
    option(values.zones.is_some(), Part::Zones);
    option(values.latency.is_some(), Part::Latency);
}

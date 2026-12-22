//! Order of frames for each change. Follows `docs/protocol/gmmk-pro-gmmk2.md`,
//! section 4, and `gmmk-pro-firmware-behaviour.md`. Building a sequence never
//! touches a device.

use std::collections::BTreeSet;

use gmmk_proto::{Action, Command, Firmware, Frame, Layout, Level, Slot, macros::modes_frame};

use crate::{Error, Settings, Snapshot};

pub fn select(slot: Slot) -> Vec<Frame> {
    vec![Frame::commit(slot)]
}

/// Whole-board effect of a slot. Also selects the slot.
///
/// The effect frame names no slot. The keyboard uses the one of the properties
/// frame, so that one always comes directly before it.
pub fn lighting(settings: &Settings, slot: Slot) -> Result<Vec<Frame>, Error> {
    let lighting = settings.slot(slot).and_then(|s| s.lighting.as_ref());
    let lighting = lighting.ok_or_else(|| unknown_effect(slot))?;
    Ok(vec![
        properties(settings, slot)?,
        lighting.effect_frame(),
        Frame::commit(slot),
    ])
}

/// Colours of single keys. Also selects the slot. `with_options` sends the
/// options first, for when showing key colours has to be switched on.
pub fn key_lights(
    settings: &Settings,
    layout: Layout,
    slot: Slot,
    with_options: bool,
) -> Result<Vec<Frame>, Error> {
    let values = settings.slot(slot).cloned().unwrap_or_default();
    let lights = values.key_lights;
    let lights = lights.ok_or_else(|| unknown("The key colours", slot))?;
    let mut frames = Vec::new();
    if with_options {
        frames.push(properties(settings, slot)?.wait_until_idle());
    }
    let brightness = values.key_brightness.unwrap_or(Level::MAX);
    frames.extend(lights.frames(layout, slot, brightness)?);
    frames.push(Frame::commit(slot));
    Ok(frames)
}

/// Key assignments of a slot with the macros they use. Also selects the slot.
///
/// Macros come first: a key must never point to one that is not written yet.
pub fn keys(
    settings: &Settings,
    layout: Layout,
    firmware: Firmware,
    slot: Slot,
) -> Result<Vec<Frame>, Error> {
    if settings.slot(slot).is_none_or(|s| s.keys.is_none()) {
        return Err(unknown("The key functions", slot));
    }
    let keymap = settings.keymap(layout, firmware, slot)?;
    let mut modes = Vec::new();
    let mut used = BTreeSet::new();
    for (index, action) in settings.keys(slot) {
        if let Action::Macro(id) = action {
            modes.push((index, settings.find_macro(id)?.repeat));
            used.insert(id);
        }
    }
    let mut frames = Vec::new();
    if !modes.is_empty() {
        frames.push(modes_frame(slot, modes));
        for id in used {
            frames.push(settings.find_macro(id)?.data_frame()?);
        }
    }
    frames.push(keymap.frame(slot));
    frames.push(Frame::commit(slot));
    Ok(frames)
}

/// Options of a slot, for example the latency. The frame also carries the effect,
/// so the effect has to be known.
pub fn options(settings: &Settings, slot: Slot) -> Result<Vec<Frame>, Error> {
    Ok(vec![properties(settings, slot)?.wait_until_idle()])
}

/// Drops the whole sequence if the keyboard already holds all of it.
///
/// Every write wears the flash, but only a read-back proves what is stored. The
/// settings file does not: keys on the keyboard and other programs change values
/// too. That is why this takes a [`Snapshot`]. Effects are always written,
/// because their colour and speed cannot be read.
pub fn unless_stored(frames: Vec<Frame>, keyboard: &Snapshot) -> Vec<Frame> {
    if frames.iter().all(|frame| keyboard.holds(frame)) {
        return Vec::new();
    }
    frames
}

/// Leaves out macros and repeat modes that the keyboard already holds. They come
/// before the key map, so the rest of the sequence does not need them again.
pub fn without_stored_macros(mut frames: Vec<Frame>, keyboard: &Snapshot) -> Vec<Frame> {
    let is_macro = |frame: &Frame| {
        let command = frame.command();
        matches!(command, Command::MacroData | Command::MacroModes)
    };
    frames.retain(|frame| !(is_macro(frame) && keyboard.holds(frame)));
    frames
}

fn properties(settings: &Settings, slot: Slot) -> Result<Frame, Error> {
    let shown = settings.slot(slot).and_then(|s| s.shown());
    let shown = shown.ok_or_else(|| unknown_effect(slot))?;
    let options = settings.options(slot);
    Ok(Frame::properties(
        slot,
        shown.effect,
        shown.brightness,
        &options,
    ))
}

fn unknown(what: &str, slot: Slot) -> Error {
    Error::Unknown(format!(
        "{what} of profile {}, layer {} are not known and would be overwritten.",
        slot.profile(),
        slot.layer()
    ))
}

fn unknown_effect(slot: Slot) -> Error {
    Error::Unknown(format!(
        "The effect of profile {}, layer {} is not known and would be overwritten. \
         Set it first, for example with `light static`.",
        slot.profile(),
        slot.layer()
    ))
}

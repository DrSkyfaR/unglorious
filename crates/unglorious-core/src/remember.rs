//! Takes settings read from a keyboard over into the stored ones.

use std::collections::BTreeMap;

use gmmk_proto::{
    Action, KeyLight, KeyLights, Layout, Macro, Query, Reading, RepeatMode, Slot,
    state::{Assigned, LightState, SlotState, macro_events},
};

use crate::{LayerKeys, Settings, Shown, SlotSettings, Snapshot};

/// Replaces everything that was read. A value we cannot express becomes unknown,
/// never a guess; the returned texts say which ones.
pub fn remember(settings: &mut Settings, snapshot: &Snapshot, layout: Layout) -> Vec<String> {
    let mut notes = Vec::new();
    settings.active = Some(snapshot.active.slot);
    settings.caps_indicator = snapshot.slots.caps_indicator.known();
    if settings.caps_indicator.is_none() {
        notes.push("Caps Lock indicator: unexpected value".into());
    }
    let macros = import_macros(settings, snapshot, layout);
    for slot in Slot::all() {
        let mut problems = Vec::new();
        let values = settings.slot_mut(slot);
        match snapshot.slots.get(slot) {
            Some(state) => properties(values, state, &mut problems),
            None => {
                // Key colours and keys live elsewhere in the flash.
                *values = SlotSettings {
                    key_lights: values.key_lights.take(),
                    keys: values.keys.take(),
                    ..Default::default()
                };
                problems.push("effect and options are empty".into());
            }
        }
        if let Some(lights) = snapshot.key_lights(slot) {
            values.key_lights = key_lights(values.key_lights.as_ref(), lights, layout);
            if values.key_lights.is_none() {
                problems.push("key colours are damaged".into());
            }
        }
        if let Some(keymap) = snapshot.keymap(slot) {
            values.keys = None;
            match keys(keymap.changes(layout), &macros) {
                Ok(keys) => values.keys = Some(keys),
                Err(problem) => problems.push(problem),
            }
        }
        let place = place(slot);
        notes.extend(problems.iter().map(|problem| format!("{place}: {problem}")));
    }
    notes
}

fn place(slot: Slot) -> String {
    format!("profile {}, layer {}", slot.profile(), slot.layer())
}

fn properties(values: &mut SlotSettings, state: &SlotState, problems: &mut Vec<String>) {
    fn take<T>(name: &str, reading: Reading<T>, problems: &mut Vec<String>) -> Option<T> {
        if let Reading::Raw { raw } = reading {
            problems.push(format!("{name} has the unexpected value {raw}"));
        }
        reading.known()
    }
    let effect = take("effect", state.effect, problems);
    let brightness = take("brightness", state.brightness, problems);
    let shown = effect
        .zip(brightness)
        .map(|(effect, brightness)| Shown { effect, brightness });
    // Same effect: its colour and speed are most likely still the written ones.
    let written = values.lighting.take().zip(shown);
    values.lighting = written.and_then(|(mut lighting, shown)| {
        if lighting.brightness_level() != shown.brightness {
            lighting.brightness = shown.brightness.percent();
        }
        (lighting.effect == shown.effect).then_some(lighting)
    });
    values.shown = shown.filter(|_| values.lighting.is_none());
    values.win_lock = take("Win lock", state.win_lock, problems);
    values.key_colours = take("key colours", state.key_colours, problems);
    values.key_brightness = take("key colour brightness", state.key_brightness, problems);
    values.zones = take("light zones", state.zones, problems);
    values.latency = take("input latency", state.latency, problems);
}

/// `None` if a record is not understood.
fn key_lights(
    stored: Option<&KeyLights>,
    read: Vec<(u8, LightState)>,
    layout: Layout,
) -> Option<KeyLights> {
    let mut lights = KeyLights::default();
    for (led, state) in read {
        let LightState::Known(light) = state else {
            return None;
        };
        // The keyboard has scaled colours only. Keep colour and brightness as
        // chosen if they give the same result.
        let chosen: Option<KeyLight> = stored.and_then(|stored| stored.get(led));
        let light = chosen.filter(|c| c.looks_like(light)).unwrap_or(light);
        // Fails for positions without a light, where nothing can be lost.
        let _ = lights.set(layout, led, Some(light));
    }
    Some(lights)
}

fn keys(
    changes: Vec<(&'static gmmk_proto::Key, Assigned)>,
    macros: &BTreeMap<u8, Result<(), String>>,
) -> Result<LayerKeys, String> {
    let mut keys = LayerKeys::new();
    for (key, assigned) in changes {
        let action = match assigned {
            Assigned::Known(action) => action,
            Assigned::Raw { kind, value } => {
                return Err(format!(
                    "{} has an unknown function ({kind:02X} {value:02X}), so the keys of this \
                     layer stay unknown",
                    key.name
                ));
            }
        };
        if let Action::Macro(id) = action
            && let Some(Err(problem)) = macros.get(&id)
        {
            return Err(format!(
                "macro {id} {problem}, so the keys of this layer stay unknown"
            ));
        }
        keys.insert(key.index, action);
    }
    Ok(keys)
}

/// Stores all macros that keys use. The result says which ones did not work.
fn import_macros(
    settings: &mut Settings,
    snapshot: &Snapshot,
    layout: Layout,
) -> BTreeMap<u8, Result<(), String>> {
    let mut modes: BTreeMap<u8, Vec<Option<RepeatMode>>> = BTreeMap::new();
    for slot in Slot::all() {
        let Some((keymap, table)) = snapshot.keymap(slot).zip(snapshot.macro_modes(slot)) else {
            continue;
        };
        for (key, assigned) in keymap.changes(layout) {
            if let Assigned::Known(Action::Macro(id)) = assigned {
                let mode = table.get(key.index).and_then(RepeatMode::from_wire);
                modes.entry(id).or_default().push(mode);
            }
        }
    }
    let mut results = BTreeMap::new();
    for (id, modes) in modes {
        let result = import_macro(settings, snapshot, id, &modes);
        results.insert(id, result.map_err(str::to_owned));
    }
    results
}

fn import_macro(
    settings: &mut Settings,
    snapshot: &Snapshot,
    id: u8,
    modes: &[Option<RepeatMode>],
) -> Result<(), &'static str> {
    // The keyboard has one mode per key, we have one per macro.
    let &[Some(repeat), ref others @ ..] = modes else {
        return Err("repeats a fixed number of times");
    };
    if others.iter().any(|other| *other != Some(repeat)) {
        return Err("repeats differently on several keys");
    }
    let answer = snapshot.answer(Query::MacroData(id));
    let events = answer.and_then(|answer| macro_events(answer).ok().flatten());
    let position = settings.macros.iter().position(|m| m.id == id);
    let name = position.map_or_else(
        || format!("macro {id}"),
        |at| settings.macros[at].name.clone(),
    );
    let read = Macro {
        id,
        name,
        repeat,
        events: events.ok_or("was never written")?,
    };
    read.check()
        .map_err(|_| "has events that are not understood")?;
    match position {
        Some(at) => settings.macros[at] = read,
        None => settings.macros.push(read),
    }
    Ok(())
}

/// Names what is stored but different on the keyboard, one text per slot.
/// `read` is the result of [`remember`].
pub fn differences(stored: &Settings, read: &Settings) -> Vec<String> {
    fn differs<T: PartialEq>(stored: Option<T>, read: Option<T>) -> bool {
        stored.is_some() && stored != read
    }
    let mut found = Vec::new();
    if differs(stored.active, read.active) {
        found.push("active slot".into());
    }
    if differs(stored.caps_indicator, read.caps_indicator) {
        found.push("Caps Lock indicator".into());
    }
    if stored.macros != read.macros && !stored.macros.is_empty() {
        found.push("macros".into());
    }
    for slot in Slot::all() {
        let empty = SlotSettings::default();
        let old = stored.slot(slot).unwrap_or(&empty);
        let new = read.slot(slot).unwrap_or(&empty);
        let names: Vec<&str> = [
            ("effect or brightness", differs(old.shown(), new.shown())),
            ("Win lock", differs(old.win_lock, new.win_lock)),
            (
                "key colours on or off",
                differs(old.key_colours, new.key_colours),
            ),
            ("light zones", differs(old.zones, new.zones)),
            ("input latency", differs(old.latency, new.latency)),
            (
                "key colour brightness",
                differs(old.key_brightness, new.key_brightness),
            ),
            (
                "key colours",
                differs(old.key_lights.as_ref(), new.key_lights.as_ref()),
            ),
            ("keys", differs(old.keys.as_ref(), new.keys.as_ref())),
        ]
        .into_iter()
        .filter_map(|(name, differs)| differs.then_some(name))
        .collect();
        if !names.is_empty() {
            found.push(format!("{}: {}", place(slot), names.join(", ")));
        }
    }
    found
}

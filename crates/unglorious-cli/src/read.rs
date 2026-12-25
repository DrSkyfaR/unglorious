//! `read` and `backup`: ask the keyboard and show what it says.

use std::path::Path;

use gmmk_proto::{
    Latency, Layout, Level, ReadRequest, Reading, RepeatMode, Slot,
    reading::Query,
    state::{Assigned, LightState, MacroModes, SlotState},
};
use unglorious_core::{
    APP_NAME, Error, Scope, Settings, Snapshot, backup, differences, remember as take_over,
};

use crate::{
    commands::{Session, describe, print, with_progress},
    output::{dump, light_name, on_off, zones_text},
};

pub fn scope(all: bool) -> Scope {
    if all {
        Scope::Everything
    } else {
        Scope::Overview
    }
}

/// For --dry-run.
pub fn requests(scope: Scope) -> String {
    let mut out = String::new();
    for (position, query) in scope.queries().into_iter().enumerate() {
        out += &format!("{query:?}\n{}", dump(ReadRequest::new(query).as_bytes()));
        if position == 0 {
            out += "The others follow only if the answer to this one makes sense.\n";
        }
    }
    if scope == Scope::Everything {
        out += "Before the last one: MacroData for each macro that a key uses.\n";
    }
    out
}

fn fetch(session: &Session, scope: Scope) -> Result<Snapshot, Error> {
    let mut keyboard = session.connect()?;
    with_progress("reading", |progress| keyboard.read(scope, progress))
}

pub fn show(session: Session, scope: Scope, remember: bool) -> Result<(), Error> {
    let snapshot = fetch(&session, scope)?;
    let shown = |slot: &Slot| {
        session.args.profile.is_none_or(|p| p == slot.profile())
            && session.args.layer.is_none_or(|l| l == slot.layer())
    };
    let slots: Vec<Slot> = Slot::all().filter(shown).collect();
    let mut out = format!("{}: read from the keyboard.\n\n", session.keyboard.name);
    out += &state(&snapshot, &slots, session.layout);

    let mut updated = session.settings.clone();
    let problems = take_over(&mut updated, &snapshot, session.layout);
    let contradictions = snapshot.contradictions();
    if !contradictions.is_empty() {
        out += &contradiction_text(&contradictions);
    }
    let store = remember && contradictions.is_empty();
    out += &comparison(&session.settings, &updated, store, &problems);
    if store {
        // Nothing was changed on the keyboard, so the usual hint would be wrong.
        let stored = session.store.prepare(&updated)?.commit();
        stored.map_err(|error| match error {
            Error::NotRemembered { path, source } => Error::Storage { path, source },
            error => error,
        })?;
    }
    print(&out)?;
    if remember && !store {
        return Err(Error::Unknown(
            "nothing was stored, because the answers contradict each other".into(),
        ));
    }
    Ok(())
}

fn contradiction_text(names: &[&str]) -> String {
    format!(
        "\nThe two answers of the keyboard do not agree about the active slot: {}.\n\
         A change may not be active yet: switch the profile there and back, then read again.\n\
         If this stays, your firmware orders its data differently, and the values above are \
         wrong.\n",
        names.join(", ")
    )
}

pub fn backup(session: &Session, file: &Path) -> Result<(), Error> {
    backup::check_free(file)?;
    let snapshot = fetch(session, Scope::Backup)?;
    let document = backup::document(&snapshot, &session.keyboard.node, session.layout);
    backup::save(&document, file)?;
    let contradictions = snapshot.contradictions();
    if !contradictions.is_empty() {
        eprint!("{}", contradiction_text(&contradictions));
        eprintln!("`restore` does not accept this backup. Make another one after that.\n");
    }
    print(&format!(
        "Backup written to {}, {} answers of the keyboard.\n\
         It holds all key functions and macros, so keep it private. Colour and speed of the \
         effects are missing, the keyboard does not return them.\n",
        file.display(),
        snapshot.answers().len()
    ))
}

fn comparison(old: &Settings, new: &Settings, remember: bool, problems: &[String]) -> String {
    let list = |title: &str, lines: &[String]| {
        let lines: String = lines.iter().map(|line| format!("  {line}\n")).collect();
        format!("\n{title}\n{lines}")
    };
    let mut out = String::new();
    let different = differences(old, new);
    if !different.is_empty() {
        out += &list(
            &format!("Different from what {APP_NAME} had stored:"),
            &different,
        );
    }
    if remember {
        out += "\nThe values of the keyboard are stored now.\n";
        if !problems.is_empty() {
            out += &list("Not stored, these are unknown from now on:", problems);
        }
    } else if old != new {
        out += "\nThe stored settings were not changed. --remember takes over these values.\n";
    } else {
        out += "\nWhat was read is the same as in the stored settings.\n";
    }
    out
}

fn reading<T>(value: Reading<T>, text: impl Fn(T) -> String) -> String {
    match value {
        Reading::Known(value) => text(value),
        Reading::Raw { raw } => format!("unknown value {raw}"),
    }
}

/// Erased flash reads as 255: nothing was ever stored in this place. Firmware
/// 0007 keeps the latency elsewhere and leaves it like this.
fn latency(value: Reading<Latency>) -> String {
    match value {
        Reading::Raw { raw: 255 } => "not stored here, the firmware uses its own value".into(),
        value => reading(value, |latency| format!("{} ms", latency.millis())),
    }
}

fn switch(value: Reading<bool>) -> String {
    reading(value, |on| on_off(on).into())
}

fn percent(value: Reading<Level>) -> String {
    reading(value, |level| format!("{} %", level.percent()))
}

fn state(snapshot: &Snapshot, slots: &[Slot], layout: Layout) -> String {
    let mut out = format!(
        "active               {}\nCaps Lock indicator  {}\n",
        describe(snapshot.active.slot),
        switch(snapshot.slots.caps_indicator)
    );
    for &slot in slots {
        out += &format!("\n{}\n", describe(slot));
        match snapshot.slots.get(slot) {
            Some(values) => out += &properties(values),
            None => out += "  effect and options are empty\n",
        }
        out += &keys(snapshot, slot, layout);
        out += &key_lights(snapshot, slot, layout);
    }
    out + "\nColour and speed of the effects cannot be read.\n"
}

fn properties(values: &SlotState) -> String {
    format!(
        "  effect       {}, brightness {}\n\
         \x20 key colours  {}, brightness {}\n\
         \x20 lights       {}\n\
         \x20 latency      {}\n\
         \x20 Win lock     {}\n",
        reading(values.effect, |effect| effect.slug().into()),
        percent(values.brightness),
        switch(values.key_colours),
        percent(values.key_brightness),
        reading(values.zones, |zones| zones_text(zones).into()),
        latency(values.latency),
        switch(values.win_lock),
    )
}

fn keys(snapshot: &Snapshot, slot: Slot, layout: Layout) -> String {
    let Some(keymap) = snapshot.keymap(slot) else {
        return String::new();
    };
    let modes = snapshot.macro_modes(slot);
    let changes = keymap.changes(layout);
    let mut out = format!("  keys         {} changed\n", changes.len());
    for (key, assigned) in changes {
        let action = match assigned {
            Assigned::Known(action) => action.to_string(),
            Assigned::Raw { kind, value } => format!("unknown function {kind:02X} {value:02X}"),
        };
        let repeat = match assigned {
            Assigned::Known(gmmk_proto::Action::Macro(id)) => {
                macro_text(snapshot, id, modes.as_ref(), key.index)
            }
            _ => String::new(),
        };
        out += &format!("    {}: {action}{repeat}\n", key.name);
    }
    out
}

fn macro_text(snapshot: &Snapshot, id: u8, modes: Option<&MacroModes>, index: u8) -> String {
    let mode = modes.and_then(|modes| modes.get(index));
    let repeat = mode.map(|mode| match RepeatMode::from_wire(mode) {
        Some(RepeatMode::Once) => ", once".into(),
        Some(RepeatMode::WhileHeld) => ", while held".into(),
        Some(RepeatMode::Toggle) => ", until pressed again".into(),
        None => format!(", {mode} times"),
    });
    let answer = snapshot.answer(Query::MacroData(id));
    let events = answer.and_then(|answer| gmmk_proto::state::macro_events(answer).ok());
    let events = events.map(|events| match events {
        Some(events) => format!(", {} events", events.len()),
        None => ", never written".into(),
    });
    repeat.unwrap_or_default() + &events.unwrap_or_default()
}

fn key_lights(snapshot: &Snapshot, slot: Slot, layout: Layout) -> String {
    let Some(lights) = snapshot.key_lights(slot) else {
        return String::new();
    };
    let mut out = format!("  coloured     {}\n", lights.len());
    for (led, light) in lights {
        let text = match light {
            LightState::Known(light) if light.breathing => format!("{}, breathing", light.colour),
            LightState::Known(light) => light.colour.to_string(),
            LightState::Raw { raw } => format!("unknown record {raw:02X?}"),
        };
        out += &format!("    {}: {text}\n", light_name(layout, led));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use unglorious_core::Keyboard;

    #[test]
    fn a_read_shows_what_the_keyboard_holds() {
        let slot = Slot::new(2, 3).unwrap();
        let mut keyboard = unglorious_core::simulator::Simulator::new();
        keyboard.active = slot;
        keyboard.caps = 1;
        let stored = keyboard.slot(slot);
        stored.record = [2, 3, 7, 1, 0, 0, 10, 8, 1, 8, 0, 0, 0, 0, 0, 0];
        (stored.keymap[60], stored.keymap[180]) = (0xE3, 0x17);
        (stored.keymap[1], stored.keymap[121]) = (6, 12);
        stored.colours[1][100..105].copy_from_slice(&[0xFF, 60, 0, 0, 255]);
        let snapshot = Keyboard::new(keyboard)
            .read(Scope::Everything, |_, _| {})
            .unwrap();
        let expected = "\
active               profile 2, layer 3
Caps Lock indicator  off

profile 2, layer 3
  effect       static, brightness 40 %
  key colours  off, brightness 50 %
  lights       side lights off
  latency      8 ms
  Win lock     on
  keys         2 changed
    F1: unknown function 06 0C
    CapsLock: ctrl+shift+t
  coloured     1
    CapsLock: #0000FF

Colour and speed of the effects cannot be read.
";
        assert_eq!(state(&snapshot, &[slot], Layout::Iso), expected);
    }
}

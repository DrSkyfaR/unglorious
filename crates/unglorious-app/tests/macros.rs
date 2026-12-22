//! Macros: editing, recording, and which of it reaches the keyboard.

mod common;

use common::{Bench, editor, known_settings, slot};
use gmmk_proto::{Action, MacroEvent, RepeatMode, Slot, macros::MAX_EVENTS};
use unglorious_app::{Editor, Notice, Recorder, demo::Scenario};

const A: u8 = 0x04;
const B: u8 = 0x05;
const CAPS: u8 = 60;
const TAB: u8 = 40;

fn known_editor() -> Editor {
    let mut settings = known_settings();
    for slot in Slot::all() {
        settings.slot_mut(slot).keys.get_or_insert_default();
    }
    editor(settings)
}

fn text(editor: &Editor, id: u8) -> String {
    let events = editor.find_macro(id).unwrap().events;
    let sign = |e: &MacroEvent| format!("{}{:x}", if e.pressed { '+' } else { '-' }, e.usage);
    events.iter().map(sign).collect::<Vec<_>>().join(" ")
}

#[test]
fn events_stay_in_pairs() {
    let mut editor = known_editor();
    let id = editor.add_macro("Greeting").unwrap();
    assert_eq!(id, 1);
    editor.insert_macro_key(id, 0, A).unwrap();
    editor.insert_macro_key(id, 1, B).unwrap();
    assert_eq!(text(&editor, id), "+4 +5 -5 -4");
    // The same key inside of its own press cannot work.
    assert!(editor.insert_macro_key(id, 1, A).is_err());
    let swaps = Editor::macro_swaps(&editor.find_macro(id).unwrap());
    assert_eq!(swaps, [true, false, true, false]);
    editor.swap_macro_events(id, 0).unwrap();
    assert_eq!(text(&editor, id), "+5 +4 -5 -4");
    assert!(editor.swap_macro_events(id, 9).is_ok());
    editor.remove_macro_event(id, 2).unwrap();
    assert_eq!(text(&editor, id), "+4 -4");
    editor.undo();
    assert_eq!(text(&editor, id), "+5 +4 -5 -4");
    editor.set_macro_delay(id, 0, 0).unwrap();
    editor.set_macro_delay(id, 1, 60000).unwrap();
    let delays: Vec<u16> = editor
        .find_macro(id)
        .unwrap()
        .events
        .iter()
        .map(|e| e.delay_ms)
        .collect();
    assert_eq!(delays, [1, 0x7FFF, 50, 50]);
}

#[test]
fn the_size_is_limited() {
    let mut editor = known_editor();
    let id = editor.add_macro("Long").unwrap();
    for _ in 0..MAX_EVENTS / 2 {
        editor.insert_macro_key(id, 0, A).unwrap();
    }
    assert!(editor.insert_macro_key(id, 0, A).is_err());
    assert_eq!(editor.find_macro(id).unwrap().events.len(), 80);
    assert!(editor.insert_macro_key(id, 0, 0x68).is_err(), "F13");
}

#[test]
fn a_used_macro_cannot_be_empty() {
    let mut editor = known_editor();
    let id = editor.add_macro("M").unwrap();
    assert!(editor.bind(CAPS, Some(Action::Macro(id))).is_err());
    editor.insert_macro_key(id, 0, A).unwrap();
    editor.bind(CAPS, Some(Action::Macro(id))).unwrap();
    assert!(editor.set_macro_events(id, Vec::new()).is_err());
    assert_eq!(editor.macro_keys(id), [(slot(1, 1), CAPS)]);
    editor.delete_macro(id);
    assert!(editor.macros().is_empty());
    assert!(editor.actions().is_empty());
    editor.undo();
    assert_eq!(editor.actions(), [(CAPS, Action::Macro(id))]);
}

#[test]
fn recording() {
    let mut recorder = Recorder::default();
    assert!(recorder.key(0xE0, true, 1000));
    assert!(recorder.key(A, true, 1080));
    assert!(!recorder.key(A, true, 1500), "a repeat");
    assert!(!recorder.key(B, false, 1500), "pressed before the start");
    assert!(recorder.key(A, false, 1600));
    let real = recorder.clone().finish(None);
    let seen: Vec<_> = real.iter().map(|e| (e.usage, e.pressed)).collect();
    // Ctrl was still held at the end.
    assert_eq!(seen, [(0xE0, true), (A, true), (A, false), (0xE0, false)]);
    assert_eq!((real[0].delay_ms, real[1].delay_ms), (80, 520));
    assert!(recorder.finish(Some(20)).iter().all(|e| e.delay_ms == 20));

    let mut recorder = Recorder::default();
    let mut time = 0;
    for usage in (0x04..0x60).cycle().take(300) {
        time += 10;
        recorder.key(usage, true, time);
        // Every third key stays pressed.
        if usage % 3 > 0 {
            recorder.key(usage, false, time + 5);
        }
    }
    assert!(recorder.is_full());
    let mut editor = known_editor();
    let id = editor.add_macro("Full").unwrap();
    editor.set_macro_events(id, recorder.finish(None)).unwrap();
}

fn macros_sent(bench: &Bench) -> (usize, usize, usize) {
    let writes = bench.writes();
    let count = |command| writes.iter().filter(|c| **c == command).count();
    (count(5), count(4), count(3))
}

#[test]
fn only_played_macros_reach_the_keyboard() {
    let mut bench = Bench::ready(Scenario::Normal);
    bench.writes();
    let id = bench.editor().add_macro("Local").unwrap();
    bench.editor().insert_macro_key(id, 0, A).unwrap();
    assert!(!bench.editor().has_changes());
    bench.until("saved", |app| {
        let editor = app.editor().unwrap();
        editor.known().settings.find_macro(id).is_ok()
    });
    assert_eq!(bench.directory.settings().macros.len(), 1);

    bench.editor().bind(CAPS, Some(Action::Macro(id))).unwrap();
    bench.editor().show(slot(1, 2));
    bench.editor().bind(TAB, Some(Action::Macro(id))).unwrap();
    assert!(matches!(
        bench.write(),
        Notice::Written { verified: true, .. }
    ));
    assert_eq!(bench.keyboard.with(|s| s.macros[usize::from(id)][2]), A);
    macros_sent(&bench);

    // The events are stored once, so one of the two slots is enough.
    bench.editor().insert_macro_key(id, 0, B).unwrap();
    assert_eq!(bench.editor().changes().macros, 1);
    bench.editor().rename_macro(id, "Other name").unwrap();
    assert!(matches!(
        bench.write(),
        Notice::Written { verified: true, .. }
    ));
    assert_eq!(macros_sent(&bench), (1, 0, 1));
    assert_eq!(bench.keyboard.with(|s| s.macros[usize::from(id)][2]), B);
    assert_eq!(bench.directory.settings().macros[0].name, "Other name");
    assert!(!bench.editor().has_changes());

    // The repeat mode is stored with each key.
    let toggle = RepeatMode::Toggle;
    bench.editor().set_macro_repeat(id, toggle).unwrap();
    assert!(matches!(
        bench.write(),
        Notice::Written { verified: true, .. }
    ));
    assert_eq!(macros_sent(&bench), (0, 2, 2));

    // A new name alone needs no write.
    bench.editor().rename_macro(id, "Third").unwrap();
    assert!(!bench.editor().has_changes());
    bench.until("saved", |app| {
        let editor = app.editor().unwrap();
        editor.known().settings.find_macro(id).unwrap().name == "Third"
    });

    bench.editor().delete_macro(id);
    assert!(matches!(
        bench.write(),
        Notice::Written { verified: true, .. }
    ));
    bench.until("deleted", |app| {
        app.editor().unwrap().known().settings.macros.is_empty()
    });
    assert!(bench.directory.settings().macros.is_empty());
}

#[test]
fn unknown_keys_could_play_unknown_macros() {
    let mut editor = editor(known_settings());
    assert_eq!(editor.add_macro("M").unwrap(), 128);
}

#[test]
fn discarding_keeps_macros_that_stay_here() {
    let mut editor = known_editor();
    let local = editor.add_macro("Mine").unwrap();
    editor.set_brightness(10);
    editor.discard_all();
    assert!(!editor.has_changes());
    assert!(editor.find_macro(local).is_some());
}

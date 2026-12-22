//! The settings file: late answers, failed saves and a second window.

mod common;

use common::{Bench, Directory, slot, start, timing};
use gmmk_proto::{Action, MacroEvent};
use unglorious_app::{
    App, Editor, Failure, Notice, State,
    demo::{DemoKeyboard, Scenario},
};

const A: u8 = 0x04;
const B: u8 = 0x05;
const CAPS: u8 = 60;

fn tap(usage: u8) -> Vec<MacroEvent> {
    let event = |pressed| MacroEvent {
        usage,
        pressed,
        delay_ms: 10,
    };
    vec![event(true), event(false)]
}

/// Adds a macro and puts it on a key.
fn play(editor: &mut Editor, name: &str, usage: u8, key: u8) -> u8 {
    let id = editor.add_macro(name).unwrap();
    editor.set_macro_events(id, tap(usage)).unwrap();
    editor.bind(key, Some(Action::Macro(id))).unwrap();
    id
}

fn verified(notice: &Notice) -> bool {
    matches!(notice, Notice::Written { verified: true, .. })
}

#[test]
fn undo_wins_over_a_save_on_its_way() {
    let mut bench = Bench::ready(Scenario::Normal);
    let id = bench.editor().add_macro("Precious").unwrap();
    bench.editor().set_macro_events(id, tap(A)).unwrap();
    bench.editor().rename_profile(1, "Work").unwrap();
    bench.idle();
    assert_eq!(bench.directory.settings().macros.len(), 1);

    let lock = bench.directory.store();
    bench.editor().delete_macro(id);
    bench.editor().rename_profile(1, "Oops").unwrap();
    bench.app.poll();
    assert!(bench.editor().undo() && bench.editor().undo());
    bench.app.poll();
    drop(lock);
    bench.idle();
    assert_eq!(bench.editor().find_macro(id).unwrap().name, "Precious");
    assert_eq!(bench.editor().profile_name(1), "Work");
    let saved = bench.directory.settings();
    assert_eq!(saved.macros[0].events, tap(A));
    assert_eq!(saved.profile_names[&1], "Work");
}

#[test]
fn undo_wins_also_when_the_app_is_closed_at_once() {
    let mut bench = Bench::ready(Scenario::Normal);
    let id = play(bench.editor(), "Played", A, CAPS);
    assert!(verified(&bench.write()));
    let lock = bench.directory.store();
    bench.editor().rename_macro(id, "Oops").unwrap();
    bench.app.poll();
    assert!(bench.editor().undo());
    let Bench { app, directory, .. } = bench;
    drop(lock);
    drop(app);
    assert_eq!(directory.settings().macros[0].name, "Played");
}

#[test]
fn a_name_that_could_not_be_saved_is_tried_again() {
    let mut bench = Bench::ready(Scenario::Normal);
    let lock = bench.directory.store();
    bench.editor().rename_profile(2, "Games").unwrap();
    let mut notices = Vec::new();
    while notices.is_empty() {
        notices = bench.idle();
    }
    assert_eq!(notices, [Notice::LocalNotSaved(Failure::Busy)]);
    assert!(bench.app.has_unsaved());
    // It is not repeated for ever.
    std::thread::sleep(timing().lock);
    assert_eq!(bench.idle(), []);
    drop(lock);
    bench.editor().set_brightness(20);
    assert!(verified(&bench.write()));
    bench.idle();
    assert!(!bench.app.has_unsaved());
    assert_eq!(bench.directory.settings().profile_names[&2], "Games");
}

#[test]
fn closing_tries_once_more_to_save_names() {
    let mut bench = Bench::ready(Scenario::Normal);
    let lock = bench.directory.store();
    bench.editor().rename_profile(2, "Games").unwrap();
    while !bench.app.has_unsaved() {
        bench.idle();
    }
    drop(lock);
    let Bench { app, directory, .. } = bench;
    drop(app);
    assert_eq!(directory.settings().profile_names[&2], "Games");
}

fn second_window(bench: &Bench) -> App {
    let host = Box::new(bench.keyboard.host());
    let mut second = start(host, &bench.directory, timing());
    while second.status().state != State::Ready {
        second.poll();
    }
    second
}

#[test]
fn two_windows_never_share_a_number_on_the_keyboard() {
    let mut first = Bench::ready(Scenario::Normal);
    let mut second = second_window(&first);
    let id = play(first.editor(), "First window", A, CAPS);
    assert!(verified(&first.write()));

    let editor = second.editor_mut().unwrap();
    assert_eq!(play(editor, "Second window", B, 0), id, "it cannot know");
    second.write().unwrap();
    let mut notices = Vec::new();
    while second.is_writing() {
        notices.extend(second.poll());
    }
    assert!(verified(&notices[0]), "{notices:?}");
    let (caps, other) = first.keyboard.with(|s| {
        let keymap = &s.slot(slot(1, 1)).keymap;
        assert_eq!((keymap[60], keymap[0]), (5, 5));
        (keymap[180], keymap[120])
    });
    assert_eq!(caps, id);
    assert_ne!(other, id);
    let played = |id: u8| first.keyboard.with(|s| s.macros[usize::from(id)][2]);
    assert_eq!((played(caps), played(other)), (A, B));
    // Undo still means the same macro.
    let editor = second.editor_mut().unwrap();
    assert_eq!(editor.find_macro(other).unwrap().name, "Second window");
    assert!(editor.undo() && editor.undo() && editor.undo());
    assert!(editor.find_macro(other).is_none());
    assert!(editor.find_macro(id).is_some());
}

#[test]
fn two_windows_never_share_a_number_in_the_file() {
    let mut first = Bench::ready(Scenario::Normal);
    let mut second = second_window(&first);
    first.editor().add_macro("First window").unwrap();
    first.idle();
    let editor = second.editor_mut().unwrap();
    let id = editor.add_macro("Second window").unwrap();
    while second.editor().unwrap().find_macro(id).is_some() {
        second.poll();
        std::thread::yield_now();
    }
    // Its own later changes are no conflict.
    let id = second.editor().unwrap().macros()[0].id;
    let editor = second.editor_mut().unwrap();
    editor.set_macro_events(id, tap(B)).unwrap();
    drop(second);
    let saved = first.directory.settings().macros;
    let names: Vec<_> = saved
        .iter()
        .map(|m| (m.name.as_str(), m.events.len()))
        .collect();
    assert_eq!(names, [("First window", 0), ("Second window", 2)]);
}

#[test]
fn a_second_save_that_fails_does_not_damage_the_first() {
    let mut bench = Bench::ready(Scenario::Normal);
    // Third file of this write: planned settings, note, what was read back.
    let blocked = bench.directory.0.join("320f-5046.2.tmp");
    std::fs::create_dir(&blocked).unwrap();
    bench.editor().set_brightness(20);
    assert!(verified(&bench.write()));
    let saved = bench.directory.settings();
    let lighting = saved.slot(slot(1, 1)).unwrap().lighting.clone();
    assert_eq!(lighting.unwrap().brightness, 20);
}

/// The vendor program gave a key of profile 2 a macro that runs three times.
fn foreign_macro() -> DemoKeyboard {
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.0);
    keyboard.with(|s| {
        let stored = s.slot(slot(2, 1));
        (stored.keymap[0], stored.keymap[120], stored.modes[1]) = (5, 1, 3);
        s.macros[1][..6].copy_from_slice(&[0x80, 10, 0x1D, 0, 10, 0x1D]);
    });
    keyboard
}

#[test]
fn a_loaded_profile_keeps_macros_of_unknown_layers() {
    let mut bench = Bench::with(foreign_macro(), Directory::new());
    bench.until("ready", |app| app.status().state == State::Ready);
    let text = r#"{"format":"unglorious-profile","version":1,
        "layers":{"1":{"keys":{"CapsLock":"macro:1"}}},
        "macros":[{"id":1,"name":"New","repeat":"once","events":[
            {"usage":4,"pressed":true,"delay_ms":10},
            {"usage":4,"pressed":false,"delay_ms":10}]}]}"#;
    bench.app.import_profile(1, text).unwrap();
    assert!(verified(&bench.write()));
    bench.keyboard.with(|s| {
        assert_eq!(s.macros[1][..3], [0x80, 10, 0x1D]);
        let other = s.slot(slot(1, 1)).keymap[180];
        assert_ne!(other, 1);
        assert_eq!(s.macros[usize::from(other)][..3], [0x80, 10, 4]);
    });
}

#[test]
fn an_own_macro_with_a_foreign_number_is_not_written() {
    let directory = Directory::new();
    let mut settings = unglorious_core::Settings::default();
    settings.macros.push(gmmk_proto::Macro {
        id: 1,
        name: "Old".into(),
        repeat: gmmk_proto::RepeatMode::Once,
        events: tap(A),
    });
    directory.save(&settings);
    let mut bench = Bench::with(foreign_macro(), directory);
    bench.until("ready", |app| app.status().state == State::Ready);
    assert!(bench.editor().bind(CAPS, Some(Action::Macro(1))).is_err());
}

#[test]
fn a_macro_on_several_layers_is_sent_once() {
    let mut bench = Bench::ready(Scenario::Normal);
    let id = play(bench.editor(), "Everywhere", A, CAPS);
    for layer in 2..=3 {
        bench.editor().show(slot(1, layer));
        bench.editor().bind(CAPS, Some(Action::Macro(id))).unwrap();
    }
    bench.writes();
    assert!(verified(&bench.write()));
    assert_eq!(bench.writes(), [4, 5, 3, 1, 4, 3, 1, 4, 3, 1]);
}

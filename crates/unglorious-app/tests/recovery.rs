//! Interrupted writes, failed reads and answers that do not fit together.

mod common;

use common::{BLUE, Bench, Directory, ORANGE, known_settings, light, slot, start, timing};
use gmmk_proto::{Action, Effect};
use unglorious_app::{
    Change, Editor, Failure, Need, Notice, ReadBack, Source, State,
    demo::{DemoKeyboard, Scenario},
};
use unglorious_core::simulator::Kind;

const CAPS: u8 = 60;

fn escape() -> Option<Action> {
    Some("esc".parse().unwrap())
}

fn verified(notice: &Notice) -> bool {
    matches!(notice, Notice::Written { verified: true, .. })
}

fn colour(bench: &Bench) -> [u8; 3] {
    let effect = bench.keyboard.with(|s| s.slot(slot(1, 1)).effect.clone());
    effect[7..].try_into().unwrap()
}

fn caps_lock(bench: &Bench) -> u8 {
    bench.keyboard.with(|s| s.slot(slot(1, 1)).keymap[180])
}

/// The file knows an old key map without changes, the keyboard has another one.
fn old_file() -> Directory {
    let directory = Directory::new();
    directory.save(&known_settings());
    directory
}

#[test]
fn a_colour_that_arrived_is_not_forgotten_by_undo() {
    // Properties and effect arrive, the commit does not.
    let mut bench = Bench::ready(Scenario::WriteError);
    bench.editor().set_colour(BLUE).unwrap();
    assert!(matches!(bench.write(), Notice::Failed(_)));
    assert_eq!(colour(&bench), [0, 0, 255]);
    assert!(bench.editor().undo());
    let changes = bench.editor().changes();
    assert!(changes.of(slot(1, 1)).contains(&Change::Incomplete));
    bench.writes();
    assert!(verified(&bench.write()));
    assert_eq!(bench.writes(), [7, 2, 1]);
    assert_eq!(colour(&bench), [255, 128, 0]);
    assert!(!bench.editor().has_changes());
}

#[test]
fn a_colour_that_arrived_is_not_forgotten_by_a_read() {
    let mut bench = Bench::ready(Scenario::WriteError);
    bench.editor().set_colour(BLUE).unwrap();
    assert!(matches!(bench.write(), Notice::Failed(_)));
    bench.reconnect();
    bench.editor().discard_all();
    assert_eq!(bench.editor().colour().value, Some(ORANGE));
    assert!(bench.editor().has_changes(), "the keyboard is blue");
    assert!(verified(&bench.write()));
    assert_eq!(colour(&bench), [255, 128, 0]);
    assert!(!bench.editor().has_changes());
}

fn everything(editor: &mut Editor) {
    editor.set_effect(Effect::Wave1);
    editor.set_win_lock(true);
    editor.set_key_colours_shown(false);
    editor.set_caps_indicator(false);
    editor.bind(CAPS, None).unwrap();
    editor.paint(&[1], light(BLUE)).unwrap();
    // Painting has switched them on again.
    editor.set_key_colours_shown(false);
}

#[test]
fn every_interruption_can_be_repeated() {
    // Colours, keys and effect with their commits.
    for frames in 0..9 {
        for read in [false, true] {
            let mut bench = Bench::ready(Scenario::Normal);
            everything(bench.editor());
            bench.keyboard.fail_after(frames, false);
            assert!(matches!(
                bench.write(),
                Notice::Failed(Failure::Interrupted { sent, total: 9, .. }) if sent == frames
            ));
            if read {
                bench.app.read_again();
                bench.until("ready", |app| app.status().state == State::Ready);
            }
            bench.app.write().unwrap();
            let notice = bench.finish();
            assert!(verified(&notice), "{frames}: {notice:?}");
            bench.keyboard.with(|s| {
                let stored = s.slot(slot(1, 1));
                assert_eq!(stored.record[2..5], [Effect::Wave1 as u8, 1, 0]);
                assert_eq!((stored.keymap[180], stored.colours[0][9]), (0x39, 255));
                assert_eq!((s.caps, s.in_use), (1, None));
            });
            assert!(!bench.editor().has_changes());
        }
    }
}

#[test]
fn a_killed_write_is_offered_again() {
    // Unplugged first, so the first program never sees the end of its write.
    let mut bench = Bench::ready(Scenario::Normal);
    let before = bench.keyboard.with(|s| s.slot(slot(1, 1)).colours.clone());
    let editor = bench.editor();
    editor.paint(&[1], light(BLUE)).unwrap();
    editor.set_colour(BLUE).unwrap();
    // The first page is there, and the other two are erased.
    bench.keyboard.fail_after(1, true);
    assert!(matches!(bench.write(), Notice::Failed(_)));
    let Bench {
        app,
        keyboard,
        directory,
    } = bench;
    drop(app);

    keyboard.plug_in();
    let mut bench = Bench::with(keyboard, directory);
    let notices = bench.until("ready", |app| app.status().state == State::Ready);
    assert!(notices.contains(&Notice::Unfinished), "{notices:?}");
    assert_eq!(
        bench.editor().changes().of(slot(1, 1)),
        [Change::Colour, Change::KeyColours(4), Change::Incomplete]
    );
    assert!(verified(&bench.write()));
    let after = bench.keyboard.with(|s| s.slot(slot(1, 1)).colours.clone());
    assert_eq!(after[1][10..15], before[1][10..15]);
    assert_eq!(colour(&bench), [0, 0, 255]);

    // Now it is done, and the next start has nothing to say.
    let Bench {
        app,
        keyboard,
        directory,
    } = bench;
    drop(app);
    let mut bench = Bench::with(keyboard, directory);
    let notices = bench.until("ready", |app| app.status().state == State::Ready);
    assert_eq!(notices, [Notice::Loaded]);
    assert!(!bench.editor().has_changes());
}

#[test]
fn an_unfinished_write_that_nobody_wants_is_forgotten() {
    let mut bench = Bench::ready(Scenario::Normal);
    bench.editor().bind(CAPS, None).unwrap();
    bench.keyboard.fail_after(0, false);
    assert!(matches!(bench.write(), Notice::Failed(_)));
    bench.app.read_again();
    bench.until("ready", |app| app.status().state == State::Ready);
    bench.editor().discard_all();
    assert!(!bench.editor().has_changes());
    let note = bench.directory.0.join("320f-5046.unfinished.json");
    assert!(note.exists());
    let Bench { app, directory, .. } = bench;
    drop(app);
    assert!(!note.exists());
    // Nothing else is left behind either.
    let files = std::fs::read_dir(&directory.0).unwrap().flatten();
    let names: Vec<_> = files.map(|file| file.file_name()).collect();
    assert_eq!(names.len(), 2, "{names:?}");
}

#[test]
fn an_aborted_read_keeps_changes() {
    let directory = old_file();
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.02);
    keyboard.with(|s| s.slot(slot(1, 1)).record[7] = 6);
    let mut bench = Bench::with(keyboard, directory);
    bench.until("ready", |app| app.status().state == State::Ready);
    assert_eq!(bench.editor().brightness().value, Some(30));
    // Both are what the old file says.
    bench.editor().set_brightness(100);
    bench.editor().bind(CAPS, None).unwrap();
    let wanted = [Change::Brightness, Change::Keys(1)];
    assert_eq!(bench.editor().changes().of(slot(1, 1)), wanted);

    bench.keyboard.unplug();
    bench.until("gone", |app| app.status().state == State::NoDevice);
    bench.keyboard.plug_in();
    bench.until(
        "reading",
        |app| matches!(app.status().state, State::Reading(p) if p.done > 5),
    );
    bench.keyboard.unplug();
    bench.until("gone", |app| app.status().state == State::NoDevice);
    assert_eq!(bench.editor().changes().of(slot(1, 1)), wanted);
    bench.keyboard.plug_in();
    bench.until("ready", |app| app.status().state == State::Ready);
    assert_eq!(bench.editor().changes().of(slot(1, 1)), wanted);
    assert_eq!(bench.editor().brightness().value, Some(100));
}

#[test]
fn a_keyboard_that_has_answered_is_never_taken_for_old_firmware() {
    let mut bench = Bench::with(DemoKeyboard::new(Scenario::Normal, 0.0), old_file());
    bench.until("ready", |app| app.status().state == State::Ready);
    bench.editor().bind(CAPS, None).unwrap();
    bench.keyboard.with(|s| s.silent_after = s.log.len() + 6);
    bench.app.read_again();
    let failed =
        |app: &unglorious_app::App| matches!(app.status().state, State::Failed(Failure::Read(_)));
    bench.until("failed", failed);
    assert_eq!(bench.editor().changes().of(slot(1, 1)), [Change::Keys(1)]);
    bench.keyboard.with(|s| s.silent_after = usize::MAX);
    bench.app.retry().unwrap();
    bench.until("ready", |app| app.status().state == State::Ready);
    assert_eq!(bench.app.status().read_back, ReadBack::Works);
    assert!(verified(&bench.write()));
}

#[test]
fn a_disturbed_start_does_not_switch_the_check_off() {
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.0);
    keyboard.with(|s| s.kind = Kind::Refuses);
    let mut bench = Bench::with(keyboard, old_file());
    bench.until("ready", |app| app.status().state == State::Ready);
    assert!(matches!(bench.app.status().read_back, ReadBack::Missing(_)));
    let tries = bench.keyboard.with(|s| s.log.clone());
    assert_eq!(tries, [0x81, 0x81, 0x81]);

    bench.keyboard.with(|s| s.kind = Kind::Documented);
    bench.editor().bind(1, escape()).unwrap();
    assert!(verified(&bench.write()));
    assert_eq!(caps_lock(&bench), 0x29, "changed without a question");
    assert_eq!(bench.app.status().read_back, ReadBack::Works);
    assert_eq!(bench.editor().action(CAPS).source, Source::Keyboard);
}

#[test]
fn values_that_wait_for_a_commit_are_loaded_before_a_write() {
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.0);
    // Another program was killed between the properties and the commit.
    keyboard.with(|s| s.in_use = Some([2, 0, 1]));
    let mut bench = Bench::with(keyboard, old_file());
    bench.until("ready", |app| app.status().state == State::Ready);
    let read_back = &bench.app.status().read_back;
    assert!(matches!(read_back, ReadBack::Contradictory(_)));
    // Reading alone writes nothing.
    assert_eq!(bench.writes(), [0u8; 0]);
    bench.editor().bind(1, escape()).unwrap();
    assert!(verified(&bench.write()));
    assert_eq!(bench.writes(), [1, 3, 1]);
    assert_eq!(caps_lock(&bench), 0x29);
}

#[test]
fn lasting_contradictions_need_an_answer() {
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.0);
    keyboard.with(|s| s.kind = Kind::OtherTable);
    let mut bench = Bench::with(keyboard, old_file());
    bench.until("ready", |app| app.status().state == State::Ready);
    bench.editor().bind(1, escape()).unwrap();
    let need = Need::ReplaceKeys(slot(1, 1));
    assert_eq!(bench.write(), Notice::Failed(Failure::Blocked(vec![need])));
    assert_eq!(bench.writes(), [1], "only loads what is stored");
    assert_eq!(bench.editor().needs(), [need]);
    assert!(bench.editor().has_saved(need));
    bench.editor().confirm(need);
    let unverified = |notice| {
        matches!(
            notice,
            Notice::Written {
                verified: false,
                ..
            }
        )
    };
    assert!(unverified(bench.write()));
    // These keys are ours now, so there is no second question.
    bench.editor().bind(2, escape()).unwrap();
    assert!(unverified(bench.write()));
    bench.editor().paint(&[1], light(BLUE)).unwrap();
    assert_eq!(bench.editor().needs().len(), 1);
}

#[test]
fn an_exchanged_keyboard_is_read_first() {
    let directory = Directory::new();
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.0);
    let mut slow = timing();
    slow.poll = std::time::Duration::from_secs(60);
    let app = start(Box::new(keyboard.host()), &directory, slow);
    let mut bench = Bench {
        app,
        keyboard,
        directory,
    };
    bench.until("ready", |app| app.status().state == State::Ready);
    bench.editor().set_win_lock(true);
    bench.keyboard.unplug();
    bench.keyboard.plug_in();
    bench.writes();
    bench.app.write().unwrap();
    let notices = bench.until("ready", |app| {
        !app.is_writing() && app.status().state == State::Ready
    });
    assert_eq!(
        notices,
        [Notice::Failed(Failure::Exchanged), Notice::Loaded]
    );
    assert_eq!(bench.writes(), [0u8; 0]);
    assert!(verified(&bench.write()));
}

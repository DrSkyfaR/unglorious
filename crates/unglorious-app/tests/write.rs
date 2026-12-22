//! Writing with its checks, and everything that can go wrong meanwhile.

mod common;

use common::{BLUE, Bench, Directory, ORANGE, light, slot};
use gmmk_proto::Action;
use unglorious_app::{
    Change, Failure, Need, Notice, ReadBack, Refused, Source, State,
    demo::{DemoKeyboard, Scenario},
};

const CAPS: u8 = 60;

fn escape() -> Option<Action> {
    Some("esc".parse().unwrap())
}

fn verified(notice: &Notice) -> bool {
    matches!(notice, Notice::Written { verified: true, .. })
}

#[test]
fn a_write_changes_all_slots_and_is_verified() {
    let mut bench = Bench::ready(Scenario::Normal);
    bench.writes();
    let editor = bench.editor();
    editor.set_colour(BLUE).unwrap();
    editor.paint(&[1], light(ORANGE)).unwrap();
    editor.show(slot(2, 3));
    editor.bind(CAPS, escape()).unwrap();
    let notice = bench.write();
    assert!(verified(&notice), "{notice:?}");
    assert_eq!(bench.app.status().state, State::Ready);
    // Colours, effect of slot 1/1; then keys of 2/3, which is active now.
    assert_eq!(bench.writes(), [6, 6, 6, 1, 7, 2, 1, 3, 1]);
    bench.keyboard.with(|s| {
        assert_eq!(s.active, slot(2, 3));
        assert_eq!(s.slot(slot(2, 3)).keymap[180], 0x29);
        assert_eq!(s.slot(slot(1, 1)).effect[7..], [0, 0, 255]);
        assert_eq!(s.slot(slot(1, 1)).colours[0][5..10], [255, 1, 255, 128, 0]);
        // What was there before is still there.
        assert_eq!(
            s.slot(slot(1, 1)).colours[1][10..15],
            [255, 42, 30, 144, 255]
        );
    });
    let editor = bench.editor();
    assert!(!editor.has_changes() && !editor.would_switch());
    assert_eq!(editor.action(CAPS).source, Source::Keyboard);
    let saved = bench.directory.settings();
    let lighting = saved.slot(slot(1, 1)).unwrap().lighting.clone();
    assert_eq!(lighting.unwrap().colour, Some(BLUE));
    assert_eq!(saved.active, Some(slot(2, 3)));

    // Undo works after a write too, and is a new change.
    let editor = bench.editor();
    assert!(editor.undo() && editor.undo() && editor.undo());
    assert_eq!(
        editor.changes().of(slot(1, 1)),
        [Change::Colour, Change::KeyColours(1)]
    );
    assert_eq!(editor.changes().of(slot(2, 3)), [Change::Keys(1)]);
    assert!(verified(&bench.write()));
    let old = bench
        .keyboard
        .with(|s| s.slot(slot(1, 1)).effect[7..].to_vec());
    assert_eq!(old, [255, 128, 0]);
}

#[test]
fn switching_the_slot_sends_one_frame() {
    let mut bench = Bench::ready(Scenario::Normal);
    bench.writes();
    bench.editor().show(slot(3, 1));
    assert!(verified(&bench.write()));
    assert_eq!(bench.writes(), [1]);
    assert_eq!(bench.keyboard.with(|s| s.active), slot(3, 1));
    // And without any reason nothing at all.
    assert!(matches!(bench.write(), Notice::Written { .. }));
    assert_eq!(bench.writes(), [0u8; 0]);
}

#[test]
fn changes_made_elsewhere_are_not_overwritten() {
    let mut bench = Bench::ready(Scenario::Normal);
    let editor = bench.editor();
    editor.bind(CAPS, None).unwrap();
    editor.paint(&[1], light(BLUE)).unwrap();
    editor.set_win_lock(true);
    // Meanwhile somebody used Fn keys, and another program changed other keys.
    bench.keyboard.with(|s| {
        let stored = s.slot(slot(1, 1));
        stored.record[7] = 6;
        (stored.keymap[0], stored.keymap[120]) = (1, 0x2B);
        stored.colours[0][10..15].copy_from_slice(&[255, 2, 9, 9, 9]);
    });
    assert!(verified(&bench.write()));
    bench.keyboard.with(|s| {
        let stored = s.slot(slot(1, 1));
        assert_eq!((stored.record[3], stored.record[7]), (1, 6));
        assert_eq!((stored.keymap[120], stored.keymap[180]), (0x2B, 0x39));
        assert_eq!(
            stored.colours[0][5..15],
            [255, 1, 0, 0, 255, 255, 2, 9, 9, 9]
        );
    });
    assert_eq!(bench.editor().brightness().value, Some(30));
}

#[test]
fn another_program_makes_the_app_read_everything_again() {
    let mut bench = Bench::ready(Scenario::Normal);
    // The command line wrote keys of a slot that this write does not touch.
    let mut settings = bench.directory.settings();
    settings.active = Some(slot(3, 3));
    bench.directory.save(&settings);
    bench.keyboard.with(|s| {
        let keymap = &mut s.slot(slot(3, 3)).keymap;
        (keymap[0], keymap[120]) = (1, 0x2B);
    });
    bench.editor().set_brightness(10);
    assert!(verified(&bench.write()));
    let keys = bench
        .directory
        .settings()
        .slot(slot(3, 3))
        .unwrap()
        .keys
        .clone();
    assert_eq!(keys.unwrap().len(), 1);
}

#[test]
fn unknown_data_found_before_a_write_stops_it() {
    let mut bench = Bench::ready(Scenario::Normal);
    bench.editor().bind(CAPS, None).unwrap();
    // A function this program does not know was put on a key meanwhile.
    bench.keyboard.with(|s| s.slot(slot(1, 1)).keymap[0] = 6);
    bench.writes();
    let need = Need::ReplaceKeys(slot(1, 1));
    assert_eq!(bench.write(), Notice::Failed(Failure::Blocked(vec![need])));
    assert_eq!(bench.writes(), [0u8; 0]);
    assert_eq!(bench.app.write(), Err(Refused::Needs(vec![need])));
    bench.editor().confirm(need);
    assert!(verified(&bench.write()));
    assert_eq!(bench.keyboard.with(|s| s.slot(slot(1, 1)).keymap[0]), 1);
}

#[test]
fn a_pulled_cable_loses_nothing() {
    let mut bench = Bench::ready(Scenario::Normal);
    let before = bench.keyboard.with(|s| s.slot(slot(1, 1)).colours.clone());
    bench.editor().paint(&[1], light(BLUE)).unwrap();
    // The first page arrives and erases the others.
    bench.keyboard.fail_after(1, true);
    let notice = bench.write();
    let Notice::Failed(failure) = notice else {
        panic!("{notice:?}");
    };
    assert!(matches!(
        failure,
        Failure::Interrupted {
            sent: 1,
            total: 4,
            ..
        }
    ));
    assert!(failure.changed_the_keyboard());
    bench.until("gone", |app| app.status().state == State::NoDevice);
    assert!(matches!(
        bench.app.failure(),
        Some(Failure::Interrupted { .. })
    ));
    assert_eq!(bench.app.write(), Err(Refused::NotReady));
    let editor = bench.editor();
    assert!(
        editor
            .changes()
            .of(slot(1, 1))
            .contains(&Change::Incomplete)
    );
    // Changes are still possible without the cable.
    editor.set_brightness(60);

    bench.keyboard.plug_in();
    bench.until("back", |app| app.status().state == State::Ready);
    // The lost colours are changes now: 42 and 61-63.
    let changes = bench.editor().changes();
    assert_eq!(
        changes.of(slot(1, 1)),
        [Change::Brightness, Change::KeyColours(4)]
    );
    assert!(verified(&bench.write()));
    let after = bench.keyboard.with(|s| s.slot(slot(1, 1)).colours.clone());
    assert_eq!(after[0][5..10], [255, 1, 0, 0, 255]);
    let lit = |page: &[u8]| {
        let records = page.as_chunks::<5>().0.iter();
        records
            .filter(|r| r[0] == 255 && r[1] != 255)
            .copied()
            .collect::<Vec<_>>()
    };
    assert_eq!(
        (lit(&after[1]), lit(&after[2])),
        (lit(&before[1]), lit(&before[2]))
    );
    assert!(!bench.editor().has_changes());
}

#[test]
fn a_failed_write_can_be_repeated() {
    let mut bench = Bench::ready(Scenario::WriteError);
    bench.editor().set_colour(BLUE).unwrap();
    let notice = bench.write();
    assert!(matches!(
        notice,
        Notice::Failed(Failure::Interrupted {
            sent: 2,
            total: 3,
            ..
        })
    ));
    assert!(matches!(bench.app.status().state, State::Failed(_)));
    assert!(bench.editor().has_changes());
    // The file still has the old colour, so the failure is not forgotten.
    let lighting = bench
        .directory
        .settings()
        .slot(slot(1, 1))
        .unwrap()
        .lighting
        .clone();
    assert_eq!(lighting.unwrap().colour, Some(ORANGE));
    bench.app.retry().unwrap();
    assert!(verified(&bench.finish()));
    assert_eq!(bench.app.failure(), None);
    let colour = bench
        .keyboard
        .with(|s| s.slot(slot(1, 1)).effect[7..].to_vec());
    assert_eq!(colour, [0, 0, 255]);
}

#[test]
fn an_interrupted_write_is_repeated_completely_without_read_back() {
    let mut bench = Bench::ready(Scenario::NoReadBack);
    assert!(matches!(bench.app.status().read_back, ReadBack::Missing(_)));
    let editor = bench.editor();
    assert_eq!(editor.effect().source, Source::File);
    editor.set_colour(BLUE).unwrap();
    bench.keyboard.fail_after(2, false);
    assert!(matches!(bench.write(), Notice::Failed(_)));
    // Going back to the old colour is still a change: nobody knows what arrived.
    bench.writes();
    assert!(bench.editor().undo());
    assert_eq!(bench.editor().colour().value, Some(ORANGE));
    assert!(bench.editor().has_changes());
    let notice = bench.write();
    assert!(matches!(
        notice,
        Notice::Written {
            verified: false,
            ..
        }
    ));
    assert_eq!(bench.writes(), [7, 2, 1]);
    assert!(!bench.editor().has_changes());
}

#[test]
fn firmware_without_read_back_asks_before_it_replaces() {
    let mut bench = Bench::ready(Scenario::NoReadBack);
    let view = slot(1, 1);
    bench.editor().bind(CAPS, escape()).unwrap();
    let need = Need::ReplaceKeys(view);
    assert_eq!(bench.app.write(), Err(Refused::Needs(vec![need])));
    bench.editor().confirm(need);
    assert!(matches!(
        bench.write(),
        Notice::Written {
            verified: false,
            ..
        }
    ));
    // Now the file knows them.
    bench.editor().bind(0, escape()).unwrap();
    bench.editor().bind(1, escape()).unwrap();
    assert_eq!(bench.editor().needs(), []);
    assert!(matches!(bench.write(), Notice::Written { .. }));
    assert_eq!(
        bench
            .directory
            .settings()
            .slot(view)
            .unwrap()
            .keys
            .as_ref()
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn wrong_values_after_a_write_are_noticed() {
    // Its version promises something that this keyboard does not do.
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.0).with_new_firmware();
    keyboard.with(|s| s.keeps_zones_and_latency = true);
    let mut bench = Bench::with(keyboard, Directory::new());
    bench.until("ready", |app| app.status().state == State::Ready);
    bench.editor().set_latency(2).unwrap();
    let notice = bench.write();
    assert!(
        matches!(&notice, Notice::Failed(Failure::NotStored(t)) if t.len() == 1),
        "{notice:?}"
    );
    assert_eq!(bench.editor().changes().of(slot(1, 1)), [Change::Latency]);
}

#[test]
fn changes_during_a_write_are_kept() {
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.05);
    let mut bench = Bench::with(keyboard, Directory::new());
    bench.until("ready", |app| app.status().state == State::Ready);
    bench.editor().set_brightness(20);
    bench.editor().set_win_lock(true);
    bench.app.write().unwrap();
    assert_eq!(bench.app.write(), Err(Refused::NotReady));
    // One change is taken back and one is new.
    assert!(bench.editor().undo());
    bench.editor().paint(&[1], light(BLUE)).unwrap();
    assert!(verified(&bench.finish()));
    let editor = bench.editor();
    assert_eq!(editor.win_lock().value, Some(false));
    assert_eq!(
        editor.changes().of(slot(1, 1)),
        [Change::KeyColours(1), Change::WinLock]
    );
}

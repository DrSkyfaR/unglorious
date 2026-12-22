//! Coming, going and reading: app, thread, simulated keyboard and file.

mod common;

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use common::{BLUE, Bench, Directory, ORANGE, light, slot};
use gmmk_proto::{Action, Effect};
use unglorious_app::{
    App, Failure, Need, Notice, Phase, ReadBack, Refused, Source, State,
    demo::{DemoKeyboard, Scenario},
    device::{Setup, SystemHost, UnsupportedReason},
};
use unglorious_core::simulator::Kind;

const CAPS: u8 = 60;

fn escape() -> Option<Action> {
    Some("esc".parse().unwrap())
}

fn verified(notice: &Notice) -> bool {
    matches!(notice, Notice::Written { verified: true, .. })
}

#[test]
fn everything_is_read_on_connection() {
    let mut bench = Bench::ready(Scenario::Normal);
    assert_eq!(bench.app.status().read_back, ReadBack::Works);
    let log = bench.keyboard.with(|s| s.log.clone());
    assert_eq!(log[..2], [0x81, 0x87]);
    assert_eq!(bench.writes(), [0u8; 0]);
    // Reading alone does not change the file.
    assert!(bench.directory.settings().slot(slot(1, 2)).is_none());

    let editor = bench.editor();
    assert_eq!(editor.effect().source, Source::Keyboard);
    // The keyboard does not tell the colour, but our file does.
    assert_eq!(editor.colour().value, Some(ORANGE));
    assert_eq!(editor.colour().source, Source::File);
    assert_eq!(editor.action(CAPS).value, Some(escape()));
    assert_eq!(editor.action(CAPS).source, Source::Keyboard);
    assert_eq!(editor.latency().source, Source::Unknown);
    editor.show(slot(1, 2));
    assert_eq!(editor.effect().value, Some(Effect::Wave1));
    assert_eq!(editor.speed().source, Source::Unknown);
    // Nothing has to be confirmed after a complete read.
    editor.paint(&[1], light(BLUE)).unwrap();
    editor.bind(CAPS, None).unwrap();
    assert_eq!(editor.needs(), []);
}

#[test]
fn answers_that_contradict_each_other_are_not_used() {
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.0);
    keyboard.with(|s| s.kind = Kind::OtherTable);
    let mut bench = Bench::with(keyboard, Directory::new());
    bench.until("ready", |app| app.status().state == State::Ready);
    let status = bench.app.status();
    assert!(matches!(status.read_back, ReadBack::Contradictory(_)));
    assert_eq!(bench.editor().effect().source, Source::Unknown);
}

#[test]
fn special_situations_have_their_own_state() {
    let state = |scenario, done: fn(&State) -> bool| {
        let mut bench = Bench::new(scenario);
        bench.until("settled", |app| done(&app.status().state));
        assert_eq!(bench.app.write(), Err(Refused::NotReady));
        assert_eq!(bench.keyboard.with(|s| s.log.len()), 0, "{scenario:?}");
        bench
    };
    state(Scenario::NoDevice, |s| *s == State::NoDevice);
    state(Scenario::Bootloader, |s| *s == State::Bootloader);
    state(Scenario::Twins, |s| *s == State::Twins);
    let unknown = state(Scenario::UnknownModel, |s| {
        matches!(s, State::Unsupported(_))
    });
    let State::Unsupported(device) = &unknown.app.status().state else {
        unreachable!()
    };
    assert_eq!(device.reason, UnsupportedReason::UnknownModel);
    assert_eq!(device.product_id, 0x50A1);

    let mut denied = state(Scenario::NoPermission, |s| *s == State::NoPermission);
    denied.keyboard.allow_access();
    denied.until("ready", |app| app.status().state == State::Ready);
}

#[test]
fn an_empty_keyboard_can_be_filled() {
    let mut bench = Bench::ready(Scenario::Empty);
    let editor = bench.editor();
    editor.show(slot(2, 2));
    assert_eq!(editor.effect().value, None);
    editor.set_win_lock(true);
    assert_eq!(
        bench.app.write(),
        Err(Refused::Needs(vec![Need::ChooseEffect(slot(2, 2))]))
    );
    bench.editor().set_effect(Effect::Rainbow);
    assert!(verified(&bench.write()));
    assert_eq!(bench.editor().effect().source, Source::Keyboard);
}

#[test]
fn a_keyboard_can_come_and_go() {
    let mut bench = Bench::new(Scenario::NoDevice);
    bench.until("nothing", |app| app.status().state == State::NoDevice);
    // The file from last time is enough to go on working.
    bench.editor().set_brightness(35);
    let keyboard = DemoKeyboard::new(Scenario::Normal, 0.0);
    let mut bench = Bench::with(keyboard, Directory::new());
    assert!(bench.app.editor().is_none());
    bench.until("ready", |app| app.status().state == State::Ready);
    bench.editor().set_brightness(35);
    let reads = bench.keyboard.with(|s| s.log.len());
    bench.keyboard.unplug();
    bench.until("gone", |app| app.status().state == State::NoDevice);
    assert_eq!(bench.editor().brightness().value, Some(35));
    bench.keyboard.plug_in();
    bench.until("ready", |app| app.status().state == State::Ready);
    assert_eq!(bench.keyboard.with(|s| s.log.len()), 2 * reads);
    assert_eq!(bench.editor().brightness().value, Some(35));
    assert!(verified(&bench.write()));
}

#[test]
fn the_app_waits_for_another_program_but_not_forever() {
    let mut bench = Bench::ready(Scenario::Normal);
    bench.writes();
    let store = bench.directory.store();
    bench.editor().set_brightness(20);
    assert_eq!(bench.write(), Notice::Failed(Failure::Busy));
    assert_eq!(bench.writes(), [0u8; 0]);
    bench.app.retry().unwrap();
    std::thread::sleep(Duration::from_millis(30));
    drop(store);
    assert!(verified(&bench.finish()));
    // The app gives the lock back after each job.
    drop(bench.directory.store());
}

#[test]
fn closing_waits_for_the_write() {
    let mut bench = Bench::ready(Scenario::Normal);
    bench.editor().set_brightness(20);
    bench.editor().rename_profile(3, "Last words").unwrap();
    bench.app.write().unwrap();
    let Bench {
        app,
        keyboard,
        directory,
    } = bench;
    drop(app);
    assert_eq!(keyboard.with(|s| s.slot(slot(1, 1)).record[7]), 4);
    let saved = directory.settings();
    assert_eq!(
        saved
            .slot(slot(1, 1))
            .unwrap()
            .lighting
            .as_ref()
            .unwrap()
            .brightness,
        20
    );
    assert_eq!(saved.profile_names[&3], "Last words");
}

#[test]
fn closing_does_not_wait_for_a_read() {
    let directory = Directory::new();
    let keyboard = DemoKeyboard::new(Scenario::Normal, 1.0);
    let mut bench = Bench::with(keyboard, directory);
    bench.until("reading", |app| {
        matches!(app.status().state, State::Reading(p) if p.phase == Phase::Reading && p.done > 1)
    });
    let start = Instant::now();
    drop(bench);
    assert!(start.elapsed() < Duration::from_millis(800));
}

#[test]
fn names_are_saved_at_once() {
    let mut bench = Bench::ready(Scenario::Normal);
    bench.writes();
    bench.editor().rename_profile(2, "Games").unwrap();
    let is_saved = |app: &App| app.editor().unwrap().known().settings.profile_names.len() == 1;
    bench.until("saved", is_saved);
    assert_eq!(bench.directory.settings().profile_names[&2], "Games");
    assert!(bench.editor().undo());
    bench.until("removed", |app| !is_saved(app));
    assert!(bench.directory.settings().profile_names.is_empty());
    // Our own change to the file does not cost a complete read.
    bench.keyboard.with(|s| s.log.clear());
    bench.editor().set_brightness(20);
    assert!(verified(&bench.write()));
    assert!(bench.keyboard.with(|s| s.log.len()) < 25);
}

#[test]
fn the_interface_is_woken_up() {
    let count = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&count);
    let notify = move || {
        counter.fetch_add(1, Ordering::Relaxed);
    };
    let (mut app, _keyboard) = App::demo(Scenario::NoDevice, notify).unwrap();
    assert!(app.is_demo());
    let end = Instant::now() + Duration::from_secs(5);
    while app.status().state != State::NoDevice && Instant::now() < end {
        app.poll();
    }
    assert!(count.load(Ordering::Relaxed) > 0);
}

#[test]
fn a_system_without_keyboards_is_no_error() {
    let directory = Directory::new();
    let setup = Setup {
        host: Box::new(SystemHost::new(directory.0.join("nothing"))),
        directory: directory.0.clone(),
        timing: common::timing(),
    };
    let system = unglorious_core::report::System {
        root: directory.0.clone(),
        settings: None,
        desktop: None,
        session: None,
    };
    let mut app = App::with(setup, system, || {}).unwrap();
    let end = Instant::now() + Duration::from_secs(5);
    while app.status().state != State::NoDevice && Instant::now() < end {
        app.poll();
    }
    assert_eq!(app.status().state, State::NoDevice);
    assert_eq!(app.status().keyboard, None);
    assert!(app.editor().is_none() && app.export_profile(1).is_err());
}

#[test]
fn a_damaged_file_is_not_replaced() {
    let directory = Directory::new();
    let path = directory.0.join("320f-5046.json");
    std::fs::write(&path, "{ oops").unwrap();
    let mut bench = Bench::with(DemoKeyboard::new(Scenario::Normal, 0.0), directory);
    let failed = |app: &App| matches!(app.status().state, State::Failed(Failure::File { .. }));
    let notices = bench.until("failed", failed);
    assert!(matches!(
        notices[..],
        [Notice::Failed(Failure::File { .. })]
    ));
    assert!(bench.app.editor().is_none());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ oops");
    // Repaired by hand, the next try works.
    std::fs::write(&path, "{}").unwrap();
    bench.app.retry().unwrap();
    bench.until("ready", |app| app.status().state == State::Ready);
}

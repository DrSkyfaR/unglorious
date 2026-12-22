//! Profiles as files, the report and the lists.

mod common;

use std::{fs, os::unix::fs::PermissionsExt};

use common::{BLUE, Bench, Directory, known_settings, light, slot};
use gmmk_proto::{Effect, Firmware, Macro, MacroEvent, RepeatMode};
use serde_json::{Value, json};
use unglorious_app::{
    App, Change, ExchangeError, Imported, Notice, Source, State,
    catalog::{Letters, action_name, actions, effects},
    demo::{DemoKeyboard, Scenario},
};
use unglorious_core::report::Request;

const CAPS: u8 = 60;

fn sample_macro(id: u8, usage: u8) -> Macro {
    let event = |pressed| MacroEvent {
        usage,
        pressed,
        delay_ms: 10,
    };
    Macro {
        id,
        name: format!("macro {id}"),
        repeat: RepeatMode::Once,
        events: vec![event(true), event(false)],
    }
}

fn rich() -> Bench {
    let directory = Directory::new();
    let mut settings = known_settings();
    settings.macros.push(sample_macro(3, 4));
    directory.save(&settings);
    let mut bench = Bench::with(DemoKeyboard::new(Scenario::Normal, 0.0), directory);
    bench.until("ready", |app| app.status().state == State::Ready);
    let editor = bench.editor();
    editor.rename_profile(1, "Work").unwrap();
    editor.paint(&[1, 15], light(BLUE)).unwrap();
    editor.bind(CAPS, Some("macro:3".parse().unwrap())).unwrap();
    editor.show(slot(1, 3));
    editor.set_effect(Effect::Heartbeat);
    editor.bind(0, Some("ctrl+c".parse().unwrap())).unwrap();
    editor.show(slot(1, 1));
    bench
}

fn document(app: &App) -> Value {
    serde_json::from_str(&app.export_profile(1).unwrap()).unwrap()
}

#[test]
fn a_profile_moves_to_another_place() {
    let mut bench = rich();
    let text = bench.app.export_profile(1).unwrap();
    let left_out = bench.app.import_profile(3, &text).unwrap();
    assert_eq!(left_out, Imported::default());
    let editor = bench.editor();
    assert_eq!(editor.profile_name(3), "Work");
    editor.show(slot(3, 1));
    assert_eq!(editor.light(15).value, Some(light(BLUE)));
    assert_eq!(
        editor.action(CAPS).value,
        Some(Some("macro:3".parse().unwrap()))
    );
    editor.show(slot(3, 3));
    assert_eq!(editor.effect().value, Some(Effect::Heartbeat));
    assert_eq!(editor.needs(), []);

    // What comes back is the same, except for the number of the profile.
    let again = bench.app.export_profile(3).unwrap();
    assert_eq!(again, text);
    assert!(matches!(
        bench.write(),
        Notice::Written { verified: true, .. }
    ));
    assert_eq!(bench.app.export_profile(3).unwrap(), text);
    assert_eq!(bench.keyboard.with(|s| s.macros[3][2]), 4);
}

#[test]
fn an_import_is_one_step() {
    let mut bench = rich();
    let text = bench.app.export_profile(1).unwrap();
    let before = bench.editor().changes();
    bench.app.import_profile(2, &text).unwrap();
    assert_ne!(bench.editor().changes(), before);
    assert!(bench.editor().undo());
    assert_eq!(bench.editor().changes(), before);
    assert_eq!(bench.editor().profile_name(2), "");
}

#[test]
fn unknown_values_are_left_out_and_change_nothing() {
    let mut bench = rich();
    let mut file = document(&bench.app);
    let layer = &file["layers"]["2"];
    assert_eq!(layer["effect"], "wave-1");
    assert!(layer.get("speed").is_none() && layer.get("latency").is_none());
    file["layers"] = json!({ "2": { "brightness": 50 } });
    let before = bench.editor().changes();
    bench.app.import_profile(1, &file.to_string()).unwrap();
    let after = bench.editor().changes();
    assert_eq!(after.of(slot(1, 1)), before.of(slot(1, 1)));
    assert_eq!(after.of(slot(1, 2)), [Change::Brightness]);
}

#[test]
fn macros_never_replace_others() {
    let mut bench = rich();
    let mut file = document(&bench.app);
    // The same number, but another content.
    file["macros"][0]["events"][0]["usage"] = json!(5);
    file["macros"][0]["events"][1]["usage"] = json!(5);
    bench.app.import_profile(2, &file.to_string()).unwrap();
    let editor = bench.editor();
    editor.show(slot(2, 1));
    let new = editor.action(CAPS).value.flatten().unwrap();
    assert_eq!(new.to_string(), "macro:1");
    assert_eq!(editor.find_macro(1).unwrap().events[0].usage, 5);
    assert_eq!(editor.find_macro(3).unwrap().events[0].usage, 4);
    assert!(matches!(
        bench.write(),
        Notice::Written { verified: true, .. }
    ));
    let stored = bench.keyboard.with(|s| (s.macros[1][2], s.macros[3][2]));
    assert_eq!(stored, (5, 4));
    assert_eq!(bench.directory.settings().macros.len(), 2);
}

#[test]
fn bad_files_change_nothing() {
    let mut bench = rich();
    let good = document(&bench.app);
    let before = bench.editor().changes();
    let mut refused = |change: &dyn Fn(&mut Value)| {
        let mut bad = good.clone();
        change(&mut bad);
        bench.app.import_profile(2, &bad.to_string()).unwrap_err()
    };
    let error = refused(&|f| f["version"] = json!(2));
    assert!(matches!(error, ExchangeError::TooNew(2)));
    for change in [
        (&|f: &mut Value| f["version"] = json!(0)) as &dyn Fn(&mut Value),
        &|f| f["format"] = json!("unglorious-backup"),
        &|f| f["surprise"] = json!(1),
        &|f| f["layers"]["1"]["speeed"] = json!(1),
        &|f| f["layers"]["1"]["effect"] = json!("disco"),
        &|f| f["layers"]["1"]["colour"] = json!("#12345"),
        &|f| f["layers"]["1"]["latency"] = json!(1),
        &|f| *f = json!([]),
    ] {
        assert!(matches!(refused(change), ExchangeError::NotAProfile(_)));
    }
    for change in [
        (&|f: &mut Value| f["layers"]["4"] = json!({})) as &dyn Fn(&mut Value),
        &|f| f["name"] = json!("a\u{7}"),
        &|f| f["layers"]["1"]["brightness"] = json!(101),
        &|f| f["layers"]["1"]["speed"] = json!(200),
        &|f| f["layers"]["1"]["key_colours"]["F1"]["brightness"] = json!(101),
        &|f| {
            f["layers"]["1"]["key_colours"]["Side17"] =
                json!({"colour": "#000000", "brightness": 1})
        },
        &|f| f["layers"]["1"]["keys"]["KeyÄ"] = json!("a"),
        &|f| f["layers"]["1"]["keys"]["Fn"] = json!("a"),
        &|f| f["layers"]["1"]["keys"]["KeyA"] = json!("ctrl+numpad1"),
        &|f| f["layers"]["1"]["keys"]["KeyA"] = json!("macro:9"),
        &|f| f["macros"][0]["events"][1]["pressed"] = json!(true),
        &|f| {
            let first = f["macros"][0].clone();
            f["macros"].as_array_mut().unwrap().push(first);
        },
    ] {
        let error = refused(change);
        assert!(matches!(error, ExchangeError::Invalid(_)), "{error}");
        assert!(!error.to_string().contains('\u{7}'));
    }
    assert_eq!(bench.editor().changes(), before);
    assert!(bench.app.import_profile(4, &good.to_string()).is_err());
}

#[test]
fn keys_of_the_other_layout_are_skipped() {
    let mut bench = rich();
    let mut file = document(&bench.app);
    file["layers"]["1"]["keys"]["Backslash"] = json!("a");
    file["layers"]["1"]["latency"] = json!(2);
    file["layers"]["1"]["zones"] = json!("keys-only");
    let left_out = bench.app.import_profile(1, &file.to_string()).unwrap();
    assert_eq!(left_out.missing_keys, ["Backslash"]);
    assert!(left_out.latency && left_out.zones);
}

#[test]
fn files_are_private_and_replaced_in_one_step() {
    let mut bench = rich();
    let path = bench.directory.0.join("mine.json");
    fs::write(&path, "old").unwrap();
    bench.app.save_profile(1, &path).unwrap();
    let mode = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    bench.app.open_profile(2, &path).unwrap();
    let names = fs::read_dir(&bench.directory.0).unwrap().flatten();
    assert!(
        !names
            .map(|e| e.file_name())
            .any(|n| n.to_string_lossy().contains("mine.json."))
    );

    let error = |result: Result<_, ExchangeError>| result.map(|_: Imported| ()).unwrap_err();
    let directory = bench.directory.0.clone();
    assert!(matches!(
        error(bench.app.open_profile(2, &directory.join("none"))),
        ExchangeError::File(_)
    ));
    assert!(matches!(
        error(bench.app.open_profile(2, "/dev/zero".as_ref())),
        ExchangeError::File(_)
    ));
    fs::write(&path, vec![b' '; (1 << 20) + 1]).unwrap();
    assert!(matches!(
        error(bench.app.open_profile(2, &path)),
        ExchangeError::NotAProfile(_)
    ));
    assert!(bench.app.save_profile(1, &directory).is_err());
}

#[test]
fn the_demo_reports_its_own_keyboard_and_cleans_up() {
    let (mut app, _keyboard) = App::demo(Scenario::Normal, || {}).unwrap();
    let request = Request {
        note: Some("only a test".into()),
        ..Request::default()
    };
    let report = app.report(&request).unwrap();
    assert_eq!((report.devices, report.others.len()), (1, 0));
    for part in [
        "320F:5046",
        "only a test",
        "distribution  demo 1",
        "access ok",
    ] {
        assert!(report.text.contains(part), "{part}\n{}", report.text);
    }
    let directory = Directory::new();
    let path = directory.0.join("report.txt");
    app.save_report(&report.text, &path).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), report.text);
    app.poll();
    let names = app.editor().unwrap();
    assert_eq!(names.profile_name(1), "Everyday");
    assert_eq!(names.effect().source, Source::File);

    let left = || {
        let base = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
        let base = base
            .filter(|p| p.is_dir())
            .unwrap_or_else(std::env::temp_dir);
        let prefix = format!("unglorious-demo-{}-", std::process::id());
        let names = fs::read_dir(base).unwrap().flatten().map(|e| e.file_name());
        names
            .filter(|n| n.to_string_lossy().starts_with(&prefix))
            .count()
    };
    assert_eq!(left(), 1);
    drop(app);
    assert_eq!(left(), 0);
}

#[test]
fn scenarios_have_names() {
    for (name, scenario) in Scenario::ALL {
        assert_eq!(name.parse(), Ok(scenario));
        assert_eq!(scenario.name(), name);
    }
    assert!(
        "other"
            .parse::<Scenario>()
            .unwrap_err()
            .contains("no-read-back")
    );
}

#[test]
fn lists_are_complete() {
    let effects = effects(Firmware::new(0x5046, Some(7)));
    assert_eq!(effects.len(), Effect::ALL.len());
    assert!(
        Effect::ALL
            .iter()
            .all(|e| effects.iter().any(|entry| entry.effect == *e))
    );
    for letters in [Letters::Qwerty, Letters::Qwertz, Letters::Azerty] {
        let actions = actions(letters);
        let named = gmmk_proto::Action::named();
        for id in named {
            assert!(
                actions.iter().any(|entry| entry.action.to_string() == id),
                "{id}"
            );
        }
        for (position, entry) in actions.iter().enumerate() {
            let twin = |other: &&unglorious_app::catalog::ActionEntry| other.name == entry.name;
            assert_eq!(actions[..position].iter().find(twin), None);
        }
    }
    // The key that types Z on a German keyboard is Y for the computer.
    let undo = |letters| {
        let found = actions(letters)
            .into_iter()
            .find(|entry| entry.name == "Undo");
        found.unwrap().action.to_string()
    };
    assert_eq!(undo(Letters::Qwerty), "ctrl+z");
    assert_eq!(undo(Letters::Qwertz), "ctrl+y");
    let name = |id: &str| action_name(id.parse().unwrap(), Letters::Qwertz);
    assert_eq!(name("ctrl+shift+y"), "Ctrl+Shift+Z");
    assert_eq!(name("numpad7"), "Numpad 7");
    assert_eq!(name("usage:68"), "F13");
    assert_eq!(name("f5"), "F5");
    assert_eq!(name("esc"), "Escape");
}

#[test]
fn names_of_strangers_do_not_fill_messages() {
    let mut bench = rich();
    let long = "<img src='http://example.org/'>".repeat(500);
    let wrong = [
        format!(r#""macros":[{{"id":1,"name":"{long}","events":[]}}]"#),
        format!(r#""{long}":1"#),
    ];
    for part in wrong {
        let text = format!(r#"{{"format":"unglorious-profile","version":1,"layers":{{}},{part}}}"#);
        let error = bench.app.import_profile(1, &text).unwrap_err();
        assert!(error.to_string().len() < 300, "{error}");
    }
}

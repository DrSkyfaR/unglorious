use std::{io, time::Duration};

use gmmk_proto::{
    Action, Command, Effect, Firmware, Frame, KeyLight, Latency, Layout, Level, Lighting, Macro,
    MacroEvent, RepeatMode, Rgb, Slot, Zones,
};
use hidraw_io::{Collection, Node};
use unglorious_core::{Access, Error, Keyboard, Settings, Store, Transport, find, sequence};

fn commands(frames: &[Frame]) -> Vec<Command> {
    frames.iter().map(Frame::command).collect()
}

fn firmware() -> Firmware {
    Firmware::new(0x5046, Some(7))
}

fn ms(millis: u8) -> Latency {
    Latency::try_from(millis).unwrap()
}

fn lit() -> Settings {
    let mut settings = Settings::default();
    settings.active = Some(Slot::default());
    settings.slot_mut(Slot::default()).lighting = Some(Lighting {
        effect: Effect::Static,
        ..Default::default()
    });
    let values = settings.slot_mut(Slot::default());
    values.keys = Some(Default::default());
    values.key_lights = Some(Default::default());
    settings
}

#[test]
fn frame_order() {
    use Command::*;
    let slot = Slot::default();
    let mut settings = lit();
    assert_eq!(
        commands(&sequence::lighting(&settings, slot).unwrap()),
        [Properties, Effect, Commit]
    );
    assert_eq!(
        commands(&sequence::key_lights(&settings, Layout::Iso, slot, false).unwrap()),
        [KeyLights, KeyLights, KeyLights, Commit]
    );
    let plain = sequence::keys(&settings, Layout::Iso, firmware(), slot).unwrap();
    assert_eq!(commands(&plain), [Keymap, Commit]);

    let event = |pressed| MacroEvent {
        usage: 4,
        pressed,
        delay_ms: 1,
    };
    settings.macros.push(Macro {
        id: 1,
        name: "a".into(),
        repeat: RepeatMode::Once,
        events: vec![event(true), event(false)],
    });
    settings
        .slot_mut(slot)
        .keys
        .get_or_insert_default()
        .extend([(1, Action::Macro(1)), (2, Action::Macro(1))]);
    let with_macro = sequence::keys(&settings, Layout::Iso, firmware(), slot).unwrap();
    assert_eq!(
        commands(&with_macro),
        [MacroModes, MacroData, Keymap, Commit]
    );

    settings
        .slot_mut(slot)
        .keys
        .get_or_insert_default()
        .insert(3, Action::Macro(9));
    assert!(sequence::keys(&settings, Layout::Iso, firmware(), slot).is_err());
}

#[test]
fn latency_keeps_the_effect_and_waits_long() {
    let slot = Slot::default();
    let mut settings = lit();
    settings.slot_mut(slot).latency = Some(ms(2));
    let frames = sequence::options(&settings, slot).unwrap();
    assert_eq!(frames.len(), 1);
    assert_eq!(
        frames[0].as_bytes()[1..=10],
        [7, 1, 1, Effect::Static as u8, 0, 1, 0, 20, 0, 2]
    );
    assert_eq!(frames[0].wait(), Duration::from_millis(550));
}

#[test]
fn effect_follows_the_properties_of_the_same_slot() {
    use Command::*;
    let mut settings = lit();
    let slot = Slot::default();
    for active in [None, Slot::new(2, 1).ok(), Some(slot)] {
        settings.active = active;
        let frames = sequence::lighting(&settings, slot).unwrap();
        assert_eq!(commands(&frames), [Properties, Effect, Commit]);
        for frame in [&frames[0], &frames[2]] {
            assert_eq!(frame.as_bytes()[2..4], [1, 1]);
        }
    }
}

#[test]
fn known_options_are_sent_again() {
    let slot = Slot::default();
    let mut settings = lit();
    settings.caps_indicator = Some(false);
    let values = settings.slot_mut(slot);
    values.win_lock = Some(true);
    values.key_colours = Some(false);
    values.zones = Some(Zones::KeysOnly);
    values.latency = Some(ms(5));
    let frames = sequence::lighting(&settings, slot).unwrap();
    assert_eq!(frames[0].as_bytes()[5..=10], [1, 0, 1, 20, 1, 5]);
    assert_eq!(settings.assume_options(slot), [""; 0]);

    let mut unknown = lit();
    let frames = sequence::lighting(&unknown, slot).unwrap();
    assert_eq!(frames[0].as_bytes()[5..=10], [0, 1, 0, 20, 0, 16]);
    assert_eq!(unknown.assume_options(slot).len(), 5);
    assert_eq!(sequence::lighting(&unknown, slot).unwrap(), frames);
}

#[test]
fn key_colours_have_a_common_brightness() {
    use Command::*;
    let slot = Slot::default();
    let mut settings = lit();
    let level = |settings: &Settings| {
        let frames = sequence::key_lights(settings, Layout::Iso, slot, false).unwrap();
        frames[0].as_bytes()[6]
    };
    assert_eq!(level(&settings), 20);
    settings.slot_mut(slot).key_brightness = Some(Level::from_percent(35));
    assert_eq!(level(&settings), 7);

    let frames = sequence::key_lights(&settings, Layout::Iso, slot, true).unwrap();
    let expected = [Properties, KeyLights, KeyLights, KeyLights, Commit];
    assert_eq!(commands(&frames), expected);
    assert_eq!(frames[0].wait(), Duration::from_millis(550));
}

#[test]
fn a_combination_the_firmware_cannot_send_is_named() {
    let slot = Slot::default();
    let mut settings = lit();
    let keys = settings.slot_mut(slot).keys.get_or_insert_default();
    keys.insert(60, "ctrl+isobackslash".parse().unwrap());
    let error = sequence::keys(&settings, Layout::Iso, firmware(), slot).unwrap_err();
    assert!(error.to_string().contains("CapsLock: 'ctrl+isobackslash'"));
    let newer = Firmware::new(0x5046, Some(0x17));
    assert!(sequence::keys(&settings, Layout::Iso, newer, slot).is_ok());
}

#[test]
fn settings_of_older_versions_are_still_read() {
    let text = r##"{
        "active": { "profile": 1, "layer": 1 },
        "polling_rate": 500,
        "macros": [],
        "profiles": { "1": { "1": {
            "lighting": { "effect": "static", "brightness": 40, "speed": 50, "colour": "#FF8000" },
            "latency": 16,
            "key_lights": { "60": { "colour": "#0000FF", "brightness": 100, "breathing": false } },
            "keys": { "60": "board:profile-next" }
        } } }
    }"##;
    let settings: Settings = serde_json::from_str(text).unwrap();
    let values = settings.slot(Slot::default()).unwrap();
    assert_eq!(values.latency, Some(ms(16)));
    assert_eq!(values.shown().unwrap().effect, Effect::Static);
    let saved = serde_json::to_string(&settings).unwrap();
    assert!(!saved.contains("polling_rate"));
}

#[test]
fn unknown_things_are_not_overwritten() {
    let (empty, slot) = (Settings::default(), Slot::default());
    for result in [
        sequence::lighting(&empty, slot),
        sequence::options(&empty, slot),
        sequence::keys(&empty, Layout::Iso, firmware(), slot),
        sequence::key_lights(&empty, Layout::Iso, slot, false),
    ] {
        assert!(matches!(result, Err(Error::Unknown(_))));
    }
}

#[derive(Default)]
struct Recorder {
    sent: Vec<Frame>,
    paused: Duration,
    fail_at: Option<usize>,
}

impl Transport for Recorder {
    fn send(&mut self, frame: &Frame) -> io::Result<()> {
        if self.fail_at == Some(self.sent.len()) {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.sent.push(frame.clone());
        Ok(())
    }

    fn pause(&mut self, duration: Duration) {
        self.paused += duration;
    }
}

#[test]
fn writing_keeps_order_and_waits() {
    let frames = sequence::lighting(&lit(), Slot::default()).unwrap();
    let mut keyboard = Keyboard::new(Recorder::default());
    let mut steps = Vec::new();
    keyboard
        .write(&frames, |done, total| steps.push((done, total)))
        .unwrap();
    assert_eq!(steps, [(1, 3), (2, 3), (3, 3)]);
    let recorder = keyboard.into_transport();
    assert_eq!(recorder.sent, frames);
    // 550 ms for whatever was sent before this program started.
    assert_eq!(recorder.paused, Duration::from_millis(550 + 750));
}

#[test]
fn writing_stops_at_the_first_failure() {
    let frames = sequence::lighting(&lit(), Slot::default()).unwrap();
    let mut keyboard = Keyboard::new(Recorder {
        fail_at: Some(1),
        ..Default::default()
    });
    let error = keyboard.write(&frames, |_, _| {}).unwrap_err();
    assert!(matches!(
        error,
        Error::Interrupted {
            sent: 1,
            total: 3,
            ..
        }
    ));
    let recorder = keyboard.into_transport();
    assert_eq!(recorder.sent.len(), 1);
    // 550 ms at the start, 100 ms after the first frame, then time to finish it.
    assert_eq!(recorder.paused, Duration::from_millis(550 + 650));
}

fn node(product_id: u16, port: &str, configuration: bool) -> Node {
    let collection = Collection {
        usage_page: 0xFF01,
        usage: 1,
        feature: [(7, 255)].into(),
        ..Default::default()
    };
    Node {
        path: "/nonexistent/hidraw".into(),
        vendor_id: 0x320F,
        product_id,
        name: "test".into(),
        version: Some(7),
        port: port.into(),
        collections: if configuration {
            vec![collection]
        } else {
            vec![]
        },
    }
}

#[test]
fn keyboards_are_classified() {
    let mut repair = node(0x5046, "4", true);
    repair.version = Some(0x2000);
    let mut stranger = node(0x5046, "5", true);
    stranger.vendor_id = 0x046D;
    let found = find(vec![
        node(0x5046, "1", false),
        node(0x5046, "1", true),
        node(0x5044, "2", false),
        node(0xB009, "3", true),
        repair,
        stranger,
    ]);
    let access: Vec<_> = found
        .iter()
        .map(|f| (f.node.port.as_str(), f.access))
        .collect();
    let expected = [
        ("1", Access::Denied),
        ("2", Access::OtherFirmware),
        ("3", Access::UpdateMode),
        ("4", Access::UpdateMode),
    ];
    assert_eq!(access, expected);
    for blocked in &found[1..] {
        assert!(matches!(Keyboard::open(blocked), Err(Error::Unknown(_))));
    }
}

#[test]
fn settings_survive_storage() {
    let directory = std::env::temp_dir().join(format!("unglorious-test-{}", std::process::id()));
    let slot = Slot::new(2, 3).unwrap();
    let mut settings = lit();
    settings.active = Some(slot);
    settings.slot_mut(slot).latency = Some(ms(8));
    settings
        .slot_mut(slot)
        .keys
        .get_or_insert_default()
        .insert(60, "ctrl+c".parse().unwrap());
    let light = KeyLight {
        colour: Rgb(1, 2, 3),
        brightness: 50,
        breathing: true,
    };
    let lights = settings.slot_mut(slot).key_lights.get_or_insert_default();
    lights.set(Layout::Iso, 60, Some(light)).unwrap();
    {
        let store = Store::open_in(directory.clone(), 0x5046).unwrap();
        assert_eq!(store.load().unwrap(), Settings::default());
        store.prepare(&settings).unwrap().commit().unwrap();
        assert_eq!(store.load().unwrap(), settings);
        std::fs::write(directory.join("320f-5046.json"), "{ broken").unwrap();
        assert!(matches!(store.load(), Err(Error::Storage { .. })));
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn only_the_user_can_read_stored_settings() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let name = format!("unglorious-mode-{}", std::process::id());
    let directory = std::env::temp_dir().join(name);
    fs::create_dir_all(&directory).unwrap();
    let settings = directory.join("320f-5046.json");
    let note = directory.join("320f-5046.unfinished.json");
    let left_behind = directory.join("320f-5046.0.tmp");
    let mode = |path| fs::metadata(path).unwrap().permissions().mode() & 0o777;

    // As earlier versions wrote them.
    for path in [&settings, &note, &left_behind] {
        fs::write(path, "{}").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
    }
    let store = Store::open_in(directory.clone(), 0x5046).unwrap();
    assert_eq!((mode(&settings), mode(&note)), (0o600, 0o600));

    let pending = store.prepare(&lit()).unwrap();
    assert_eq!(mode(&left_behind), 0o600);
    pending.commit().unwrap();
    store.begin(&lit()).unwrap();
    assert_eq!((mode(&settings), mode(&note)), (0o600, 0o600));
    assert_eq!(store.load().unwrap(), lit());
    fs::remove_dir_all(directory).unwrap();
}

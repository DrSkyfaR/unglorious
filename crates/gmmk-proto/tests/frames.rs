//! Checks every frame against the worked packets in `docs/protocol`.

use gmmk_proto::*;

fn hex(text: &str) -> Vec<u8> {
    text.split_whitespace()
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect()
}

/// Expects the given bytes at the given offsets and zero everywhere else.
fn assert_frame(frame: &Frame, parts: &[(usize, &str)]) {
    let mut expected = [0u8; REPORT_LEN];
    for (offset, text) in parts {
        let bytes = hex(text);
        expected[*offset..offset + bytes.len()].copy_from_slice(&bytes);
    }
    assert_eq!(frame.as_bytes(), &expected);
}

fn slot() -> Slot {
    Slot::new(1, 1).unwrap()
}

#[test]
fn static_orange_matches_worked_packets() {
    let light = Lighting {
        effect: Effect::Static,
        brightness: 100,
        speed: 50,
        colour: Some(Rgb(0xFF, 0x80, 0)),
    };
    let level = light.brightness_level();
    let properties = Frame::properties(slot(), light.effect, level, &Options::default());
    assert_frame(&properties, &[(0, "07 07 01 01 07 00 01 00 14 00 10")]);
    let effect = "07 02 07 00 00 00 00 00 0A 14 00 00 00 00 00 FF 80 00";
    assert_frame(&light.effect_frame(), &[(0, effect)]);
    assert_frame(&Frame::commit(slot()), &[(0, "07 01 01 01")]);
}

#[test]
fn multicolour_wave() {
    let light = Lighting {
        effect: Effect::Wave1,
        brightness: 50,
        speed: 80,
        colour: None,
    };
    let expected = "07 02 02 00 00 00 00 00 05 0A 01 00 01 00 00 FF FF FF";
    assert_frame(&light.effect_frame(), &[(0, expected)]);
}

#[test]
fn every_option_has_its_byte() {
    let options = Options {
        win_lock: true,
        key_colours: false,
        caps_indicator: false,
        zones: Zones::SidesOnly,
        latency: Latency::try_from(5).unwrap(),
    };
    let level = Level::from_percent(39);
    let frame = Frame::properties(slot(), Effect::Off, level, &options);
    assert_frame(&frame, &[(0, "07 07 01 01 00 01 00 01 07 02 05")]);
}

#[test]
fn speed_uses_the_20_steps_of_the_firmware() {
    use gmmk_proto::options::{speed_from_wire, speed_to_wire};
    assert_eq!([0, 50, 100, 255].map(speed_to_wire), [20, 10, 1, 1]);
    for step in 1..=20 {
        let percent = speed_from_wire(step).unwrap();
        assert!(percent <= 100);
        assert_eq!(speed_to_wire(percent), step);
    }
    for percent in 1..=100 {
        assert!(speed_to_wire(percent) <= speed_to_wire(percent - 1));
    }
    assert_eq!([0, 21, 255].map(speed_from_wire), [None; 3]);
}

#[test]
fn waits_cover_the_erases() {
    let wait = |frame: &Frame| frame.wait().as_millis();
    let lights = KeyLights::default();
    let pages = lights.frames(Layout::Iso, slot(), Level::MAX).unwrap();
    assert_eq!(pages.iter().map(wait).collect::<Vec<_>>(), [400, 100, 100]);
    let modes = macros::modes_frame(slot(), []);
    let data = typed_hi().data_frame().unwrap();
    let keymap = Keymap::factory(Layout::Iso).frame(slot());
    assert_eq!([wait(&modes), wait(&data)], [400, 400]);
    assert_eq!([wait(&keymap), wait(&Frame::commit(slot()))], [550, 550]);
    let effect = Lighting::default().effect_frame();
    let properties = Frame::properties(slot(), Effect::Off, Level::MAX, &Options::default());
    assert_eq!([wait(&effect), wait(&properties)], [100, 100]);
    assert_eq!(wait(&properties.wait_until_idle()), 550);
}

#[test]
fn caps_lock_blue_is_on_page_one() {
    let mut lights = KeyLights::default();
    let light = KeyLight {
        colour: Rgb(0, 0, 255),
        brightness: 100,
        breathing: false,
    };
    let caps = Layout::Iso.key("CapsLock").unwrap();
    lights
        .set(Layout::Iso, caps.led_index.unwrap(), Some(light))
        .unwrap();
    let frames = lights
        .frames(Layout::Iso, slot(), Level::from_percent(50))
        .unwrap();
    assert_eq!(frames.len(), 3);
    assert_frame(&frames[0], &[(0, "07 06 01 01 53 00 0A 00")]);
    assert_frame(
        &frames[1],
        &[(0, "07 06 01 01 53 01 0A 00"), (108, "FF 3C 00 00 FF")],
    );
    assert_frame(&frames[2], &[(0, "07 06 01 01 53 02 0A 00")]);
}

#[test]
fn lights_without_led_are_rejected() {
    let light = KeyLight {
        colour: Rgb(1, 2, 3),
        brightness: 100,
        breathing: false,
    };
    for led in [14, 19, 119, 200] {
        assert!(
            KeyLights::default()
                .set(Layout::Iso, led, Some(light))
                .is_err(),
            "{led}"
        );
    }
}

const ISO_FACTORY: &str = "
07 03 01 01 00 00 00 00 01 01 01 01 01 01 01 01 01 01 01 01 01 01 03 FF FF FF FF FF 01 01 01 01
01 01 01 01 01 01 01 01 01 01 01 FF FF FF FF FF 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 FF
FF FF FF FF 01 01 01 01 01 01 01 01 01 01 01 01 01 01 01 FF FF FF FF FF 02 01 01 01 01 01 01 01
01 01 01 01 02 01 01 FF FF FF FF FF 02 02 02 FF FF 01 FF FF 02 01 02 FF 01 01 01 FF FF FF FF FF
29 3A 3B 3C 3D 3E 3F 40 41 42 43 44 45 46 02 FF FF FF FF FF 35 1E 1F 20 21 22 23 24 25 26 27 2D
2E 2A 4C FF FF FF FF FF 2B 14 1A 08 15 17 1C 18 0C 12 13 2F 30 31 4B FF FF FF FF FF 39 04 16 07
09 0A 0B 0D 0E 0F 33 34 32 28 4E FF FF FF FF FF E1 64 1D 1B 06 19 05 11 10 36 37 38 E5 52 4D FF
FF FF FF FF E0 E3 E2 FF FF 2C FF FF E6 A0 E4 FF 50 51 4F FF FF FF FF FF 00 00 00 00 00 00 00 00";

#[test]
fn iso_factory_keymap() {
    assert_frame(
        &Keymap::factory(Layout::Iso).frame(slot()),
        &[(0, ISO_FACTORY)],
    );
}

#[test]
fn assignment_changes_only_one_key() {
    let mut map = Keymap::factory(Layout::Iso);
    let caps = Layout::Iso.key("capslock").unwrap();
    map.assign(caps, "ctrl".parse().unwrap(), old()).unwrap();
    assert_frame(
        &map.frame(slot()),
        &[(0, ISO_FACTORY), (68, "02"), (188, "E0")],
    );
}

fn old() -> Firmware {
    Firmware::new(0x5046, Some(0x0007))
}

fn new() -> Firmware {
    Firmware::new(0x5046, Some(0x0017))
}

#[test]
fn fn_keeps_its_function_and_the_knob_does_not() {
    let mut map = Keymap::factory(Layout::Iso);
    let key = |name| Layout::Iso.key(name).unwrap();
    assert!(map.assign(key("Fn"), Action::Disabled, old()).is_err());
    let play = "media:play-pause".parse().unwrap();
    map.assign(key("Encoder"), play, old()).unwrap();
    assert_frame(
        &map.frame(slot()),
        &[(0, ISO_FACTORY), (8 + 14, "03"), (128 + 14, "01")],
    );
}

/// Written out from section 8 of `gmmk-pro-gmmk2-keymap.md`, not taken from the tables of the code.
const ACTION_CODES: &[(&str, u8, u8)] = &[
    ("disabled", 1, 0),
    ("a", 1, 0x04),
    ("altgr", 2, 0xE6),
    ("media:player", 3, 0),
    ("media:play-pause", 3, 1),
    ("media:mute", 3, 2),
    ("media:volume-up", 3, 3),
    ("media:volume-down", 3, 4),
    ("media:stop", 3, 5),
    ("media:previous", 3, 6),
    ("media:next", 3, 7),
    ("media:browser-home", 3, 8),
    ("media:browser-refresh", 3, 9),
    ("media:browser-stop", 3, 10),
    ("media:browser-back", 3, 11),
    ("media:browser-forward", 3, 12),
    ("media:bookmarks", 3, 13),
    ("media:browser-search", 3, 14),
    ("media:computer", 3, 15),
    ("media:calculator", 3, 16),
    ("media:mail", 3, 17),
    ("macro:3", 5, 3),
    ("launch", 7, 0),
    ("board:profile-next", 8, 1),
    ("board:profile-previous", 8, 2),
    ("board:layer-next", 8, 3),
    ("board:layer-previous", 8, 4),
    ("mouse:left", 9, 1),
    ("mouse:right", 9, 2),
    ("mouse:middle", 9, 3),
    ("mouse:back", 9, 4),
    ("mouse:forward", 9, 5),
    ("mouse:scroll-up", 9, 6),
    ("mouse:scroll-down", 9, 7),
    ("ctrl+shift+t", 0xE3, 0x17),
    ("meta+alt+shift+ctrl+a", 0xEF, 0x04),
];

#[test]
fn actions_have_the_codes_of_the_firmware() {
    let caps = Layout::Iso.key("capslock").unwrap();
    for &(text, kind, value) in ACTION_CODES {
        let action: Action = text.parse().unwrap();
        let mut map = Keymap::factory(Layout::Iso);
        map.assign(caps, action, old()).unwrap();
        let bytes = *map.frame(slot()).as_bytes();
        assert_eq!((bytes[68], bytes[188]), (kind, value), "{text}");
        assert_eq!(Action::from_wire(kind, value), Some(action), "{text}");
    }
    for name in Action::named() {
        let listed = ACTION_CODES.iter().any(|(text, ..)| *text == name);
        assert!(listed, "{name} has no expected code");
    }
}

#[test]
fn combinations_are_limited_by_the_firmware() {
    let caps = Layout::Iso.key("capslock").unwrap();
    let assign = |text: &str, firmware| {
        let action = text.parse().unwrap();
        Keymap::factory(Layout::Iso).assign(caps, action, firmware)
    };
    assert!(assign("ctrl+numpadadd", old()).is_ok());
    let message = assign("ctrl+isobackslash", old()).unwrap_err().to_string();
    assert!(message.contains("CapsLock") && message.contains("before 0017"));
    assert!(assign("ctrl+isobackslash", new()).is_ok());
    assert!(assign("ctrl+usage:67", new()).is_ok());
    assert!(assign("ctrl+usage:68", new()).is_err());
    let message = assign("ctrl+usage:73", old()).unwrap_err().to_string();
    assert!(message.contains("'ctrl+usage:73' cannot be sent"));
    assert!(assign("isobackslash", old()).is_ok());
    // Only the analysed board counts, and a board in need of repair does not.
    for (product, version) in [(0x5044, 0x17), (0x5046, 0x2000), (0x5046, 0x16)] {
        assert_eq!(Firmware::new(product, Some(version)), old());
    }
    assert_eq!(Firmware::new(0x5046, None), old());
}

#[test]
fn undefined_codes_cannot_be_sent() {
    let caps = Layout::Iso.key("capslock").unwrap();
    let combo = |mask, usage| Action::Combo { mask, usage };
    for action in [
        combo(0, 4),
        combo(0x10, 4),
        combo(0x11, 4),
        combo(0x15, 4),
        combo(0x1F, 4),
        combo(1, 0xFF),
        combo(1, 0),
        Action::Key(0),
        Action::Key(0xA0),
        Action::Modifier(4),
        Action::Media(18),
        Action::Board(0),
        Action::Board(5),
        Action::Mouse(8),
        Action::Macro(0),
    ] {
        let result = Keymap::factory(Layout::Iso).assign(caps, action, new());
        assert!(result.is_err(), "{action:?}");
    }
    for kind in [0, 4, 6, 10, 11, 0xE0, 0xF0, 0xF1, 0xF5, 0xFF] {
        assert_eq!(Action::from_wire(kind, 4), None, "{kind:02X}");
    }
}

#[test]
fn actions_survive_text_form() {
    let plain = [
        "a",
        "0",
        "f12",
        "numpad0",
        "numpad9",
        "ctrl+c",
        "meta+e",
        "altgr",
        "ctrl",
        "metaright",
        "ctrl+shift+a",
        "alt+meta+usage:66",
    ];
    let special = ["disabled", "launch", "macro:3", "usage:68", "isobackslash"];
    let all = plain
        .into_iter()
        .chain(special)
        .map(String::from)
        .chain(Action::named());
    for text in all {
        let action: Action = text.parse().unwrap_or_else(|e| panic!("{text}: {e}"));
        assert_eq!(
            action.to_string().parse::<Action>().unwrap(),
            action,
            "{text}"
        );
    }
    for bad in [
        "",
        "f13",
        "ctrl+",
        "ctrl+ctrl+a",
        "ctrl+a+b",
        "+a",
        "usage:+5",
        "ctrl+media:mute",
        "media:none",
        "macro:0",
        "usage:a0",
        "é",
    ] {
        assert!(bad.parse::<Action>().is_err(), "{bad}");
    }
}

fn typed_hi() -> Macro {
    let event = |usage, pressed, delay_ms| MacroEvent {
        usage,
        pressed,
        delay_ms,
    };
    Macro {
        id: 1,
        name: "hi".into(),
        repeat: RepeatMode::Once,
        events: vec![
            event(0x0B, true, 50),
            event(0x0B, false, 100),
            event(0x0C, true, 50),
            event(0x0C, false, 0),
        ],
    }
}

#[test]
fn macro_frames() {
    let data = typed_hi().data_frame().unwrap();
    assert_frame(
        &data,
        &[(0, "07 05 01"), (8, "80 32 0B 00 64 0B 80 32 0C 00 01 0C")],
    );
    use RepeatMode::*;
    let modes = macros::modes_frame(slot(), [(12, Once), (13, WhileHeld), (14, Toggle)]);
    assert_frame(&modes, &[(0, "07 04 01 01"), (32, "00 01 00 00 FF FF")]);
    for (mode, wire) in [(Once, 1), (WhileHeld, 0), (Toggle, 0xFFFF)] {
        assert_eq!(RepeatMode::from_wire(wire), Some(mode));
    }
    assert_eq!(RepeatMode::from_wire(2), None);
}

#[test]
fn macros_are_limited_to_what_the_firmware_plays() {
    let with = |usage, pairs| {
        let event = |pressed| MacroEvent {
            usage,
            pressed,
            delay_ms: 1,
        };
        Macro {
            events: [event(true), event(false)].repeat(pairs),
            ..typed_hi()
        }
    };
    for usage in [0x04, 0x67, 0xE0, 0xE7, 0xB0, 0xB2] {
        assert!(with(usage, 1).check().is_ok(), "{usage:02X}");
    }
    for usage in [0x00, 0x03, 0x68, 0xA0, 0xAF, 0xB3, 0xDF, 0xE8, 0xFF] {
        assert!(with(usage, 1).check().is_err(), "{usage:02X}");
    }
    assert_eq!(macros::MAX_EVENTS, 81);
    assert!(with(4, 40).check().is_ok());
    assert!(with(4, 41).check().is_err());
}

#[test]
fn unsafe_macros_are_rejected() {
    let broken: [fn(&mut Macro); 5] = [
        |m| m.id = 0,
        |m| m.events.clear(),
        |m| m.events.truncate(3),
        |m| m.events[0].delay_ms = 0x8000,
        |m| m.events = m.events.repeat(21),
    ];
    for (case, change) in broken.iter().enumerate() {
        let mut candidate = typed_hi();
        change(&mut candidate);
        assert!(candidate.data_frame().is_err(), "case {case}");
    }
}

#[test]
fn slots_are_range_checked() {
    for (profile, layer) in [(0, 1), (4, 1), (1, 0), (1, 4)] {
        assert!(Slot::new(profile, layer).is_err());
    }
    assert!(serde_json::from_str::<Slot>(r#"{"profile":9,"layer":1}"#).is_err());
}

#[test]
fn update_mode_is_recognised() {
    assert!(model::is_bootloader(0x320F, 0xB009));
    assert!(!model::is_bootloader(0x320F, 0x5046));
    assert_eq!(Model::find(0x320F, 0x5046).unwrap().layout, Layout::Iso);
    assert!(Model::find(0x320F, 0xB009).is_none());
    assert!(Model::find(0x1234, 0x5046).is_none());
}

#[test]
fn stored_lights_are_checked_against_the_layout() {
    let load = |led: u8| -> KeyLights {
        let text = format!(r##"{{"{led}":{{"colour":"#0000FF","brightness":100}}}}"##);
        serde_json::from_str(&text).unwrap()
    };
    assert!(load(60).frames(Layout::Iso, slot(), Level::MAX).is_ok());
    // 53 exists on ANSI only, 14 is the knob.
    for led in [53, 14, 200] {
        assert!(
            load(led).frames(Layout::Iso, slot(), Level::MAX).is_err(),
            "{led}"
        );
    }
}

#[test]
fn keys_are_found_by_short_names() {
    for (name, index) in [
        ("esc", 0),
        ("up", 93),
        ("a", 61),
        ("7", 27),
        ("altgr", 108),
        ("KEYA", 61),
    ] {
        assert_eq!(Layout::Iso.key(name).unwrap().index, index, "{name}");
    }
    assert!(Layout::Iso.key("numpad7").is_err());
}

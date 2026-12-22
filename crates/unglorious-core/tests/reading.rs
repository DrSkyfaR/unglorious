//! Reading from a keyboard that behaves as documented, and from others.

use std::time::Duration;

use gmmk_proto::{
    Action, Effect, Firmware, Frame, KeyLight, Latency, Layout, Level, Lighting, Macro, MacroEvent,
    RepeatMode, Rgb, Slot, Zones,
};
use unglorious_core::simulator::{Kind, Simulator, position};
use unglorious_core::{
    Error, Keyboard, Scope, Settings, Snapshot, Transport, differences, remember, sequence,
};

const ISO: Layout = Layout::Iso;

fn slot(profile: u8, layer: u8) -> Slot {
    Slot::new(profile, layer).unwrap()
}

fn old_firmware() -> Firmware {
    Firmware::new(0x5046, Some(7))
}

fn read(fake: Simulator, scope: Scope) -> (Result<Snapshot, Error>, Simulator) {
    let mut keyboard = Keyboard::new(fake);
    let result = keyboard.read(scope, |_, _| {});
    (result, keyboard.into_transport())
}

fn write(fake: Simulator, frames: &[Frame]) -> Simulator {
    let mut keyboard = Keyboard::new(fake);
    keyboard.write(frames, |_, _| {}).unwrap();
    let fake = keyboard.into_transport();
    assert_eq!(fake.lost, [0u8; 0]);
    fake
}

fn event(usage: u8, pressed: bool) -> MacroEvent {
    MacroEvent {
        usage,
        pressed,
        delay_ms: 20,
    }
}

/// Settings of layer 2/2 with every kind of value.
fn rich() -> Settings {
    let mut settings = Settings::default();
    settings.active = Some(slot(2, 2));
    settings.caps_indicator = Some(false);
    settings.macros.push(Macro {
        id: 7,
        name: "seven".into(),
        repeat: RepeatMode::Toggle,
        events: vec![event(4, true), event(4, false)],
    });
    let values = settings.slot_mut(slot(2, 2));
    values.lighting = Some(Lighting {
        effect: Effect::Static,
        brightness: 43,
        speed: 30,
        colour: Some(Rgb(1, 2, 3)),
    });
    values.win_lock = Some(true);
    values.key_colours = Some(true);
    values.zones = Some(Zones::KeysOnly);
    values.latency = Some(Latency::try_from(8).unwrap());
    values.key_brightness = Some(Level::from_percent(50));
    let light = KeyLight {
        colour: Rgb(200, 100, 0),
        brightness: 50,
        breathing: true,
    };
    let lights = values.key_lights.get_or_insert_default();
    lights.set(ISO, 60, Some(light)).unwrap();
    let keys = values.keys.get_or_insert_default();
    keys.insert(14, "board:profile-next".parse().unwrap());
    keys.insert(60, "ctrl+shift+t".parse().unwrap());
    keys.insert(1, Action::Macro(7));
    settings
}

fn all_frames(settings: &Settings, slot: Slot) -> [Vec<Frame>; 3] {
    [
        sequence::keys(settings, ISO, old_firmware(), slot).unwrap(),
        sequence::key_lights(settings, ISO, slot, true).unwrap(),
        sequence::lighting(settings, slot).unwrap(),
    ]
}

#[test]
fn overview_needs_two_requests() {
    let (snapshot, fake) = read(Simulator::new(), Scope::Overview);
    let snapshot = snapshot.unwrap();
    assert_eq!(snapshot.active.slot, Slot::default());
    assert_eq!(snapshot.active.effect, Effect::Wave1);
    assert!(snapshot.keymap(Slot::default()).is_none());
    assert_eq!(fake.log, [0x81, 0x87]);
}

#[test]
fn what_was_written_is_read_back() {
    let settings = rich();
    let mut fake = Simulator::new();
    for frames in all_frames(&settings, slot(2, 2)) {
        fake = write(fake, &frames);
    }
    let (snapshot, fake) = read(fake, Scope::Everything);
    let snapshot = snapshot.unwrap();
    // The macro in use was found; the slot was checked again at the end.
    assert_eq!(fake.log[fake.log.len() - 2..], [0x85, 0x81]);

    let mut again = settings.clone();
    assert_eq!(remember(&mut again, &snapshot, ISO), [""; 0]);
    assert_eq!(again.slot(slot(2, 2)), settings.slot(slot(2, 2)));
    assert_eq!(again.macros, settings.macros);
    assert_eq!(differences(&settings, &again), [""; 0]);

    let mut fresh = Settings::default();
    remember(&mut fresh, &snapshot, ISO);
    let values = fresh.slot(slot(2, 2)).unwrap();
    assert_eq!(values.lighting, None);
    let shown = values.shown().unwrap();
    assert_eq!(
        (shown.effect, shown.brightness.percent()),
        (Effect::Static, 40)
    );
    assert_eq!(values.win_lock, Some(true));
    assert_eq!(values.keys, settings.slot(slot(2, 2)).unwrap().keys);
    let light = values.key_lights.as_ref().unwrap().get(60).unwrap();
    assert_eq!((light.colour, light.brightness), (Rgb(100, 50, 0), 100));
    assert_eq!(fresh.macros[0].name, "macro 7");
    assert_eq!(fresh.active, Some(slot(2, 2)));
    assert_eq!(fresh.caps_indicator, Some(false));
}

#[test]
fn other_firmware_gets_one_request_and_no_write() {
    use Kind::*;
    for kind in [KeepsRequest, OldBuffer, Zeros, EmptyAnswer, Refuses] {
        let settings = rich();
        let frames = sequence::lighting(&settings, slot(2, 2)).unwrap();
        let mut fake = write(Simulator::new(), &frames);
        fake.kind = kind;
        fake.log.clear();
        let start = fake.now;
        let (result, fake) = read(fake, Scope::Backup);
        let error = result.unwrap_err();
        assert!(matches!(error, Error::CannotRead(_)), "{kind:?}: {error}");
        assert!(error.to_string().contains("unglorious report"));
        assert_eq!(fake.log, [0x81], "{kind:?}");
        assert!(fake.now - start <= 2000, "{kind:?}");
    }
}

#[test]
fn wrong_first_answers_stop_everything() {
    let mut fake = Simulator::new();
    fake.slot(Slot::default()).record[2] = 19;
    let (result, fake) = read(fake, Scope::Overview);
    assert!(matches!(result, Err(Error::CannotRead(_))));
    assert_eq!(fake.log, [0x81]);

    let mut fake = Simulator::new();
    fake.slot(slot(3, 1)).record[0] = 1;
    let (result, fake) = read(fake, Scope::Everything);
    assert!(matches!(result, Err(Error::CannotRead(_))));
    assert_eq!(fake.log, [0x81, 0x87]);
}

#[test]
fn caps_lock_during_a_request_only_repeats_it() {
    // The first request is sent after 550 ms. A second report hits its repetition.
    for (time, second) in (551..700).flat_map(|time| [(time, time + 110), (time, time + 125)]) {
        let mut fake = Simulator::new();
        fake.led_reports = vec![time, second];
        let (result, fake) = read(fake, Scope::Overview);
        assert_eq!(result.unwrap().active.slot, Slot::default());
        assert_eq!(fake.writes(), [0u8; 0]);
        assert_eq!(fake.lost, [0u8; 0]);
        assert!(
            time > 575 || fake.log.len() > 2,
            "{time}: {:02X?}",
            fake.log
        );
    }

    let mut fake = Simulator::new();
    fake.led_reports = (0..5000).collect();
    let (result, fake) = read(fake, Scope::Overview);
    assert!(result.unwrap_err().to_string().contains("too short"));
    assert_eq!(fake.log, [0x81; 5]);
}

#[test]
fn a_request_never_replaces_an_unfinished_write() {
    // The last frame of this list alone would only get 100 ms.
    let settings = rich();
    let frames = &sequence::lighting(&settings, slot(2, 2)).unwrap()[..2];
    let mut fake = Simulator::new();
    fake.erase = 255;
    let mut keyboard = Keyboard::new(fake);
    keyboard.write(frames, |_, _| {}).unwrap();
    keyboard.read(Scope::Overview, |_, _| {}).unwrap();
    let mut fake = keyboard.into_transport();
    assert_eq!(fake.lost, [0u8; 0]);
    let sent = &frames[1].as_bytes()[8..18];
    assert_eq!(fake.slot(slot(2, 2)).effect, sent);
}

#[test]
fn a_write_never_disturbs_what_came_before() {
    let mut settings = rich();
    *settings.slot_mut(slot(1, 3)) = settings.slot(slot(2, 2)).unwrap().clone();
    let [keys, lights, effect] = all_frames(&settings, slot(2, 2));
    // Another run of the program was stopped right after its first frame.
    for stopped in [&keys, &lights, &effect] {
        let mut fake = Simulator::new();
        fake.erase = 100;
        fake.send(&stopped[0]).unwrap();
        fake.pause(Duration::from_millis(5));
        let mut fake = write(fake, &sequence::lighting(&settings, slot(1, 3)).unwrap());
        let sent = &stopped[0].as_bytes()[8..];
        let stored = fake.slot(slot(2, 2)).clone();
        match stopped[0].as_bytes()[1] {
            4 => assert_eq!(stored.modes, sent[..240]),
            7 => assert_eq!(stored.record[7..10], sent[..3]),
            command => panic!("{command}"),
        }
    }

    // A request is still in progress after a failed read.
    let mut fake = Simulator::new();
    fake.kind = Kind::KeepsRequest;
    let mut keyboard = Keyboard::new(fake);
    keyboard.read(Scope::Overview, |_, _| {}).unwrap_err();
    keyboard.write(&effect, |_, _| {}).unwrap();
    let fake = keyboard.into_transport();
    assert_eq!(fake.lost, [0u8; 0]);
    // 550 before the read, a second of polling, 550 before the write.
    assert_eq!(fake.now, 550 + 1000 + 550 + 750);
}

#[test]
fn answers_that_contradict_each_other_are_noticed() {
    let snapshot = read(Simulator::new(), Scope::Overview).0.unwrap();
    assert_eq!(snapshot.contradictions(), [""; 0]);
    let mut other = Simulator::new();
    other.kind = Kind::OtherTable;
    let snapshot = read(other, Scope::Overview).0.unwrap();
    assert_eq!(snapshot.contradictions(), ["effect", "Win lock"]);
}

#[test]
fn failures_in_the_middle_are_clean() {
    let mut silent = Simulator::new();
    silent.silent_after = 10;
    let mut switched = Simulator::new();
    switched.switch_after = 20;
    for fake in [silent, switched] {
        let before = fake.slots.clone();
        let (result, fake) = read(fake, Scope::Everything);
        assert!(matches!(result, Err(Error::ReadStopped(_))));
        assert_eq!(fake.writes(), [0u8; 0]);
        assert!(fake.slots == before);
    }
}

#[test]
fn an_effect_after_a_read_reaches_the_right_slot() {
    let mut fake = Simulator::new();
    let keymap = &mut fake.slot(slot(1, 1)).keymap;
    (keymap[1], keymap[121]) = (5, 3);
    let (result, fake) = read(fake, Scope::Everything);
    result.unwrap();
    let before = fake.slots.clone();
    let frames = sequence::lighting(&rich(), slot(2, 2)).unwrap();
    let fake = write(fake, &frames);
    for (index, (old, new)) in before.iter().zip(&fake.slots).enumerate() {
        let changed = index == position(slot(2, 2));
        assert_eq!(old.effect != new.effect, changed, "slot {index}");
    }
}

#[test]
fn slow_erases_do_not_damage_keys_and_colours() {
    let settings = rich();
    let [keys, lights, _] = all_frames(&settings, slot(2, 2));
    for frames in [keys, lights] {
        let mut fake = Simulator::new();
        fake.erase = 255;
        let mut fake = write(fake, &frames);
        fake.pause(Duration::from_secs(3));
        let (result, _) = read(fake, Scope::Backup);
        assert_eq!(sequence::unless_stored(frames, &result.unwrap()), []);
    }
}

#[test]
fn only_a_read_back_saves_writes() {
    let settings = rich();
    let [keys, lights, effect] = all_frames(&settings, slot(2, 2));
    let fresh = read(Simulator::new(), Scope::Everything).0.unwrap();
    for frames in [&keys, &lights, &effect] {
        assert_eq!(&sequence::unless_stored(frames.clone(), &fresh), frames);
    }
    let fake = write(write(write(Simulator::new(), &keys), &lights), &effect);
    let (snapshot, _) = read(fake, Scope::Everything);
    let snapshot = snapshot.unwrap();
    assert_eq!(sequence::unless_stored(keys, &snapshot), []);
    assert_eq!(sequence::unless_stored(lights, &snapshot), []);
    // Colour and speed cannot be read, so nobody knows.
    assert_eq!(sequence::unless_stored(effect.clone(), &snapshot), effect);
    // Data that was not read is not known either.
    let keys = sequence::keys(&settings, ISO, old_firmware(), slot(2, 2)).unwrap();
    let overview = read(Simulator::new(), Scope::Overview).0.unwrap();
    assert_eq!(sequence::unless_stored(keys.clone(), &overview), keys);
}

#[test]
fn values_without_a_meaning_become_unknown() {
    let mut fake = Simulator::new();
    // Not in the active slot, whose values are checked strictly.
    let odd = fake.slot(slot(1, 2));
    odd.record = [1, 2, 19, 2, 1, 0, 20, 99, 0, 1, 0, 0, 0, 0, 0, 0];
    (odd.keymap[60], odd.keymap[180]) = (6, 12);
    odd.colours[0][..5].copy_from_slice(&[1, 2, 3, 4, 5]);
    fake.slot(slot(1, 3)).record = [0xFF; 16];
    // Three times is more than we can store.
    let repeated = fake.slot(slot(2, 1));
    (repeated.keymap[60], repeated.keymap[180]) = (5, 7);
    repeated.modes[121] = 3;
    let (snapshot, _) = read(fake, Scope::Everything);

    let mut settings = Settings::default();
    *settings.slot_mut(slot(1, 2)) = rich().slot(slot(2, 2)).unwrap().clone();
    let before = settings.clone();
    let notes = remember(&mut settings, &snapshot.unwrap(), ISO);
    let values = settings.slot(slot(1, 2)).unwrap();
    assert_eq!(values.shown(), None);
    assert_eq!((values.win_lock, values.latency), (None, None));
    assert_eq!((&values.keys, &values.key_lights), (&None, &None));
    assert_eq!(values.zones, Some(Zones::All));
    assert_eq!(settings.slot(slot(1, 3)).unwrap().shown(), None);
    assert_eq!(settings.slot(slot(2, 1)).unwrap().keys, None);
    assert!(settings.macros.is_empty());
    let notes = notes.join("\n");
    for expected in [
        "layer 2: effect has the unexpected value 19",
        "layer 2: brightness has the unexpected value 99",
        "CapsLock has an unknown function (06 0C)",
        "layer 2: key colours are damaged",
        "layer 3: effect and options are empty",
        "macro 7 repeats a fixed number of times",
    ] {
        assert!(notes.contains(expected), "{expected}\n{notes}");
    }
    let different = differences(&before, &settings).join("\n");
    assert!(different.starts_with("profile 1, layer 2: effect or brightness, Win lock"));
}

#[test]
fn another_effect_makes_colour_and_speed_unknown() {
    let mut settings = Settings::default();
    settings.slot_mut(slot(1, 1)).lighting = Some(Lighting {
        effect: Effect::Static,
        ..Default::default()
    });
    let snapshot = read(Simulator::new(), Scope::Overview).0.unwrap();
    remember(&mut settings, &snapshot, ISO);
    let values = settings.slot(slot(1, 1)).unwrap();
    assert_eq!(values.lighting, None);
    assert_eq!(values.shown().unwrap().effect, Effect::Wave1);
    // Keys were not read, so they are not touched.
    assert_eq!(values.keys, None);
    // Enough for the options, but not for the effect itself.
    assert!(sequence::options(&settings, slot(1, 1)).is_ok());
    assert!(sequence::lighting(&settings, slot(1, 1)).is_err());
}

#[test]
fn some_slots_can_be_read_alone() {
    let mut keyboard = Simulator::new();
    // The macro of a slot that is read, and one that is not.
    for (place, id) in [(slot(2, 2), 4), (slot(3, 1), 5)] {
        let keymap = &mut keyboard.slot(place).keymap;
        (keymap[60], keymap[180]) = (5, id);
    }
    let scope = Scope::Slots([slot(2, 2)].into_iter().collect());
    let (snapshot, keyboard) = read(keyboard, scope);
    let snapshot = snapshot.unwrap();
    let expected = [0x81, 0x87, 0x83, 0x84, 0x86, 0x86, 0x86, 0x85, 0x81];
    assert_eq!(keyboard.log, expected);
    assert!(snapshot.keymap(slot(2, 2)).is_some() && snapshot.keymap(slot(3, 1)).is_none());
    assert!(snapshot.slots.get(slot(3, 1)).is_some());
}

#[test]
fn macros_are_sent_only_if_they_are_missing() {
    let settings = rich();
    let keys = sequence::keys(&settings, ISO, old_firmware(), slot(2, 2)).unwrap();
    let fresh = read(Simulator::new(), Scope::Everything).0.unwrap();
    assert_eq!(sequence::without_stored_macros(keys.clone(), &fresh), keys);
    let written = write(Simulator::new(), &keys);
    let snapshot = read(written, Scope::Everything).0.unwrap();
    let rest = sequence::without_stored_macros(keys, &snapshot);
    let commands: Vec<u8> = rest.iter().map(|frame| frame.as_bytes()[1]).collect();
    assert_eq!(commands, [3, 1]);
}

#[test]
fn a_busy_keyboard_does_not_block_forever() {
    let name = format!("unglorious-busy-{}", std::process::id());
    let directory = std::env::temp_dir().join(name);
    let store = unglorious_core::Store::open_in(directory.clone(), 0x5046).unwrap();
    let mut patience = 3;
    let second = unglorious_core::Store::open_while(directory.clone(), 0x5046, || {
        patience -= 1;
        patience > 0
    });
    assert!(matches!(second, Err(Error::Busy)));
    drop(store);
    unglorious_core::Store::open_while(directory.clone(), 0x5046, || false).unwrap();
    std::fs::remove_dir_all(directory).unwrap();
}

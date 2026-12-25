//! Writing a backup back, on a keyboard that behaves as documented.

use gmmk_proto::{Command, Firmware, Frame, Layout, Lighting, Macro, MacroEvent, RepeatMode, Slot};
use hidraw_io::Node;
use serde_json::{Value, json};
use unglorious_core::{
    Keyboard, Scope, Settings, Snapshot,
    backup::{self, Saved},
    restore::{Plan, keep_own_macros, plan},
    sequence,
    simulator::Simulator,
};

const ISO: Layout = Layout::Iso;

fn slot(profile: u8, layer: u8) -> Slot {
    Slot::new(profile, layer).unwrap()
}

fn firmware() -> Firmware {
    Firmware::new(0x5046, Some(7))
}

fn read(keyboard: &Simulator, scope: Scope) -> Snapshot {
    Keyboard::new(keyboard.clone())
        .read(scope, |_, _| {})
        .unwrap()
}

fn document(keyboard: &Simulator) -> Value {
    let node = Node {
        path: "/nonexistent/hidraw".into(),
        vendor_id: 0x320F,
        product_id: 0x5046,
        name: "test".into(),
        version: Some(7),
        port: "1".into(),
        collections: Vec::new(),
    };
    backup::document(&read(keyboard, Scope::Backup), &node, ISO)
}

fn save(keyboard: &Simulator) -> Saved {
    Saved::parse(&document(keyboard)).unwrap()
}

fn compare(saved: &Saved, keyboard: &Simulator) -> Plan {
    let live = read(keyboard, Scope::Everything);
    plan(saved, Some(&live), ISO, firmware())
}

fn commands(plan: &Plan) -> Vec<Command> {
    plan.frames.iter().map(|f| f.command()).collect()
}

fn count(plan: &Plan, command: Command) -> usize {
    commands(plan).iter().filter(|c| **c == command).count()
}

fn write(keyboard: Simulator, plan: &Plan) -> Simulator {
    send(keyboard, &plan.frames)
}

fn send(keyboard: Simulator, frames: &[Frame]) -> Simulator {
    let mut keyboard = Keyboard::new(keyboard);
    keyboard.write(frames, |_, _| {}).unwrap();
    let keyboard = keyboard.into_transport();
    assert_eq!(keyboard.lost, [0u8; 0]);
    keyboard
}

/// Something different in every kind of data, in several slots.
fn rich() -> Simulator {
    let mut keyboard = Simulator::new();
    keyboard.active = slot(2, 2);
    keyboard.caps = 1;
    keyboard.macros[7][..9].copy_from_slice(&[0x80, 20, 4, 0, 20, 4, 0, 0, 0]);
    for place in [slot(1, 1), slot(3, 1)] {
        let stored = keyboard.slot(place);
        (stored.keymap[9], stored.keymap[129]) = (5, 7);
        stored.modes[18..20].fill(0xFF);
    }
    let stored = keyboard.slot(slot(2, 2));
    (stored.keymap[60], stored.keymap[180]) = (0xE3, 0x17);
    stored.record[2..5].copy_from_slice(&[7, 1, 1]);
    (stored.record[6], stored.record[7]) = (10, 8);
    let light = [0xFF, 60, 0, 0, 255];
    stored.colours.iter_mut().for_each(|page| page.fill(0));
    stored.colours[1][100..105].copy_from_slice(&light);
    keyboard
}

fn assert_same(left: &Simulator, right: &Simulator) {
    assert_eq!(left.active, right.active);
    assert_eq!(left.caps, right.caps);
    for (left, right) in left.slots.iter().zip(&right.slots) {
        assert_eq!(left.keymap, right.keymap);
        assert_eq!(left.record, right.record);
    }
}

#[test]
fn an_equal_keyboard_needs_nothing() {
    let keyboard = rich();
    assert_eq!(compare(&save(&keyboard), &keyboard), Plan::default());
}

#[test]
fn everything_comes_back() {
    let saved = save(&rich());
    let work = compare(&saved, &Simulator::new());
    assert_eq!(work.left_out, [""; 0]);
    let keyboard = write(Simulator::new(), &work);
    assert_same(&keyboard, &rich());
    assert_eq!(keyboard.macros[7][..6], rich().macros[7][..6]);
    let colours = |mut keyboard: Simulator| keyboard.slot(slot(2, 2)).colours.clone();
    assert_eq!(colours(keyboard.clone()), colours(rich()));
    // Both slots play the macro, but it is written once.
    assert_eq!(count(&work, Command::MacroData), 1);
    assert_eq!(compare(&saved, &keyboard), Plan::default());
}

#[test]
fn only_what_differs_is_written() {
    let mut keyboard = rich();
    let stored = keyboard.slot(slot(1, 1));
    (stored.keymap[60], stored.keymap[180]) = (3, 1);
    let work = compare(&save(&rich()), &keyboard);
    let place = "profile 1, layer 1: key functions and their macros";
    assert_eq!(work.changes, [place]);
    assert_eq!(commands(&work), [Command::Keymap, Command::Commit]);
    assert_same(&write(keyboard, &work), &rich());
}

#[test]
fn a_changed_macro_is_found_behind_an_equal_key() {
    let mut keyboard = rich();
    keyboard.macros[7][2] = 5;
    keyboard.macros[7][5] = 5;
    let work = compare(&save(&rich()), &keyboard);
    // The key maps and repeat modes are the same, so they are not written again.
    assert_eq!(commands(&work), [Command::MacroData, Command::Commit]);
    let keyboard = write(keyboard, &work);
    assert_eq!(keyboard.macros[7][..6], rich().macros[7][..6]);
}

#[test]
fn colour_and_speed_of_effects_are_not_touched() {
    let mut keyboard = Simulator::new();
    for stored in &mut keyboard.slots {
        stored.effect = (1..=10).collect();
    }
    let work = compare(&save(&rich()), &keyboard);
    assert!(work.frames.iter().all(|f| f.command() != Command::Effect));
    let effects = |keyboard: &Simulator| -> Vec<Vec<u8>> {
        keyboard.slots.iter().map(|s| s.effect.clone()).collect()
    };
    assert_eq!(effects(&write(keyboard.clone(), &work)), effects(&keyboard));
}

/// Power was lost while the sector with the settings of all slots was erased.
#[test]
fn lost_settings_are_repaired_before_a_slot_is_selected() {
    let saved = save(&rich());
    let mut keyboard = Simulator::new();
    keyboard.caps = 0xFF;
    keyboard
        .slots
        .iter_mut()
        .for_each(|slot| slot.record.fill(0xFF));
    assert!(
        Keyboard::new(keyboard.clone())
            .read(Scope::Overview, |_, _| {})
            .is_err()
    );

    // What the message advises: `light static`.
    let mut settings = Settings::default();
    settings.slot_mut(Slot::default()).lighting = Some(Lighting::default());
    let frames = sequence::lighting(&settings, Slot::default()).unwrap();
    let mut keyboard = send(keyboard, &frames);

    let work = compare(&saved, &keyboard);
    for frame in &work.frames {
        keyboard = send(keyboard, std::slice::from_ref(frame));
        let active = keyboard.active;
        assert!(keyboard.slot(active).record[2] <= 18, "{frame:?}");
    }
    assert_eq!(compare(&saved, &keyboard).frames, []);
    let mut expected = rich();
    for (now, then) in keyboard.slots.iter().zip(&mut expected.slots) {
        assert_eq!(now.keymap, then.keymap);
        // Byte 5 has no meaning and stays erased.
        assert_eq!(now.record[..5], then.record[..5]);
        assert_eq!(now.record[6..8], then.record[6..8]);
    }
}

#[test]
fn unknown_values_are_named_and_left_alone() {
    let mut old = rich();
    // An unknown function, a fixed number of repeats, an unknown effect.
    old.slot(slot(1, 2)).keymap[60] = 6;
    old.slot(slot(3, 1)).modes[18..20].copy_from_slice(&[0, 5]);
    old.slot(slot(1, 3)).record[2] = 77;
    old.macros[9] = old.macros[7].clone();
    let saved = save(&old);
    // They are no problem while the keyboard has the same ones.
    let unused = "macros that no key plays: 9";
    let same = compare(&saved, &old);
    assert_eq!((same.frames.len(), same.left_out), (0, vec![unused.into()]));

    let work = compare(&saved, &Simulator::new());
    let keyboard = write(Simulator::new(), &work);
    let text = work.left_out.join("\n");
    for expected in [
        "profile 1, layer 2: key functions",
        "profile 1, layer 3: effect",
        "profile 3, layer 1: key functions",
        unused,
    ] {
        assert!(text.contains(expected), "{text}");
    }
    let factory = Simulator::new();
    for place in [slot(1, 2), slot(1, 3), slot(3, 1)] {
        let (mut now, mut then) = (keyboard.clone(), factory.clone());
        assert_eq!(now.slot(place).keymap, then.slot(place).keymap);
        assert_eq!(now.slot(place).record[2], then.slot(place).record[2]);
    }
    assert_eq!(compare(&saved, &keyboard).frames, []);
}

#[test]
fn without_a_read_everything_is_planned() {
    let work = plan(&save(&rich()), None, ISO, firmware());
    assert_eq!(count(&work, Command::Keymap), 9);
    assert_eq!(count(&work, Command::Properties), 9);
    assert_same(&write(Simulator::new(), &work), &rich());
}

#[test]
fn damaged_files_are_refused() {
    let good = document(&rich());
    assert!(Saved::parse(&good).is_ok());
    let refused = |change: &dyn Fn(&mut Value), reason: &str| {
        let mut bad = good.clone();
        change(&mut bad);
        let error = Saved::parse(&bad).unwrap_err();
        assert!(error.contains(reason), "{error}");
    };
    refused(&|d| d["format"] = json!("other"), "not a backup");
    refused(&|d| d["version"] = json!(2), "format 2");
    refused(
        &|d| d["keyboard"]["product_id"] = json!("+046"),
        "which keyboard",
    );
    refused(
        &|d| drop(d["raw"].as_array_mut().unwrap().pop()),
        "304 of 305",
    );
    refused(&|d| d["raw"].as_array_mut().unwrap().swap(3, 4), "answer 4");
    refused(&|d| d["raw"][5]["page"] = json!(2), "answer 6");
    let hex = |d: &Value, at: usize| d["raw"][at]["answer"].as_str().unwrap().to_owned();
    refused(
        &|d| d["raw"][9]["answer"] = json!(hex(d, 9)[2..]),
        "answer 10",
    );
    refused(
        &|d| d["raw"][9]["answer"] = json!(hex(d, 9).replace("00", "0ö")),
        "answer 10",
    );
    refused(
        &|d| d["raw"][0]["answer"] = json!(hex(d, 0).replace("0202", "0909")),
        "make no sense",
    );
    refused(
        &|d| d["raw"][0]["answer"] = json!(hex(d, 0).replace("0202", "0101")),
        "contradict",
    );
    assert!(Saved::parse(&json!([])).is_err());
}

/// Only slot 1/1 was repaired, and the backup has no usable brightness for the
/// slot that it had active.
#[test]
fn a_slot_without_a_valid_effect_is_never_selected() {
    let mut old = rich();
    old.slot(slot(2, 2)).record[7] = 100;
    let mut keyboard = Simulator::new();
    for stored in &mut keyboard.slots[1..] {
        stored.record.fill(0xFF);
    }
    let work = compare(&save(&old), &keyboard);
    assert!(work.left_out.contains(&"active: profile 2, layer 2".into()));
    let keyboard = write(keyboard, &work);
    assert_eq!(keyboard.active, slot(1, 1));
    assert_eq!(compare(&save(&old), &keyboard).frames, []);
}

#[test]
fn options_without_a_frame_are_not_announced() {
    let (mut old, mut keyboard) = (rich(), rich());
    old.slot(slot(1, 2)).record[7] = 100;
    keyboard.slot(slot(1, 2)).record[7] = 100;
    keyboard.slot(slot(1, 2)).record[2] = 5;
    let work = compare(&save(&old), &keyboard);
    assert_eq!(work.changes, [""; 0]);
    assert_eq!(work.left_out, ["profile 1, layer 2: effect"]);
}

#[test]
fn a_skipped_slot_with_the_same_macro_is_named_and_does_no_harm() {
    let mut old = rich();
    old.slot(slot(1, 2)).keymap[60] = 6;
    // A repeat mode for a key without a macro has no meaning.
    old.slot(slot(1, 1)).modes[40] = 1;
    let mut keyboard = Simulator::new();
    let stored = keyboard.slot(slot(1, 2));
    (stored.keymap[9], stored.keymap[129]) = (5, 7);
    stored.modes[18..20].copy_from_slice(&[0, 5]);
    keyboard.macros[7][..9].copy_from_slice(&[0x80, 20, 5, 0, 20, 5, 0, 0, 0]);
    let saved = save(&old);
    let work = compare(&saved, &keyboard);
    let text = "macro 7, which profile 1, layer 2 plays too";
    assert!(work.changes.contains(&text.into()), "{work:?}");
    let keyboard = write(keyboard, &work);
    assert_eq!(compare(&saved, &keyboard).frames, []);
}

#[test]
fn a_delay_of_zero_counts_as_restored() {
    let mut old = rich();
    old.macros[7][4] = 0;
    let saved = save(&old);
    let keyboard = write(Simulator::new(), &compare(&saved, &Simulator::new()));
    assert_eq!(keyboard.macros[7][4], 1);
    assert_eq!(compare(&saved, &keyboard), Plan::default());
}

#[test]
fn values_that_nobody_knows_are_named() {
    // Same unknown bytes on both sides, but the frame has to carry something.
    let (mut old, mut keyboard) = (rich(), rich());
    for simulator in [&mut old, &mut keyboard] {
        let record = &mut simulator.slot(slot(1, 2)).record;
        (record[3], record[9]) = (2, 255);
    }
    keyboard.slot(slot(1, 2)).record[7] = 3;
    let live = read(&keyboard, Scope::Everything);
    let new = Firmware::new(0x5046, Some(0x17));
    let work = plan(&save(&old), Some(&live), ISO, new);
    let text = "profile 1, layer 2: brightness, Win lock (factory value), \
                input latency (factory value)";
    assert_eq!(work.changes, [text]);

    // Firmware 0007 takes no latency, and a damaged brightness cannot be used.
    let mut old = rich();
    old.slot(slot(1, 2)).record[9] = 2;
    old.slot(slot(1, 3)).record[6] = 100;
    let work = compare(&save(&old), &rich());
    assert_eq!(work.frames, []);
    let text = work.left_out.join("\n");
    assert!(text.contains("layer 2: input latency (this"), "{text}");
    assert!(text.contains("layer 3: key colour brightness"), "{text}");
}

#[test]
fn a_dry_run_includes_slots_with_lost_options() {
    let mut old = rich();
    let stored = old.slot(slot(1, 2));
    stored.record.fill(0xFF);
    (stored.keymap[60], stored.keymap[180]) = (3, 1);
    let work = plan(&save(&old), None, ISO, firmware());
    assert_eq!(count(&work, Command::Keymap), 9);
}

#[test]
fn own_macros_move_out_of_the_way() {
    let own = |id, usage| Macro {
        id,
        name: "Signature".into(),
        repeat: RepeatMode::Once,
        events: [true, false]
            .map(|pressed| MacroEvent {
                usage,
                pressed,
                delay_ms: 20,
            })
            .to_vec(),
    };
    let mut before = Settings::default();
    before.macros = vec![own(7, 9), own(1, 9)];
    let mut after = before.clone();
    save(&rich()).remember(&mut after, ISO);
    keep_own_macros(&before, &mut after);
    let names: Vec<(u8, &str, u8)> = after
        .macros
        .iter()
        .map(|m| (m.id, m.name.as_str(), m.events[0].usage))
        .collect();
    assert_eq!(
        names,
        [(7, "macro 7", 4), (1, "Signature", 9), (2, "Signature", 9)]
    );
}

/// A keyboard in some state, often with values that make no sense.
fn invented(seed: u64) -> Simulator {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut below = move |limit: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        u8::try_from((state >> 20) % limit).unwrap()
    };
    let mut keyboard = Simulator::new();
    // Slow, so that a frame that comes too early damages something.
    keyboard.erase = 100;
    keyboard.active = slot(1 + below(3), 1 + below(3));
    keyboard.caps = below(2);
    for id in 1..4 {
        let usage = 4 + below(3);
        let data = [0x80, below(3), usage, 0, below(3), usage, 0, 0, 0];
        keyboard.macros[id][..9].copy_from_slice(&data);
    }
    let active = keyboard.active;
    for place in Slot::all() {
        let damaged = place != active && below(5) == 0;
        let stored = keyboard.slot(place);
        for offset in [2, 3, 4, 6, 7, 8, 9] {
            if below(3) == 0 {
                stored.record[offset] = match offset {
                    2 => below(19),
                    3 | 4 => below(2),
                    8 => below(3),
                    9 => 2 + below(15),
                    _ => below(21),
                };
            }
            if below(12) == 0 && (place != active || offset > 4) {
                stored.record[offset] = 100 + below(100);
            }
        }
        if damaged {
            stored.record.fill(0xFF);
        }
        for _ in 0..below(3) {
            let index = [1, 9, 60][usize::from(below(3))];
            let (kind, value) =
                [(5, 1 + below(3)), (0xE3, 0x17), (6, 12), (5, 1)][usize::from(below(4))];
            (stored.keymap[index], stored.keymap[120 + index]) = (kind, value);
            let mode = [[0, 0], [0xFF, 0xFF], [0, 5]][usize::from(below(9).saturating_sub(6))];
            stored.modes[2 * index..2 * index + 2].copy_from_slice(&mode);
        }
        if below(3) == 0 {
            stored.colours[1][100..105].copy_from_slice(&[0xFF, 60, below(9), 0, 255]);
        }
    }
    keyboard
}

#[test]
fn any_backup_fits_on_any_keyboard() {
    let check = |seed: u64| {
        let saved = save(&invented(seed));
        let start = invented(seed + 5000);
        for version in [7, 0x17] {
            let firmware = Firmware::new(0x5046, Some(version));
            let mut keyboard = start.clone();
            let plan = |keyboard: &Simulator| {
                let live = read(keyboard, Scope::Everything);
                plan(&saved, Some(&live), ISO, firmware)
            };
            let work = plan(&keyboard);
            assert_eq!(work.frames.is_empty(), work.changes.is_empty(), "{seed}");
            for frame in &work.frames {
                keyboard = send(keyboard, std::slice::from_ref(frame));
                let active = keyboard.active;
                assert!(keyboard.slot(active).record[2] <= 18, "{seed} {frame:?}");
            }
            // In one go, without a pause between the frames, it has to be the same.
            assert!(
                write(start.clone(), &work).slots == keyboard.slots,
                "{seed}"
            );
            let again = plan(&keyboard);
            assert_eq!((again.frames, again.changes), (vec![], vec![]), "{seed}");
        }
    };
    std::thread::scope(|scope| {
        for first in 0..4 {
            scope.spawn(move || (first..160).step_by(4).for_each(check));
        }
    });
}

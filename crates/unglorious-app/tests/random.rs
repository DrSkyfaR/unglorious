//! Long random sessions: whatever happens, the keyboard ends up with what the
//! editor showed, and nothing else.

mod common;

use common::{Bench, slot};
use gmmk_proto::{
    Action, Effect, Firmware, KeyLight, Rgb, Slot, lighting::ColourChoice, options::speed_to_wire,
};
use unglorious_app::{
    Editor, Notice, State,
    catalog::{KeyGroup, Letters, actions},
    demo::Scenario,
};

/// Small xorshift generator: the same numbers in every run.
struct Random(u64);

impl Random {
    fn below(&mut self, end: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as usize % end
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }

    fn colour(&mut self) -> Rgb {
        let mut byte = || self.below(256) as u8;
        Rgb(byte(), byte(), byte())
    }
}

fn edit(random: &mut Random, editor: &mut Editor) {
    let percent = random.below(101) as u8;
    let flag = random.below(2) == 0;
    let layout = editor.board().layout();
    // Refused changes are part of the test.
    let _ = match random.below(14) {
        0 | 1 => {
            let layer = random.below(3) as u8 + 1;
            editor.show(slot(random.below(3) as u8 + 1, layer));
            Ok(())
        }
        2 => {
            editor.set_effect(random.pick(Effect::ALL));
            Ok(())
        }
        3 => editor.set_colour(random.colour()),
        4 => editor.set_multicolour(flag),
        5 => editor.set_speed(percent),
        6 => {
            editor.set_brightness(percent);
            editor.set_key_brightness(percent);
            Ok(())
        }
        7 => {
            editor.set_win_lock(flag);
            editor.set_caps_indicator(!flag);
            editor.set_key_colours_shown(flag);
            Ok(())
        }
        8 | 9 => {
            let light = KeyLight {
                colour: random.colour(),
                brightness: percent,
                breathing: flag,
            };
            let leds = random.pick(&KeyGroup::ALL).leds(layout);
            editor.paint(&leds, (random.below(4) != 0).then_some(light))
        }
        10 | 11 => {
            let all: Vec<Action> = actions(Letters::Qwerty).iter().map(|e| e.action).collect();
            let action = random.pick(&all);
            let index = random.pick(
                layout
                    .keys()
                    .iter()
                    .map(|key| key.index)
                    .collect::<Vec<_>>()
                    .as_slice(),
            );
            editor.bind(index, (random.below(4) != 0).then_some(action))
        }
        12 => {
            if flag {
                editor.undo();
            } else {
                editor.redo();
            }
            Ok(())
        }
        _ => {
            if percent < 10 {
                editor.discard_all();
            } else if percent < 20 {
                editor.discard(editor.view());
            } else if percent < 30 {
                editor.erase_colours();
                editor.reset_keys();
            }
            Ok(())
        }
    };
}

/// Colour and speed go together, so the keyboard cannot get only one of them.
fn choose_missing(editor: &mut Editor) {
    let view = editor.view();
    for need in editor.needs() {
        editor.show(need.slot());
        if need.can_confirm() {
            editor.confirm(need);
        } else {
            editor.set_colour(Rgb(1, 2, 3)).unwrap();
        }
    }
    editor.show(view);
}

fn profiles(bench: &Bench) -> Vec<String> {
    (1..=3)
        .map(|p| bench.app.export_profile(p).unwrap())
        .collect()
}

type Lights = std::collections::BTreeMap<String, KeyLight>;

fn lights(value: &serde_json::Value) -> Lights {
    serde_json::from_value(value.clone()).unwrap()
}

/// Values that were unknown before the write appear afterwards, and a colour the
/// effect does not use cannot be stored. Everything else has to be equal.
fn assert_kept(before: &[String], after: &[String], seed: u64) {
    for (before, after) in before.iter().zip(after) {
        let parse = |text| serde_json::from_str::<serde_json::Value>(text).unwrap();
        let (before, after) = (parse(before), parse(after));
        for (layer, wanted) in before["layers"].as_object().unwrap() {
            let real = &after["layers"][layer];
            let effect: Effect = wanted["effect"].as_str().unwrap().parse().unwrap();
            let choice = effect.colour_choice();
            let firmware = Firmware::new(0x5046, Some(7));
            let has_speed = effect != Effect::Static && !firmware.has_fixed_speed(effect);
            let is_multi = wanted["multicolour"] == true;
            for (name, value) in wanted.as_object().unwrap() {
                let unused = match name.as_str() {
                    "colour" => choice == ColourChoice::None || is_multi,
                    "speed" => !has_speed,
                    "multicolour" => choice != ColourChoice::SingleOrMulti,
                    _ => false,
                };
                if name == "key_colours" {
                    let (a, b) = (lights(value), lights(&real[name]));
                    let same = a.iter().all(|(led, a)| b[led].looks_like(*a));
                    assert!(same && a.len() == b.len(), "seed {seed}: {layer}");
                    continue;
                }
                if name == "speed" && !unused && !real[name].is_null() {
                    // The keyboard has 20 steps.
                    let step = |v: &serde_json::Value| speed_to_wire(v.as_u64().unwrap() as u8);
                    assert_eq!(step(value), step(&real[name]), "seed {seed}: {layer}");
                    continue;
                }
                assert!(
                    unused || real[name] == *value,
                    "seed {seed}: {layer} {name} {value} {effect:?} {}",
                    real[name]
                );
            }
        }
    }
}

/// Colour and speed cannot be read back, so this looks into the keyboard.
fn assert_looks(bench: &Bench, seed: u64) {
    let settings = &bench.app.editor().unwrap().known().settings;
    for slot in Slot::all() {
        let lighting = settings.slot(slot).and_then(|v| v.lighting.as_ref());
        let real = bench.keyboard.with(|s| s.slot(slot).effect.clone());
        // Never written: the file is from before.
        if let Some(lighting) = lighting.filter(|_| real != [0; 10]) {
            let frame = lighting.effect_frame();
            // The keyboard does not use the brightness in the second byte.
            assert_eq!(
                (real[0], &real[2..]),
                (frame.as_bytes()[8], &frame.as_bytes()[10..18]),
                "seed {seed}: {slot:?}"
            );
        }
    }
}

#[test]
fn the_keyboard_always_gets_what_was_shown() {
    let mut failures = 0;
    for seed in 1..=60_u64 {
        let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut bench = Bench::ready(Scenario::Normal);
        for _ in 0..4 {
            for _ in 0..random.below(25) {
                edit(&mut random, bench.editor());
            }
            choose_missing(bench.editor());
            let unplug = random.below(2) == 0;
            let mut wanted = profiles(&bench);
            if random.below(3) == 0 {
                bench.keyboard.fail_after(random.below(12), unplug);
            }
            loop {
                match bench.write() {
                    Notice::Written { verified, .. } => {
                        assert!(verified, "seed {seed}");
                        break;
                    }
                    _ => failures += 1,
                }
                if unplug {
                    bench.until("gone", |app| app.status().state == State::NoDevice);
                    bench.keyboard.plug_in();
                    bench.until("back", |app| app.status().state == State::Ready);
                }
                // Some give up and take the changes back.
                if random.below(4) == 0 {
                    bench.editor().discard_all();
                }
                choose_missing(bench.editor());
                wanted = profiles(&bench);
            }
            assert!(!bench.editor().has_changes(), "seed {seed}");
            assert_looks(&bench, seed);
            let now = profiles(&bench);
            assert_kept(&wanted, &now, seed);
            assert_eq!(bench.keyboard.with(|s| s.lost.len()), 0);
            // Not needed any more, and the next round has its own.
            bench.keyboard.fail_after(usize::MAX, false);
        }
        let shown = profiles(&bench);
        let Bench {
            app,
            keyboard,
            directory,
        } = bench;
        drop(app);
        // Another start sees the same.
        let mut second = Bench::with(keyboard, directory);
        second.until("ready", |app| app.status().state == State::Ready);
        assert_kept(&shown, &profiles(&second), seed);
        assert_kept(&profiles(&second), &shown, seed);
    }
    assert!(failures > 5, "{failures}");
}

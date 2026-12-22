//! Only what is needed is sent, in the order of the sequences of the core.

mod common;

use common::{BLUE, ORANGE, board, editor, known_settings, light, slot};
use gmmk_proto::{
    Command::{self, *},
    Effect as Look, Frame, Slot,
};
use unglorious_app::{Editor, Known, Need, Part, Target};
use unglorious_core::{Settings, Shown, SlotSettings};

fn commands(editor: &Editor) -> Vec<Command> {
    let plan = editor.plan().unwrap();
    plan.frames.iter().map(Frame::command).collect()
}

#[test]
fn nothing_to_do_means_no_frames() {
    let mut editor = editor(known_settings());
    assert_eq!(commands(&editor), []);
    // Only the slot is switched.
    editor.show(slot(2, 1));
    assert!(editor.would_switch() && !editor.has_changes());
    assert_eq!(editor.plan().unwrap().frames, [Frame::commit(slot(2, 1))]);
}

#[test]
fn unchanged_parts_are_not_sent() {
    let mut editor = editor(known_settings());
    editor.set_brightness(50);
    // The sector of the effect is not touched.
    assert_eq!(commands(&editor), [Properties, Commit]);
    editor.set_colour(BLUE).unwrap();
    assert_eq!(commands(&editor), [Properties, Effect, Commit]);
    editor.discard_all();
    editor.paint(&[42], light(BLUE)).unwrap();
    assert_eq!(commands(&editor), [KeyLights, KeyLights, KeyLights, Commit]);
    editor.discard_all();
    editor.bind(60, Some("esc".parse().unwrap())).unwrap();
    assert_eq!(commands(&editor), [Keymap, Commit]);
    editor.discard_all();
    editor.set_caps_indicator(false);
    assert_eq!(commands(&editor), [Properties, Commit]);
}

#[test]
fn the_shown_slot_is_active_at_the_end() {
    let mut settings = known_settings();
    let values = settings.slot(Slot::default()).unwrap().clone();
    *settings.slot_mut(slot(3, 3)) = values.clone();
    *settings.slot_mut(slot(2, 1)) = values;
    let mut editor = editor(settings);
    editor.set_win_lock(true);
    editor.show(slot(3, 3));
    editor.bind(60, Some("esc".parse().unwrap())).unwrap();
    let ends = |editor: &Editor| {
        let frames = editor.plan().unwrap().frames;
        let place = |f: &Frame| (f.command(), f.as_bytes()[2], f.as_bytes()[3]);
        frames.iter().map(place).collect::<Vec<_>>()
    };
    assert_eq!(
        ends(&editor),
        [(Properties, 1, 1), (Keymap, 3, 3), (Commit, 3, 3)]
    );
    editor.show(Slot::default());
    assert_eq!(
        ends(&editor),
        [
            (Keymap, 3, 3),
            (Commit, 3, 3),
            (Properties, 1, 1),
            (Commit, 1, 1)
        ]
    );
    editor.show(slot(2, 1));
    let end = ends(&editor);
    assert_eq!(end.last(), Some(&(Commit, 2, 1)));
    assert_eq!(editor.plan().unwrap().settings.active, Some(slot(2, 1)));
}

/// After a first read: effect and brightness are known, colour and speed not.
fn read_only_overview() -> Settings {
    let mut settings = known_settings();
    let values = settings.slot_mut(Slot::default());
    *values = SlotSettings {
        lighting: None,
        shown: Some(Shown {
            effect: Look::Wave1,
            brightness: gmmk_proto::Level::MAX,
        }),
        ..values.clone()
    };
    settings
}

#[test]
fn an_unknown_colour_stays_on_the_keyboard() {
    let mut editor = editor(read_only_overview());
    editor.set_brightness(20);
    editor.set_effect(Look::Ripple);
    // The keyboard has colour and speed of each effect stored itself.
    assert_eq!(commands(&editor), [Properties, Commit]);
    let plan = editor.plan().unwrap();
    assert_eq!(plan.settings.slot(Slot::default()).unwrap().lighting, None);
    assert_eq!(plan.assumed, []);

    // The speed cannot go without a colour.
    editor.set_speed(80).unwrap();
    assert_eq!(editor.needs(), [Need::ChooseColour(Slot::default())]);
    editor.set_colour(ORANGE).unwrap();
    assert_eq!(commands(&editor), [Properties, Effect, Commit]);
    assert_eq!(editor.plan().unwrap().assumed, []);
}

#[test]
fn guesses_are_named() {
    let mut settings = read_only_overview();
    settings.caps_indicator = None;
    let mut editor = editor(settings);
    editor.set_colour(ORANGE).unwrap();
    let plan = editor.plan().unwrap();
    let targets: Vec<_> = plan.assumed.iter().map(|a| a.target).collect();
    // Zones and latency are ignored by this firmware and not worth a word.
    let speed = Target::Slot(Slot::default(), Part::Speed);
    assert_eq!(targets, [speed, Target::CapsIndicator]);
    let values = plan.settings.slot(Slot::default()).unwrap();
    assert_eq!((values.latency, values.zones), (None, None));

    let known = Known::from_file(editor.known().settings.clone());
    let mut new = Editor::new(board(0x17), known);
    new.set_win_lock(true);
    assert_eq!(new.plan().unwrap().assumed.len(), 3);
}

#[test]
fn an_effect_without_a_brightness_gets_the_full_one() {
    let mut editor = editor(Settings::default());
    editor.set_effect(Look::Glorious);
    let plan = editor.plan().unwrap();
    assert_eq!(plan.frames[0].as_bytes()[8], 20);
    let brightness = Target::Slot(Slot::default(), Part::Brightness);
    assert!(plan.assumed.iter().any(|a| a.target == brightness));
}

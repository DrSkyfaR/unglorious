//! Changes, undo and the sources of values, without any keyboard.

mod common;

use common::{BLUE, ORANGE, editor, known_settings, light, slot};
use gmmk_proto::{Action, Effect, Lighting, Rgb, Slot, Zones};
use unglorious_app::{
    Board, Change, Editor, Known, Need, Refusal, Source,
    catalog::{KeyGroup, Letters, actions},
};
use unglorious_core::Settings;

const CAPS: u8 = 60;
const FN: u8 = 109;

fn action(text: &str) -> Option<Action> {
    Some(text.parse().unwrap())
}

#[test]
fn every_value_says_where_it_comes_from() {
    let mut editor = editor(known_settings());
    assert_eq!(editor.effect().value, Some(Effect::Static));
    assert_eq!(editor.effect().source, Source::File);
    assert_eq!(editor.latency().source, Source::Unknown);
    editor.set_brightness(40);
    assert_eq!(
        (editor.brightness().value, editor.brightness().source),
        (Some(40), Source::Edited)
    );
    // Nothing is known about the other slots.
    editor.show(slot(2, 1));
    assert_eq!(editor.effect().value, None);
    assert_eq!(editor.effect().source, Source::Unknown);
    assert_eq!(editor.light(CAPS).value, None);
    assert_eq!(editor.action(CAPS).source, Source::Unknown);
    assert_eq!(editor.multicolour().source, Source::Unknown);
}

#[test]
fn a_change_back_is_no_change() {
    let mut editor = editor(known_settings());
    editor.set_brightness(40);
    editor.set_effect(Effect::Wave1);
    assert_eq!(
        editor.changes().of(Slot::default()),
        [Change::Effect, Change::Brightness]
    );
    editor.set_brightness(100);
    editor.set_effect(Effect::Static);
    assert!(editor.changes().is_empty());
    assert!(!editor.has_changes());
    // The factory function is not another function.
    editor.bind(CAPS, action("capslock")).unwrap();
    assert!(editor.changes().is_empty());
}

#[test]
fn undo_and_redo_go_through_all_slots() {
    let mut editor = editor(known_settings());
    editor.set_effect(Effect::Ripple);
    editor.show(slot(2, 3));
    editor.set_effect(Effect::Acid);
    editor.set_caps_indicator(false);
    assert!(!editor.can_redo());

    assert!(editor.undo());
    assert_eq!(editor.caps_indicator().value, Some(true));
    editor.show(slot(3, 3));
    assert!(editor.undo());
    // The place of the change is shown again.
    assert_eq!(editor.view(), slot(2, 3));
    assert_eq!(editor.effect().value, None);
    assert!(editor.undo());
    assert_eq!(editor.view(), slot(1, 1));
    assert_eq!(editor.effect().value, Some(Effect::Static));
    assert!(!editor.can_undo() && !editor.undo());

    assert!(editor.redo() && editor.redo() && editor.redo());
    assert!(!editor.can_redo() && !editor.redo());
    let changes = editor.changes();
    assert!(changes.caps_indicator);
    assert_eq!(changes.of(slot(1, 1)), [Change::Effect]);
    assert_eq!(changes.of(slot(2, 3)), [Change::Effect]);

    // Something new ends the way forward.
    editor.undo();
    editor.set_win_lock(true);
    assert!(!editor.can_redo());
}

#[test]
fn a_drag_is_one_step() {
    let mut editor = editor(known_settings());
    editor.begin_gesture();
    for led in [41, 42, 42, 43] {
        editor.paint(&[led], light(BLUE)).unwrap();
    }
    assert!(editor.can_undo());
    editor.end_gesture();
    editor.begin_gesture();
    for percent in (10..=60).rev() {
        editor.set_brightness(percent);
    }
    editor.end_gesture();
    // A click without a movement leaves nothing behind.
    editor.begin_gesture();
    editor.end_gesture();
    assert_eq!(
        editor.changes().of(Slot::default()),
        [Change::Brightness, Change::KeyColours(3)]
    );
    assert!(editor.undo());
    assert_eq!(editor.brightness().value, Some(100));
    assert!(editor.undo());
    assert!(editor.changes().is_empty() && !editor.can_undo());

    // Undo in the middle of a drag ends it.
    editor.begin_gesture();
    editor.paint(&[41], light(BLUE)).unwrap();
    assert!(editor.undo());
    assert!(editor.changes().is_empty());
}

#[test]
fn discarding_can_be_undone() {
    let mut editor = editor(known_settings());
    editor.set_colour(BLUE).unwrap();
    editor.show(slot(1, 2));
    editor.set_effect(Effect::Off);
    editor.rename_profile(1, "Work").unwrap();
    editor.discard(slot(1, 2));
    assert_eq!(editor.effect().value, None);
    assert_eq!(editor.changes().slots.len(), 1);
    editor.discard_all();
    assert!(editor.changes().is_empty());
    assert_eq!(editor.profile_name(1), "Work");
    assert!(editor.undo() && editor.undo());
    assert_eq!(editor.changes().slots.len(), 2);
}

#[test]
fn colours_fit_the_effect() {
    let mut editor = editor(known_settings());
    editor.set_multicolour(true).unwrap();
    assert_eq!(editor.changes().of(Slot::default()), [Change::Colour]);
    // The old colour comes back.
    editor.set_multicolour(false).unwrap();
    assert_eq!(editor.colour().value, Some(ORANGE));
    assert!(editor.changes().is_empty());

    editor.set_effect(Effect::Rainbow);
    assert_eq!(editor.multicolour().value, Some(true));
    assert!(editor.set_colour(BLUE).is_err());
    assert!(editor.set_multicolour(false).is_err());
    editor.set_effect(Effect::Breathing);
    assert!(editor.set_multicolour(true).is_err());
    assert_eq!(editor.colour().value, Some(ORANGE));
    editor.set_effect(Effect::Off);
    assert_eq!(editor.multicolour().value, Some(false));

    // Without an effect there is nothing to colour.
    editor.show(slot(3, 3));
    assert!(editor.set_colour(BLUE).is_err());
    assert!(editor.set_speed(10).is_err());
}

#[test]
fn an_effect_with_one_colour_shows_white_after_many() {
    let mut settings = known_settings();
    settings.slot_mut(Slot::default()).lighting = Some(Lighting {
        effect: Effect::Wave1,
        ..Lighting::default()
    });
    let mut editor = editor(settings);
    editor.set_effect(Effect::Breathing);
    assert_eq!(editor.colour().value, Some(Rgb(255, 255, 255)));
    let plan = editor.plan().unwrap();
    let lighting = plan
        .settings
        .slot(Slot::default())
        .unwrap()
        .lighting
        .clone();
    assert_eq!(lighting.unwrap().colour, Some(Rgb(255, 255, 255)));
}

#[test]
fn old_firmware_hides_what_it_ignores() {
    let mut old = editor(known_settings());
    assert!(!old.board().takes_latency());
    assert!(old.set_latency(2).is_err());
    assert!(old.set_zones(Zones::KeysOnly).is_err());
    assert!(old.changes().is_empty() && !old.can_undo());
    old.set_effect(Effect::Breathing);
    assert!(!old.has_speed() && old.set_speed(5).is_err());

    let new = Board {
        version: Some(0x17),
        ..old.board()
    };
    let mut new = Editor::new(new, Known::from_file(known_settings()));
    new.set_latency(2).unwrap();
    assert!(new.set_latency(3).is_err());
    new.set_zones(Zones::KeysOnly).unwrap();
    new.set_effect(Effect::Breathing);
    new.set_speed(5).unwrap();
    assert_eq!(
        new.changes().of(Slot::default()),
        [
            Change::Effect,
            Change::Speed,
            Change::Zones,
            Change::Latency
        ]
    );
}

#[test]
fn painting_and_groups() {
    let mut editor = editor(known_settings());
    editor.set_key_colours_shown(false);
    let layout = editor.board().layout();
    editor
        .paint(&KeyGroup::Wasd.leds(layout), light(BLUE))
        .unwrap();
    // Otherwise nobody would see the new colours.
    assert_eq!(editor.key_colours_shown().value, Some(true));
    editor
        .paint(&KeyGroup::SideLights.leds(layout), light(BLUE))
        .unwrap();
    assert_eq!(
        editor.changes().of(Slot::default()),
        [Change::KeyColours(4), Change::SideLights]
    );
    editor.paint(&[42], None).unwrap();
    assert_eq!(editor.light(42).value, Some(None));
    editor.erase_colours();
    assert!(editor.changes().is_empty());

    assert!(editor.paint(&[42, 19], light(BLUE)).is_err());
    assert_eq!(editor.light(42).value, Some(None));
    assert_eq!(KeyGroup::Everything.leds(layout).len(), 83 + 16);
    let sizes = KeyGroup::ALL.map(|group| group.leds(layout).len());
    assert_eq!(sizes[..6], [4, 4, 26, 10, 12, 9]);
}

#[test]
fn keys_accept_only_what_works() {
    let mut editor = editor(known_settings());
    editor.bind(CAPS, action("ctrl+c")).unwrap();
    editor.bind(0, action("disabled")).unwrap();
    assert_eq!(editor.changes().of(Slot::default()), [Change::Keys(2)]);
    editor.bind(0, None).unwrap();
    assert_eq!(editor.changes().of(Slot::default()), [Change::Keys(1)]);
    for (index, text) in [
        (FN, "a"),
        (200, "a"),
        (CAPS, "ctrl+numpad1"),
        (CAPS, "macro:9"),
    ] {
        assert!(editor.bind(index, action(text)).is_err(), "{index} {text}");
    }
    assert!(editor.bind(FN, None).is_err());
    for entry in actions(Letters::Qwertz) {
        editor.check_action(CAPS, entry.action).unwrap();
    }
    editor.reset_keys();
    assert!(editor.changes().is_empty());
}

#[test]
fn unknown_data_has_to_be_confirmed() {
    let mut editor = editor(Settings::default());
    editor.paint(&[42], light(BLUE)).unwrap();
    editor.bind(CAPS, action("esc")).unwrap();
    editor.set_win_lock(true);
    let view = Slot::default();
    let (keys, colours) = (Need::ReplaceKeys(view), Need::ReplaceKeyColours(view));
    let effect = Need::ChooseEffect(view);
    assert_eq!(editor.needs(), [effect, colours, keys]);
    assert!(matches!(editor.plan(), Err(Refusal::Needs(_))));

    // Agreeing is not enough where a choice is missing.
    for need in [keys, colours, effect] {
        editor.confirm(need);
    }
    assert_eq!(editor.needs(), [effect]);
    editor.set_effect(Effect::Static);
    assert_eq!(editor.needs(), []);
    let plan = editor.plan().unwrap();
    let values = plan.settings.slot(view).unwrap();
    assert_eq!(values.keys.as_ref().unwrap().len(), 1);
    assert_eq!(values.key_lights.as_ref().unwrap().iter().count(), 1);
    // Discarding takes the agreement back.
    editor.discard_all();
    editor.bind(CAPS, action("esc")).unwrap();
    assert_eq!(editor.needs(), [keys]);
}

#[test]
fn replacing_everything_needs_no_question() {
    let mut editor = editor(Settings::default());
    editor.reset_keys();
    editor.erase_colours();
    assert_eq!(editor.needs(), []);
    assert_eq!(editor.plan().unwrap().groups.len(), 2);
}

#[test]
fn names_are_checked() {
    let mut editor = editor(known_settings());
    editor.rename_profile(2, "  Spielen ").unwrap();
    assert_eq!(editor.profile_name(2), "Spielen");
    assert!(editor.rename_profile(4, "x").is_err());
    assert!(editor.rename_profile(1, "a\nb").is_err());
    assert!(editor.rename_profile(1, &"ä".repeat(33)).is_err());
    editor.rename_profile(1, &"ä".repeat(32)).unwrap();
    // A name is nothing the keyboard has to get.
    assert!(!editor.has_changes());
    assert!(editor.undo() && editor.undo());
    assert_eq!(editor.profile_name(2), "");
}

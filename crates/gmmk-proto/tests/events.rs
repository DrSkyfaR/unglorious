//! Input reports as documented in section 8 of `gmmk-pro-firmware-behaviour.md`.

use gmmk_proto::{
    Effect, Event, Level, Reading, Rgb, Slot,
    event::{EffectColour, Origin},
};

fn raw(bytes: [u8; 8]) -> [u8; 9] {
    let mut report = [4; 9];
    report[1..].copy_from_slice(&bytes);
    report
}

fn parse(bytes: [u8; 8]) -> Event {
    Event::parse(&raw(bytes)).unwrap()
}

#[test]
fn slot_event_tells_who_caused_it() {
    let event = |origin, code| {
        assert_eq!(
            parse([0xF1, 2, 3, 7, 1, 0, 0, code]),
            Event::SlotSelected {
                slot: Slot::new(2, 3).unwrap(),
                effect: Reading::Known(Effect::Static),
                win_lock: Reading::Known(true),
                key_colours: Reading::Known(false),
                caps_indicator: Reading::Known(true),
                origin,
            }
        );
    };
    event(Reading::Known(Origin::Host), 1);
    event(Reading::Known(Origin::Keyboard), 2);
    event(Reading::Raw { raw: 9 }, 9);
}

#[test]
fn lighting_event_has_the_new_values() {
    let slot = Slot::new(1, 2).unwrap();
    assert_eq!(
        parse([0xF2, 1, 2, 2, 20, 10, 0, 0]),
        Event::LightingChanged {
            slot,
            effect: Reading::Known(Effect::Wave1),
            speed: Reading::Known(0),
            brightness: Reading::Known(Level::from_percent(50)),
        }
    );
    assert_eq!(
        parse([0xF2, 1, 2, 19, 50, 21, 0, 0]),
        Event::LightingChanged {
            slot,
            effect: Reading::Raw { raw: 19 },
            speed: Reading::Raw { raw: 50 },
            brightness: Reading::Raw { raw: 21 },
        }
    );
}

#[test]
fn keys_and_acknowledgements() {
    let launch = |index, pressed| Event::LaunchKey { index, pressed };
    assert_eq!(parse([0xF7, 0x83, 0, 0, 0, 0, 0, 0]), launch(60, true));
    assert_eq!(parse([0xF7, 0x03, 0, 0, 0, 0, 0, 0]), launch(60, false));
    assert_eq!(
        parse([0xF8, 0x81, 0xAA, 0, 0, 0, 0, 0]),
        Event::Acknowledged { command: 0x81 }
    );
    assert_eq!(
        parse([0xF8, 0x80, 14, 0, 0, 0, 0, 0]),
        Event::KeyPressed { index: 14 }
    );
}

#[test]
fn colour_and_direction() {
    let colour = |index, colour| {
        assert_eq!(
            parse([0xF9, 7, index, 1, 2, 3, 0, 0]),
            Event::ColourChanged {
                effect: Reading::Known(Effect::Static),
                colour,
            }
        );
    };
    colour(0, EffectColour::Single(Rgb(1, 2, 3)));
    colour(1, EffectColour::Multicolour);
    colour(9, EffectColour::Preset(9));
    assert_eq!(
        parse([0xFA, 2, 1, 0, 0, 0, 0, 0]),
        Event::DirectionChanged {
            effect: Reading::Known(Effect::Wave1),
            reversed: Reading::Known(true),
        }
    );
}

#[test]
fn nonsense_stays_raw() {
    for bytes in [
        [0xF1, 9, 1, 0, 0, 0, 0, 1],
        [0xF2, 0, 0, 0, 0, 0, 0, 0],
        [0xF7, 0xFF, 0x13, 0, 0, 0, 0, 0],
        [0xF8, 0x81, 20, 0, 0, 0, 0, 0],
        [0xF8, 50, 1, 0, 0, 0, 0, 0],
        [0xF3, 1, 2, 3, 4, 5, 6, 7],
    ] {
        assert_eq!(parse(bytes), Event::Unknown(raw(bytes)));
    }
    assert_eq!(Event::parse(&[5, 0xF1, 1, 1, 0, 0, 0, 0, 1]), None);
    assert_eq!(Event::parse(&[4, 0xF1, 1, 1]), None);
    assert_eq!(Event::parse(&[]), None);
}

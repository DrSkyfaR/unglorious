//! Read requests and their answers, from section 2 of
//! `gmmk-pro-firmware-behaviour.md`.

use gmmk_proto::{
    reading::Page,
    state::{
        ActiveState, Assigned, KeymapState, LightState, MacroModes, SlotTable, key_lights,
        macro_events,
    },
    *,
};

fn slot(profile: u8, layer: u8) -> Slot {
    Slot::new(profile, layer).unwrap()
}

/// What the keyboard returns for a query with the given data from offset 8.
fn received(query: Query, data: &[u8]) -> [u8; 256] {
    let mut bytes = *ReadRequest::new(query).as_bytes();
    bytes[0] = 0;
    bytes[4..8].fill(0);
    bytes[8..8 + data.len()].copy_from_slice(data);
    bytes
}

fn answer(query: Query, data: &[u8]) -> Answer {
    match ReadRequest::new(query).check(&received(query, data)) {
        Reply::Complete(answer) => answer,
        other => panic!("{other:?}"),
    }
}

#[test]
fn requests() {
    let colours = Query::KeyLights(slot(3, 1), Page::Third);
    for (query, head) in [
        (Query::Active, [7, 0x81, 1, 1, 0x5A, 0]),
        (Query::Keymap(slot(2, 3)), [7, 0x83, 2, 3, 0x5A, 0]),
        (Query::MacroModes(slot(1, 2)), [7, 0x84, 1, 2, 0x5A, 0]),
        (Query::MacroData(200), [7, 0x85, 200, 1, 0x5A, 0]),
        (colours, [7, 0x86, 3, 1, 0x5A, 2]),
        (Query::Slots, [7, 0x87, 1, 1, 0x5A, 0]),
        (Query::PollingRate, [7, 0x88, 1, 1, 0x5A, 0]),
    ] {
        let request = ReadRequest::new(query);
        assert_eq!(request.as_bytes().len(), 256);
        assert_eq!(request.as_bytes()[..6], head);
        assert!(request.as_bytes()[6..].iter().all(|byte| *byte == 0));
    }
}

#[test]
fn only_a_finished_answer_to_this_request_counts() {
    let request = ReadRequest::new(Query::Active);
    let good = received(Query::Active, &[1, 1]);
    assert!(matches!(request.check(&good), Reply::Complete(_)));
    // The firmware clears byte 0 too early, so it must not matter.
    let mut led_report = good;
    led_report[0] = 2;
    assert!(matches!(request.check(&led_report), Reply::Complete(_)));

    let mut unfinished = good;
    unfinished[4] = 0x5A;
    let mut other_slot = good;
    other_slot[3] = 2;
    let old_write = *Frame::commit(slot(1, 1)).as_bytes();
    for bytes in [
        *request.as_bytes(),
        unfinished,
        other_slot,
        old_write,
        [0; 256],
    ] {
        assert_eq!(request.check(&bytes), Reply::NotReady);
    }
    for length in [0, 1, 255] {
        assert_eq!(request.check(&good[..length]), Reply::Short);
    }
}

#[test]
fn active_state_is_strict() {
    let parse = |data: [u8; 6]| ActiveState::parse(&answer(Query::Active, &data));
    let state = parse([2, 3, 18, 1, 0, 1]).unwrap();
    assert_eq!(state.slot, slot(2, 3));
    assert_eq!(state.effect, Effect::Surmount);
    assert!(state.win_lock && !state.key_colours && !state.caps_indicator);
    for bad in [
        [0, 0, 0, 0, 0, 0],
        [4, 1, 0, 0, 0, 0],
        [1, 4, 0, 0, 0, 0],
        [1, 1, 19, 0, 0, 0],
        [1, 1, 0, 2, 0, 0],
        [1, 1, 0, 0, 2, 0],
        [1, 1, 0, 0, 0, 2],
        [0xFF; 6],
    ] {
        assert!(parse(bad).is_err(), "{bad:?}");
    }
    let wrong = answer(Query::Slots, &[1, 1]);
    assert!(ActiveState::parse(&wrong).is_err());
}

/// Nine records as the firmware keeps them.
fn table() -> Vec<u8> {
    let mut data = Vec::new();
    for slot in Slot::all() {
        let head = [slot.profile(), slot.layer(), 7, 1, 1, 0, 20, 10, 2, 8];
        data.extend(head);
        data.extend([0; 6]);
    }
    data.resize(151, 0);
    data
}

#[test]
fn slot_table() {
    let mut data = table();
    data[150] = 1;
    // Profile 1, layer 2 has values nobody knows, layer 3 is erased.
    data[18..26].copy_from_slice(&[19, 2, 3, 0, 21, 255, 3, 17]);
    data[32..48].fill(0xFF);
    let table = SlotTable::parse(&answer(Query::Slots, &data)).unwrap();
    assert_eq!(table.caps_indicator, Reading::Known(false));

    let last = table.get(slot(3, 3)).unwrap();
    assert_eq!(last.effect, Reading::Known(Effect::Static));
    assert_eq!(last.brightness, Reading::Known(Level::from_percent(50)));
    assert_eq!(last.key_brightness, Reading::Known(Level::MAX));
    assert_eq!(last.zones, Reading::Known(Zones::SidesOnly));
    assert_eq!(last.latency.known().unwrap().millis(), 8);
    assert_eq!(last.win_lock, Reading::Known(true));

    let odd = table.get(slot(1, 2)).unwrap();
    assert_eq!(odd.effect, Reading::Raw { raw: 19 });
    assert_eq!(odd.win_lock, Reading::Raw { raw: 2 });
    assert_eq!(odd.key_colours, Reading::Raw { raw: 3 });
    assert_eq!(odd.key_brightness, Reading::Raw { raw: 21 });
    assert_eq!(odd.brightness, Reading::Raw { raw: 255 });
    assert_eq!(odd.zones, Reading::Raw { raw: 3 });
    assert_eq!(odd.latency, Reading::Raw { raw: 17 });
    assert!(table.get(slot(1, 3)).is_none());
}

#[test]
fn a_table_with_other_slots_is_refused() {
    let mut data = table();
    data[16] = 2;
    assert!(SlotTable::parse(&answer(Query::Slots, &data)).is_err());
    assert!(SlotTable::parse(&answer(Query::Slots, &[0; 151])).is_err());
}

fn factory() -> Vec<u8> {
    let frame = Keymap::factory(Layout::Iso).frame(slot(1, 1));
    frame.as_bytes()[8..248].to_vec()
}

#[test]
fn keymap_shows_only_changes() {
    let read = |data: &[u8]| {
        let answer = answer(Query::Keymap(slot(1, 1)), data);
        KeymapState::parse(&answer).unwrap()
    };
    let mut data = factory();
    assert!(read(&data).changes(Layout::Iso).is_empty());
    // Type 1 and 2 are the same to the keyboard; Fn is a fixed position.
    data[80] = 1;
    (data[109], data[120 + 109]) = (3, 2);
    assert!(read(&data).changes(Layout::Iso).is_empty());

    for (index, kind, value) in [(60, 0xE3, 0x17), (14, 6, 1), (1, 5, 9)] {
        data[index] = kind;
        data[120 + index] = value;
    }
    let keymap = read(&data);
    let mut changes: Vec<_> = keymap
        .changes(Layout::Iso)
        .into_iter()
        .map(|(key, action)| (key.index, action))
        .collect();
    changes.sort_by_key(|(index, _)| *index);
    assert_eq!(
        changes,
        [
            (1, Assigned::Known(Action::Macro(9))),
            (14, Assigned::Raw { kind: 6, value: 1 }),
            (60, Assigned::Known("ctrl+shift+t".parse().unwrap())),
        ]
    );
    assert_eq!(keymap.macros().collect::<Vec<_>>(), [9]);
}

#[test]
fn macros() {
    let read = |data: &[u8]| macro_events(&answer(Query::MacroData(1), data)).unwrap();
    let events = read(&[0x81, 0x00, 0x0B, 0x00, 0x01, 0x0B, 0, 0, 0, 0x80, 1, 4]);
    let events = events.unwrap();
    assert_eq!(events.len(), 2);
    assert!(events[0].pressed && !events[1].pressed);
    assert_eq!((events[0].delay_ms, events[1].delay_ms), (256, 1));
    assert_eq!(read(&[]), Some(Vec::new()));
    assert_eq!(read(&[0xFF; 248]), None);
    // Without an end mark, reading stops at the end of the data.
    assert_eq!(read(&[1; 248]).unwrap().len(), 82);

    let modes = answer(Query::MacroModes(slot(1, 1)), &[0, 1, 0xFF, 0xFF, 1, 2]);
    let modes = MacroModes::parse(&modes).unwrap();
    let mode = |index| modes.get(index);
    assert_eq!(
        [mode(0), mode(1), mode(2)],
        [Some(1), Some(0xFFFF), Some(258)]
    );
    assert_eq!(modes.get(120), None);
}

#[test]
fn colours_survive_the_way_through_the_keyboard() {
    let mut lights = KeyLights::default();
    for (led, breathing) in [(0, false), (38, true), (40, false), (93, true)] {
        let light = KeyLight {
            colour: Rgb(led, 2, 3),
            brightness: 100,
            breathing,
        };
        lights.set(Layout::Iso, led, Some(light)).unwrap();
    }
    let frames = lights.frames(Layout::Iso, slot(1, 1), Level::MAX);
    let mut read = Vec::new();
    for (frame, page) in frames.unwrap().iter().zip(Page::ALL) {
        let query = Query::KeyLights(slot(1, 1), page);
        read.extend(key_lights(&answer(query, &frame.as_bytes()[8..208])).unwrap());
    }
    let expected: Vec<_> = lights
        .iter()
        .map(|(led, light)| (led, LightState::Known(light)))
        .collect();
    assert_eq!(read, expected);
}

#[test]
fn damaged_colour_records_stay_raw() {
    let query = Query::KeyLights(slot(1, 1), Page::Second);
    assert!(key_lights(&answer(query, &[0xFF; 200])).unwrap().is_empty());
    let read = key_lights(&answer(query, &[0xFF, 7, 1, 2, 3])).unwrap();
    let raw = [0xFF, 7, 1, 2, 3];
    assert_eq!(read, [(40, LightState::Raw { raw })]);
}

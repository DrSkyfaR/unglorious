//! Whatever a settings file or a keyboard says, no dangerous frame comes out.
//! The rules are written down again here, from the document and not from the code.

use std::{io, time::Duration};

use gmmk_proto::{Firmware, Frame, Layout, ReadRequest, Slot};
use hidraw_io::Node;
use unglorious_core::{
    Keyboard, Readable, Scope, Settings, Transport,
    backup::{self, Saved},
    remember,
    restore::plan,
    sequence,
};

const ISO: Layout = Layout::Iso;

/// Small xorshift generator: the same numbers in every run.
struct Random(u64);

impl Random {
    fn below(&mut self, end: u64) -> u8 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 32) % end) as u8
    }
}

/// Panics for a frame that section 10 of the document forbids, or that has a
/// value without a meaning.
fn check(frame: &Frame, highest_combo: u8) {
    let f = frame.as_bytes();
    let slot = (1..=3).contains(&f[2]) && (1..=3).contains(&f[3]);
    let safe = f[0] == 7
        && match f[1] {
            0x01 => slot && f[4..].iter().all(|b| *b == 0),
            0x02 => f[2] <= 18 && (1..=20).contains(&f[8]) && f[10] <= 1 && f[11] == 0,
            0x03 => slot && (0..120).all(|i| key_is_safe(i, f[8 + i], f[128 + i], highest_combo)),
            0x04 => slot,
            0x05 => f[2] != 0 && f[8..].chunks(3).nth(81).unwrap().iter().all(|b| *b == 0),
            0x06 => slot && f[5] <= 2 && f[6] <= 20,
            0x07 => {
                let switches = f[5] <= 1 && f[6] <= 1 && f[7] <= 1;
                let values = f[4] <= 18 && f[8] <= 20 && f[9] <= 2 && (2..=16).contains(&f[10]);
                slot && switches && values && f[11..].iter().all(|b| *b == 0)
            }
            _ => false,
        };
    assert!(safe, "{frame:?}");
}

fn key_is_safe(index: usize, kind: u8, value: u8, highest_combo: u8) -> bool {
    match kind {
        1 | 2 => matches!(value, 0 | 0x04..=0x73 | 0xE0..=0xE7) || (index, value) == (109, 0xA0),
        3 => value <= 17,
        5 => value != 0,
        7 => value == 0,
        8 => (1..=4).contains(&value),
        9 => (1..=7).contains(&value),
        0xE1..=0xEF => (0x04..=highest_combo).contains(&value),
        // Position without a key.
        0xFF => value == 0xFF,
        _ => false,
    }
}

/// Understands requests, but every value it returns is invented.
struct Liar {
    random: Random,
    request: [u8; 256],
    requests: Vec<u8>,
}

impl Transport for Liar {
    fn send(&mut self, _: &Frame) -> io::Result<()> {
        panic!("a read must not write");
    }
    fn pause(&mut self, _: Duration) {}
}

impl Readable for Liar {
    fn request(&mut self, request: &ReadRequest) -> io::Result<()> {
        self.request = *request.as_bytes();
        self.requests.push(self.request[1]);
        Ok(())
    }

    fn answer(&mut self) -> io::Result<Vec<u8>> {
        let mut data = self.request;
        let random = &mut self.random;
        // Mostly small numbers, because these are the ones with a meaning.
        for byte in &mut data[8..] {
            *byte = match random.below(8) {
                0 => random.below(256),
                1 => 0xE0 + random.below(32),
                2 => 0xFF,
                _ => random.below(24),
            };
        }
        match data[1] {
            0x81 => data[8..14].copy_from_slice(&[2, 3, 7, 0, 1, 0]),
            0x83 => (0..120).for_each(|i| {
                if random.below(40) != 0 {
                    (data[8 + i], data[128 + i]) = (5, 1 + random.below(3));
                }
            }),
            0x84 => data[8..248].fill(0xFF),
            // One key, pressed and released.
            0x85 if random.below(2) == 0 => {
                data[8..17].copy_from_slice(&[0x80, 1, 4, 0, 1, 4, 0, 0, 0]);
            }
            // Mostly records that name the right light.
            0x86 if random.below(4) != 0 => {
                let first = 40 * self.request[5];
                for (led, record) in (first..).zip(data[8..208].as_chunks_mut::<5>().0) {
                    record[1] = led;
                }
            }
            0x87 => {
                for (record, slot) in data[8..]
                    .as_chunks_mut::<16>()
                    .0
                    .iter_mut()
                    .zip(Slot::all())
                {
                    record[..2].copy_from_slice(&[slot.profile(), slot.layer()]);
                }
            }
            _ => {}
        }
        data[0] = 0;
        data[4..8].fill(0);
        Ok(data.to_vec())
    }
}

#[test]
fn invented_answers_never_lead_to_a_dangerous_frame() {
    let old = Firmware::new(0x5046, Some(7));
    let new = Firmware::new(0x5046, Some(0x17));
    let mut built = [0; 4];
    for seed in 1..300 {
        let mut keyboard = Keyboard::new(Liar {
            random: Random(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed)),
            request: [0; 256],
            requests: Vec::new(),
        });
        let snapshot = keyboard.read(Scope::Everything, |_, _| {}).unwrap();
        let requests = keyboard.into_transport().requests;
        assert!(requests.iter().all(|c| matches!(c, 0x81 | 0x83..=0x87)));

        let mut settings = Settings::default();
        remember(&mut settings, &snapshot, ISO);
        // The file must give the same settings again.
        let text = serde_json::to_string(&settings).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&text).unwrap(), settings);
        for slot in Slot::all() {
            for (firmware, highest) in [(old, 0x57), (new, 0x67)] {
                let results = [
                    sequence::keys(&settings, ISO, firmware, slot),
                    sequence::key_lights(&settings, ISO, slot, true),
                    sequence::options(&settings, slot),
                    sequence::lighting(&settings, slot),
                ];
                for (count, frames) in built.iter_mut().zip(results) {
                    let frames = frames.unwrap_or_default();
                    *count += usize::from(!frames.is_empty());
                    frames.iter().for_each(|frame| check(frame, highest));
                }
            }
        }
    }
    // The test is worth something only if frames were built. The colour of an
    // effect cannot be read, so there is never enough for the last sequence.
    assert!(built[..3].iter().all(|count| *count > 20), "{built:?}");
    assert_eq!(built[3], 0);
}

#[test]
fn invented_backups_never_lead_to_a_dangerous_frame() {
    let node = Node {
        path: "/nonexistent/hidraw".into(),
        vendor_id: 0x320F,
        product_id: 0x5046,
        name: "test".into(),
        version: Some(7),
        port: "1".into(),
        collections: Vec::new(),
    };
    let read = |seed: u64, scope| {
        let mut keyboard = Keyboard::new(Liar {
            random: Random(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed)),
            request: [0; 256],
            requests: Vec::new(),
        });
        keyboard.read(scope, |_, _| {}).unwrap()
    };
    let frames_of = |seed: u64| {
        let mut document = backup::document(&read(seed, Scope::Backup), &node, ISO);
        // The active slot of invented answers fits together only by chance.
        let table = document["raw"][1]["answer"].as_str().unwrap().to_owned();
        let record = 2 * (8 + 16 * 5);
        let fitting = format!("{}070001{}", &table[..record + 4], &table[record + 10..]);
        let fitting = format!("{}00{}", &fitting[..316], &fitting[318..]);
        document["raw"][1]["answer"] = fitting.into();
        let saved = Saved::parse(&document).unwrap();
        let live = read(seed + 1000, Scope::Everything);
        let mut built = 0;
        for (version, highest) in [(7, 0x57), (0x17, 0x67)] {
            let firmware = Firmware::new(0x5046, Some(version));
            for live in [None, Some(&live)] {
                let plan = plan(&saved, live, ISO, firmware);
                built += plan.frames.len();
                plan.frames.iter().for_each(|frame| check(frame, highest));
            }
        }
        built
    };
    // Reading takes long, so the seeds are shared out.
    let built: usize = std::thread::scope(|scope| {
        let part = |first| (first..200).step_by(4).map(frames_of).sum::<usize>();
        let parts: Vec<_> = (1..5)
            .map(|first| scope.spawn(move || part(first)))
            .collect();
        parts.into_iter().map(|part| part.join().unwrap()).sum()
    });
    assert!(built > 5000, "{built}");
}

#[test]
fn hostile_settings_files_are_refused() {
    let load = |slot: &str| {
        let text = format!(r#"{{ "profiles": {{ "1": {{ "1": {{ {slot} }} }} }} }}"#);
        serde_json::from_str::<Settings>(&text)
    };
    for bad in [
        r#""latency": 1"#,
        r#""latency": 17"#,
        r#""key_brightness": 21"#,
        r#""shown": { "effect": "static", "brightness": 21 }"#,
        r#""lighting": { "effect": "19", "brightness": 1, "speed": 1, "colour": null }"#,
        r#""keys": { "1": "media:18" }"#,
        r#""keys": { "1": "macro:0" }"#,
        r#""keys": { "256": "a" }"#,
    ] {
        assert!(load(bad).is_err(), "{bad}");
    }
    // These load, but no frame can be made from them.
    let firmware = Firmware::new(0x5046, Some(7));
    let slot = Slot::default();
    for bad in [r#""keys": { "109": "a" }"#, r#""keys": { "200": "a" }"#] {
        assert!(sequence::keys(&load(bad).unwrap(), ISO, firmware, slot).is_err());
    }
    // Percentages beyond 100 count as 100, a slot 9/9 is never used.
    let text =
        r#""lighting": { "effect": "off", "brightness": 255, "speed": 255, "colour": null }"#;
    let frames = sequence::lighting(&load(text).unwrap(), slot).unwrap();
    frames.iter().for_each(|frame| check(frame, 0x57));
}

//! Which key was pressed in a window of the app, as a usage of the keyboard.
//!
//! Desktops report the key numbers of the kernel (`input-event-codes.h`) plus 8.

const OFFSET: u32 = 8;

/// Runs of kernel key numbers, each with the usages in the same order.
const RUNS: &[(u32, &[u8])] = &[
    // Escape, 1-0, minus, equal, backspace, tab
    (
        1,
        &[
            0x29, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x2D, 0x2E, 0x2A,
            0x2B,
        ],
    ),
    // Q-P, brackets, enter, left ctrl
    (
        16,
        &[
            0x14, 0x1A, 0x08, 0x15, 0x17, 0x1C, 0x18, 0x0C, 0x12, 0x13, 0x2F, 0x30, 0x28, 0xE0,
        ],
    ),
    // A-L, semicolon, quote, backquote, left shift, backslash
    (
        30,
        &[
            0x04, 0x16, 0x07, 0x09, 0x0A, 0x0B, 0x0D, 0x0E, 0x0F, 0x33, 0x34, 0x35, 0xE1, 0x31,
        ],
    ),
    // Z-M, comma, period, slash, right shift, numpad *, left alt, space, caps lock
    (
        44,
        &[
            0x1D, 0x1B, 0x06, 0x19, 0x05, 0x11, 0x10, 0x36, 0x37, 0x38, 0xE5, 0x55, 0xE2, 0x2C,
            0x39,
        ],
    ),
    // F1-F10, num lock, scroll lock
    (
        59,
        &[
            0x3A, 0x3B, 0x3C, 0x3D, 0x3E, 0x3F, 0x40, 0x41, 0x42, 0x43, 0x53, 0x47,
        ],
    ),
    // Numpad 7 8 9 - 4 5 6 + 1 2 3 0 point
    (
        71,
        &[
            0x5F, 0x60, 0x61, 0x56, 0x5C, 0x5D, 0x5E, 0x57, 0x59, 0x5A, 0x5B, 0x62, 0x63,
        ],
    ),
    // ISO key, F11, F12
    (86, &[0x64, 0x44, 0x45]),
    // Numpad enter, right ctrl, numpad /, print, right alt
    (96, &[0x58, 0xE4, 0x54, 0x46, 0xE6]),
    // Home, up, page up, left, right, end, down, page down, insert, delete
    (
        102,
        &[0x4A, 0x52, 0x4B, 0x50, 0x4F, 0x4D, 0x51, 0x4E, 0x49, 0x4C],
    ),
    // Pause
    (119, &[0x48]),
    // Super, menu
    (125, &[0xE3, 0xE7, 0x65]),
    // F13-F24
    (
        183,
        &[
            0x68, 0x69, 0x6A, 0x6B, 0x6C, 0x6D, 0x6E, 0x6F, 0x70, 0x71, 0x72, 0x73,
        ],
    ),
];

/// Usage for the native scan code of a key event. `None` for keys that this
/// keyboard cannot send, such as media keys.
///
/// The keyboard sends the same number for the ISO key left of Enter and for the
/// ANSI backslash, and so does the kernel.
pub fn usage_of(scan_code: u32) -> Option<u8> {
    let code = scan_code.checked_sub(OFFSET)?;
    RUNS.iter().find_map(|(first, usages)| {
        let position = code.checked_sub(*first)?;
        usages.get(position as usize).copied()
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use gmmk_proto::usage;

    use super::*;

    #[test]
    fn known_keys() {
        for (code, name) in [
            (1, "escape"),
            (2, "1"),
            (11, "0"),
            (14, "backspace"),
            (21, "y"),
            (28, "enter"),
            (30, "a"),
            (40, "quote"),
            (41, "backquote"),
            (43, "backslash"),
            (44, "z"),
            (57, "space"),
            (58, "capslock"),
            (68, "f10"),
            (69, "numlock"),
            (82, "numpad0"),
            (86, "isobackslash"),
            (88, "f12"),
            (99, "printscreen"),
            (103, "arrowup"),
            (108, "arrowdown"),
            (109, "pagedown"),
            (111, "delete"),
            (127, "menu"),
        ] {
            assert_eq!(usage_of(code + OFFSET), usage::key(name), "{name}");
        }
        for (code, name) in [
            (29, "ctrl"),
            (42, "shift"),
            (54, "shiftright"),
            (56, "alt"),
            (97, "controlright"),
            (100, "altgr"),
            (125, "meta"),
        ] {
            assert_eq!(usage_of(code + OFFSET), usage::modifier(name), "{name}");
        }
    }

    #[test]
    fn every_usage_comes_from_one_key_only() {
        let all: Vec<u8> = (0..1000).filter_map(usage_of).collect();
        let different: BTreeSet<u8> = all.iter().copied().collect();
        assert_eq!(all.len(), different.len());
        // All keys the catalogue offers, but for 32: the kernel has no own number.
        let missing: Vec<u8> = (0x04..=0x73)
            .filter(|usage| !different.contains(usage))
            .collect();
        assert_eq!(missing, [0x32, 0x66, 0x67]);
    }

    #[test]
    fn unknown_codes() {
        for code in [0, 5, 8, 113 + OFFSET, 5000, u32::MAX] {
            assert_eq!(usage_of(code), None);
        }
    }
}

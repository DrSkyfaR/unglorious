//! Names of HID keyboard usages that can be assigned to a key.

const FIRST_LETTER: u8 = 0x04;
const FIRST_F: u8 = 0x3A;

const NAMED: &[(&str, u8)] = &[
    ("enter", 0x28),
    ("escape", 0x29),
    ("esc", 0x29),
    ("backspace", 0x2A),
    ("tab", 0x2B),
    ("space", 0x2C),
    ("minus", 0x2D),
    ("equal", 0x2E),
    ("bracketleft", 0x2F),
    ("bracketright", 0x30),
    ("backslash", 0x31),
    ("isohash", 0x32),
    ("semicolon", 0x33),
    ("quote", 0x34),
    ("backquote", 0x35),
    ("comma", 0x36),
    ("period", 0x37),
    ("slash", 0x38),
    ("capslock", 0x39),
    ("printscreen", 0x46),
    ("scrolllock", 0x47),
    ("pause", 0x48),
    ("insert", 0x49),
    ("home", 0x4A),
    ("pageup", 0x4B),
    ("delete", 0x4C),
    ("end", 0x4D),
    ("pagedown", 0x4E),
    ("arrowright", 0x4F),
    ("right", 0x4F),
    ("arrowleft", 0x50),
    ("left", 0x50),
    ("arrowdown", 0x51),
    ("down", 0x51),
    ("arrowup", 0x52),
    ("up", 0x52),
    ("numlock", 0x53),
    ("numpaddivide", 0x54),
    ("numpadmultiply", 0x55),
    ("numpadsubtract", 0x56),
    ("numpadadd", 0x57),
    ("numpadenter", 0x58),
    ("numpaddecimal", 0x63),
    ("isobackslash", 0x64),
    ("contextmenu", 0x65),
    ("menu", 0x65),
];

const MODIFIERS: &[(&str, u8)] = &[
    ("controlleft", 0xE0),
    ("ctrl", 0xE0),
    ("shiftleft", 0xE1),
    ("shift", 0xE1),
    ("altleft", 0xE2),
    ("alt", 0xE2),
    ("metaleft", 0xE3),
    ("meta", 0xE3),
    ("controlright", 0xE4),
    ("shiftright", 0xE5),
    ("altright", 0xE6),
    ("altgr", 0xE6),
    ("metaright", 0xE7),
];

fn lookup(table: &[(&str, u8)], name: &str) -> Option<u8> {
    table
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, usage)| *usage)
}

/// Usage of an ordinary key by lower-case name.
pub fn key(name: &str) -> Option<u8> {
    let short = name
        .strip_prefix("key")
        .or(name.strip_prefix("digit"))
        .unwrap_or(name);
    if let &[c] = short.as_bytes() {
        match c {
            b'a'..=b'z' => return Some(FIRST_LETTER + c - b'a'),
            b'1'..=b'9' => return Some(0x1E + c - b'1'),
            b'0' => return Some(0x27),
            _ => {}
        }
    }
    if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
        return (1..=12).contains(&n).then(|| FIRST_F + n - 1);
    }
    if let Some(n) = name
        .strip_prefix("numpad")
        .and_then(|n| n.parse::<u8>().ok())
    {
        return match n {
            0 => Some(0x62),
            1..=9 => Some(0x59 + n - 1),
            _ => None,
        };
    }
    lookup(NAMED, name)
}

/// Usage of a modifier key by lower-case name.
pub fn modifier(name: &str) -> Option<u8> {
    lookup(MODIFIERS, name)
}

/// Inverse of [`key`].
pub fn key_name(usage: u8) -> Option<String> {
    Some(match usage {
        0x04..=0x1D => char::from(b'a' + usage - FIRST_LETTER).to_string(),
        0x1E..=0x26 => char::from(b'1' + usage - 0x1E).to_string(),
        0x27 => "0".into(),
        0x3A..=0x45 => format!("f{}", usage - FIRST_F + 1),
        0x59..=0x61 => format!("numpad{}", usage - 0x59 + 1),
        0x62 => "numpad0".into(),
        _ => NAMED.iter().find(|(_, u)| *u == usage)?.0.into(),
    })
}

/// Inverse of [`modifier`].
pub fn modifier_name(usage: u8) -> Option<&'static str> {
    MODIFIERS
        .iter()
        .find(|(_, u)| *u == usage)
        .map(|(name, _)| *name)
}

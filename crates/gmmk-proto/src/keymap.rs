//! Key assignments of one layer.

use serde::{Deserialize, Serialize};

use crate::{
    Command, Firmware, Frame, Invalid, Slot,
    layout::{KEY_COUNT, Key, Layout},
    usage,
};

const MEDIA: &[(&str, u8)] = &[
    ("player", 0),
    ("play-pause", 1),
    ("mute", 2),
    ("volume-up", 3),
    ("volume-down", 4),
    ("stop", 5),
    ("previous", 6),
    ("next", 7),
    ("browser-home", 8),
    ("browser-refresh", 9),
    ("browser-stop", 10),
    ("browser-back", 11),
    ("browser-forward", 12),
    ("bookmarks", 13),
    ("browser-search", 14),
    ("computer", 15),
    ("calculator", 16),
    ("mail", 17),
];
const BOARD: &[(&str, u8)] = &[
    ("profile-next", 1),
    ("profile-previous", 2),
    ("layer-next", 3),
    ("layer-previous", 4),
];
const MOUSE: &[(&str, u8)] = &[
    ("left", 1),
    ("right", 2),
    ("middle", 3),
    ("back", 4),
    ("forward", 5),
    ("scroll-up", 6),
    ("scroll-down", 7),
];
const COMBO_MASKS: &[(&str, u8)] = &[("ctrl", 1), ("shift", 2), ("alt", 4), ("meta", 8)];

/// Usages that work as a plain key. F13-F24 are the last ones with a use.
const PLAIN: std::ops::RangeInclusive<u8> = 0x04..=0x73;
const MODIFIER: std::ops::RangeInclusive<u8> = 0xE0..=0xE7;

/// What a key does. Text form: `a`, `ctrl+shift+c`, `altgr`, `media:mute`,
/// `board:profile-next`, `mouse:back`, `macro:3`, `launch`, `disabled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Action {
    Disabled,
    Key(u8),
    Modifier(u8),
    /// Left modifiers plus a key; the mask bits are 1 Ctrl, 2 Shift, 4 Alt, 8 Meta.
    Combo {
        mask: u8,
        usage: u8,
    },
    Media(u8),
    Board(u8),
    Mouse(u8),
    Macro(u8),
    /// The keyboard only reports the press; the computer has to react.
    Launch,
}

impl Action {
    fn wire(self) -> (u8, u8) {
        match self {
            Self::Disabled => (1, 0),
            Self::Key(usage) => (1, usage),
            Self::Modifier(usage) => (2, usage),
            Self::Media(code) => (3, code),
            Self::Macro(id) => (5, id),
            Self::Launch => (7, 0),
            Self::Board(code) => (8, code),
            Self::Mouse(code) => (9, code),
            Self::Combo { mask, usage } => (0xE0 | mask, usage),
        }
    }

    /// Inverse of the wire form. `None` for everything we would not write.
    pub fn from_wire(kind: u8, value: u8) -> Option<Self> {
        Some(match kind {
            1 | 2 if value == 0 => Self::Disabled,
            1 | 2 if PLAIN.contains(&value) => Self::Key(value),
            1 | 2 if MODIFIER.contains(&value) => Self::Modifier(value),
            3 if is_code(MEDIA, value) => Self::Media(value),
            5 if value != 0 => Self::Macro(value),
            7 => Self::Launch,
            8 if is_code(BOARD, value) => Self::Board(value),
            9 if is_code(MOUSE, value) => Self::Mouse(value),
            0xE1..=0xEF if (0x04..=0x67).contains(&value) => Self::Combo {
                mask: kind & 0x0F,
                usage: value,
            },
            _ => return None,
        })
    }

    /// The last check before a value is sent: other codes read past tables of the
    /// firmware or press keys nobody asked for.
    fn check(self, firmware: Firmware) -> Result<(), Invalid> {
        let valid = match self {
            Self::Disabled | Self::Launch => true,
            Self::Key(usage) => PLAIN.contains(&usage),
            Self::Modifier(usage) => MODIFIER.contains(&usage),
            Self::Media(code) => is_code(MEDIA, code),
            Self::Board(code) => is_code(BOARD, code),
            Self::Mouse(code) => is_code(MOUSE, code),
            Self::Macro(id) => id != 0,
            Self::Combo { mask, usage } => {
                let highest = firmware.highest_combo_usage();
                if (highest + 1..=0x67).contains(&usage) {
                    return Err(Invalid::new(format!(
                        "'{self}' would only press the modifier: together with a modifier, \
                         firmware before 0017 sends no numpad digits, numpad enter and point, \
                         ISO backslash or menu key"
                    )));
                }
                (1..=15).contains(&mask) && (0x04..=highest).contains(&usage)
            }
        };
        if valid {
            return Ok(());
        }
        if let Self::Combo { .. } = self {
            let message = format!("'{self}' cannot be sent together with a modifier");
            return Err(Invalid::new(message));
        }
        Err(Invalid::new(format!("{self:?} is not a valid action")))
    }

    /// Names of all actions with a prefix, for help and completion.
    pub fn named() -> impl Iterator<Item = String> {
        let group = |prefix: &'static str, table: &'static [(&'static str, u8)]| {
            table
                .iter()
                .map(move |(name, _)| format!("{prefix}:{name}"))
        };
        group("media", MEDIA)
            .chain(group("board", BOARD))
            .chain(group("mouse", MOUSE))
    }
}

fn is_code(table: &[(&str, u8)], code: u8) -> bool {
    table.iter().any(|(_, known)| *known == code)
}

fn code(table: &[(&str, u8)], name: &str) -> Option<u8> {
    table
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, code)| *code)
}

fn name(table: &[(&'static str, u8)], code: u8) -> &'static str {
    table
        .iter()
        .find(|(_, c)| *c == code)
        .map_or("?", |(name, _)| name)
}

/// A key name or `usage:68`.
fn plain_key(name: &str) -> Option<u8> {
    match name.strip_prefix("usage:") {
        // from_str_radix would also accept a sign.
        Some(hex) if hex.bytes().all(|b| b.is_ascii_hexdigit()) => u8::from_str_radix(hex, 16)
            .ok()
            .filter(|usage| PLAIN.contains(usage)),
        Some(_) => None,
        None => usage::key(name),
    }
}

/// `None` if a modifier is unknown or named twice.
fn combo_mask(names: &str) -> Option<u8> {
    names.split('+').try_fold(0, |mask, name| {
        let bit = code(COMBO_MASKS, name)?;
        (mask & bit == 0).then_some(mask | bit)
    })
}

impl std::str::FromStr for Action {
    type Err = Invalid;

    fn from_str(text: &str) -> Result<Self, Invalid> {
        let lower = text.trim().to_ascii_lowercase();
        let parsed = match lower.split_once(':') {
            Some(("media", n)) => code(MEDIA, n).map(Self::Media),
            Some(("board", n)) => code(BOARD, n).map(Self::Board),
            Some(("mouse", n)) => code(MOUSE, n).map(Self::Mouse),
            Some(("macro", n)) => n.parse().ok().filter(|id| *id > 0).map(Self::Macro),
            Some(("usage", _)) => plain_key(&lower).map(Self::Key),
            Some(_) if !lower.contains('+') => None,
            _ => match lower.as_str() {
                "disabled" => Some(Self::Disabled),
                "launch" => Some(Self::Launch),
                plain => match plain.rsplit_once('+') {
                    Some((modifiers, key)) => combo_mask(modifiers)
                        .zip(plain_key(key))
                        .map(|(mask, usage)| Self::Combo { mask, usage }),
                    None => usage::modifier(plain)
                        .map(Self::Modifier)
                        .or_else(|| plain_key(plain).map(Self::Key)),
                },
            },
        };
        parsed.ok_or_else(|| Invalid::new(format!("unknown action '{text}'")))
    }
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let key = |usage| usage::key_name(usage).unwrap_or_else(|| format!("usage:{usage:02x}"));
        match *self {
            Self::Disabled => f.write_str("disabled"),
            Self::Launch => f.write_str("launch"),
            Self::Key(usage) => f.write_str(&key(usage)),
            Self::Modifier(usage) => f.write_str(usage::modifier_name(usage).unwrap_or("?")),
            Self::Combo { mask, usage } => {
                for (name, _) in COMBO_MASKS.iter().filter(|(_, bit)| mask & bit != 0) {
                    write!(f, "{name}+")?;
                }
                f.write_str(&key(usage))
            }
            Self::Media(code) => write!(f, "media:{}", name(MEDIA, code)),
            Self::Board(code) => write!(f, "board:{}", name(BOARD, code)),
            Self::Mouse(code) => write!(f, "mouse:{}", name(MOUSE, code)),
            Self::Macro(id) => write!(f, "macro:{id}"),
        }
    }
}

impl From<Action> for String {
    fn from(action: Action) -> String {
        action.to_string()
    }
}

impl TryFrom<String> for Action {
    type Error = Invalid;
    fn try_from(text: String) -> Result<Self, Invalid> {
        text.parse()
    }
}

/// A full layer: factory assignments plus changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap {
    table: [(u8, u8); KEY_COUNT],
}

impl Keymap {
    pub fn factory(layout: Layout) -> Self {
        Self {
            table: layout.factory(),
        }
    }

    /// Fails for keys that must keep their function.
    pub fn check_assignable(key: &Key) -> Result<(), Invalid> {
        if key.is_fn() {
            return Err(Invalid::new("the Fn key cannot be reassigned"));
        }
        Ok(())
    }

    /// The entry of the knob is its press; turning it is always the volume.
    pub fn assign(&mut self, key: &Key, action: Action, firmware: Firmware) -> Result<(), Invalid> {
        Self::check_assignable(key)?;
        action
            .check(firmware)
            .map_err(|error| Invalid::new(format!("{}: {error}", key.name)))?;
        self.table[usize::from(key.index)] = action.wire();
        Ok(())
    }

    /// The frame always carries the whole layer.
    pub fn frame(&self, slot: Slot) -> Frame {
        let mut frame = Frame::for_slot(Command::Keymap, slot);
        for (index, (kind, value)) in self.table.iter().enumerate() {
            frame.set(8 + index, *kind);
            frame.set(8 + KEY_COUNT + index, *value);
        }
        frame
    }
}

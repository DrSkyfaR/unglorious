//! Key positions and factory assignments of the GMMK PRO.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::{Action, Invalid, usage};

/// Positions in the key table, including unused ones.
pub const KEY_COUNT: usize = 120;
/// Value of the Fn key in the factory table.
const FN_VALUE: u8 = 0xA0;
/// Entry of a position without a key.
const FILLER: (u8, u8) = (0xFF, 0xFF);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Ansi,
    Iso,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Key {
    /// Physical position, named like the W3C `KeyboardEvent.code` values.
    pub name: String,
    pub index: u8,
    pub row: u8,
    pub col: u8,
    pub led_index: Option<u8>,
    pub hid_usage: Option<u8>,
    default_type: u8,
    default_value: u8,
}

impl Key {
    pub(crate) fn default_wire(&self) -> (u8, u8) {
        (self.default_type, self.default_value)
    }

    /// `None` for a function that cannot be assigned, such as Fn.
    pub fn factory_action(&self) -> Option<Action> {
        Action::from_wire(self.default_type, self.default_value)
    }

    /// Fn is a fixed position; the keyboard ignores its entry in the table.
    pub fn is_fn(&self) -> bool {
        self.default_wire() == (1, FN_VALUE)
    }
}

#[derive(Deserialize)]
struct Position {
    index: u8,
    default_type: u8,
    default_value: u8,
}

#[derive(Deserialize)]
struct LayoutData {
    keys: Vec<Key>,
    populated_positions_without_key: Vec<Position>,
}

#[derive(Deserialize)]
struct Layouts {
    ansi: LayoutData,
    iso: LayoutData,
}

#[derive(Deserialize)]
struct KeymapFile {
    sidelight_led_indices: Vec<u8>,
    layouts: Layouts,
}

static DATA: LazyLock<KeymapFile> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../docs/protocol/data/gmmk-pro-keymap.json"
    ))
    .expect("embedded key map is valid")
});

/// LED indices of the light bars on both sides of the case.
pub fn side_lights() -> &'static [u8] {
    &DATA.sidelight_led_indices
}

impl Layout {
    fn data(self) -> &'static LayoutData {
        match self {
            Self::Ansi => &DATA.layouts.ansi,
            Self::Iso => &DATA.layouts.iso,
        }
    }

    pub fn keys(self) -> &'static [Key] {
        &self.data().keys
    }

    /// Finds a key by position name or by the short names used for actions,
    /// ignoring case: `KeyA`, `a`, `CapsLock`, `esc`, `up`, `ctrl`.
    pub fn key(self, name: &str) -> Result<&'static Key, Invalid> {
        let lower = name.to_ascii_lowercase();
        let by_name = self
            .keys()
            .iter()
            .find(|key| key.name.eq_ignore_ascii_case(name));
        let by_function = || {
            let usage = usage::key(&lower).or_else(|| usage::modifier(&lower))?;
            self.keys().iter().find(|key| key.hid_usage == Some(usage))
        };
        by_name
            .or_else(by_function)
            .ok_or_else(|| Invalid::new(format!("this keyboard has no key named '{name}'")))
    }

    pub fn key_at(self, index: u8) -> Option<&'static Key> {
        self.keys().iter().find(|key| key.index == index)
    }

    /// Factory table as (type, value) pairs.
    pub(crate) fn factory(self) -> [(u8, u8); KEY_COUNT] {
        let data = self.data();
        let mut table = [FILLER; KEY_COUNT];
        for key in &data.keys {
            table[usize::from(key.index)] = key.default_wire();
        }
        for position in &data.populated_positions_without_key {
            table[usize::from(position.index)] = (position.default_type, position.default_value);
        }
        table
    }
}

//! Summary of what is not on the keyboard yet.

use std::fmt;

use gmmk_proto::{Slot, layout::side_lights};

use crate::{
    draft::Wanted,
    value::{Part, Target},
};

/// One entry of the summary. The text is English; the interface translates by
/// variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    Effect,
    Colour,
    Brightness,
    Speed,
    /// Number of keys with another colour.
    KeyColours(usize),
    SideLights,
    KeyBrightness,
    KeyColoursShown,
    /// Number of keys with another function.
    Keys(usize),
    WinLock,
    Zones,
    Latency,
    CapsIndicator,
    /// The last write stopped here and has to be repeated.
    Incomplete,
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::KeyColours(1) => "1 key colour",
            Self::KeyColours(count) => return write!(f, "{count} key colours"),
            Self::Keys(1) => "1 key",
            Self::Keys(count) => return write!(f, "{count} keys"),
            Self::Effect => "Effect",
            Self::Colour => "Colour",
            Self::Brightness => "Brightness",
            Self::Speed => "Speed",
            Self::SideLights => "Side lights",
            Self::KeyBrightness => "Brightness of the key colours",
            Self::KeyColoursShown => "Key colours on or off",
            Self::WinLock => "Win lock",
            Self::Zones => "Lit zones",
            Self::Latency => "Input latency",
            Self::CapsIndicator => "Caps Lock indicator",
            Self::Incomplete => "Unfinished write",
        };
        f.write_str(text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotChanges {
    pub slot: Slot,
    pub changes: Vec<Change>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Changes {
    /// Only slots with changes, in order.
    pub slots: Vec<SlotChanges>,
    /// One value for all slots.
    pub caps_indicator: bool,
    /// Number of macros that a key plays and that are new or different.
    pub macros: usize,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty() && !self.caps_indicator && self.macros == 0
    }

    pub fn of(&self, slot: Slot) -> &[Change] {
        let found = self.slots.iter().find(|changes| changes.slot == slot);
        found.map_or(&[], |changes| &changes.changes)
    }

    pub(crate) fn new(wanted: &Wanted<'_>) -> Self {
        let pending = wanted.pending();
        let mut slots = Vec::new();
        for slot in Slot::all() {
            let of_slot = pending.iter().filter_map(|target| match target {
                Target::Slot(other, part) if *other == slot => Some(*part),
                _ => None,
            });
            let changes = summary(of_slot, |group| wanted.is_unfinished(slot, group));
            if !changes.is_empty() {
                slots.push(SlotChanges { slot, changes });
            }
        }
        Self {
            slots,
            caps_indicator: pending.contains(&Target::CapsIndicator),
            macros: pending
                .iter()
                .filter(|target| matches!(target, Target::Macro(_)))
                .count(),
        }
    }
}

fn summary(
    parts: impl Iterator<Item = Part>,
    is_incomplete: impl Fn(crate::value::Group) -> bool,
) -> Vec<Change> {
    use crate::value::Group;
    let mut changes = Vec::new();
    let (mut lights, mut keys) = (0, 0);
    for part in parts {
        changes.push(match part {
            Part::Light(led) if side_lights().contains(&led) => Change::SideLights,
            Part::Light(_) => {
                lights += 1;
                continue;
            }
            Part::Key(_) => {
                keys += 1;
                continue;
            }
            Part::Effect => Change::Effect,
            Part::Colour | Part::Multicolour => Change::Colour,
            Part::Brightness => Change::Brightness,
            Part::Speed => Change::Speed,
            Part::KeyBrightness => Change::KeyBrightness,
            Part::KeyColoursShown => Change::KeyColoursShown,
            Part::WinLock => Change::WinLock,
            Part::Zones => Change::Zones,
            Part::Latency => Change::Latency,
        });
    }
    if lights > 0 {
        changes.push(Change::KeyColours(lights));
    }
    if keys > 0 {
        changes.push(Change::Keys(keys));
    }
    if [Group::Light, Group::KeyColours, Group::Keys]
        .into_iter()
        .any(is_incomplete)
    {
        changes.push(Change::Incomplete);
    }
    changes.sort_unstable();
    changes.dedup();
    changes
}

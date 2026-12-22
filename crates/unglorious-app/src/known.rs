//! What is on the keyboard as far as we know, and how we know it.

use std::collections::{BTreeMap, BTreeSet};

use gmmk_proto::{Firmware, Layout, Model, Slot};
use unglorious_core::{Settings, SlotSet};

use crate::value::{Group, Part, Target, stored};

/// Where a value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Keyboard,
    /// From our own file: right only if nothing else changed the keyboard.
    File,
    Unknown,
    /// Changed by the user and not written yet.
    Edited,
}

/// A value together with its source. No value means that it is unknown.
#[derive(Debug, Clone, PartialEq)]
pub struct Field<T> {
    pub value: Option<T>,
    pub source: Source,
}

/// What was read from the keyboard since it was connected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Origin {
    /// Effects, brightness and switches of all slots.
    pub overview: bool,
    /// Slots whose keys and key colours were read.
    pub layers: SlotSet,
}

impl Origin {
    pub fn has_read(self, slot: Slot, group: Group) -> bool {
        match group {
            Group::Light => self.overview,
            Group::Keys | Group::KeyColours => self.layers.contains(slot),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Known {
    pub settings: Settings,
    pub origin: Origin,
    /// What the keyboard returned but we do not understand, in English.
    pub notes: Vec<String>,
    /// Numbers of macros in the key maps that were read. Keys of a slot can be
    /// unknown and still play them.
    pub played: BTreeMap<Slot, BTreeSet<u8>>,
    /// Taken from the file although the keyboard says something else, so nothing
    /// of it may replace the real data without a question.
    pub doubtful: BTreeSet<(Slot, Group)>,
}

impl Known {
    pub fn from_file(settings: Settings) -> Self {
        Self {
            settings,
            ..Self::default()
        }
    }

    /// Whether a key plays this macro in a way we do not understand.
    pub(crate) fn is_foreign(&self, id: u8) -> bool {
        let unknown = self.played.iter().filter(|(slot, _)| {
            let values = self.settings.slot(**slot);
            values.is_none_or(|values| values.keys.is_none())
        });
        unknown.into_iter().any(|(_, played)| played.contains(&id))
    }

    /// Whether this number stands for some macro already.
    pub(crate) fn uses(&self, id: u8) -> bool {
        self.settings.find_macro(id).is_ok() || self.played.values().any(|p| p.contains(&id))
    }

    pub fn source(&self, target: Target) -> Source {
        if stored(&self.settings, target).is_none() {
            return Source::Unknown;
        }
        let read = match target {
            Target::Slot(_, part) if part.is_look() => false,
            Target::Slot(slot, part) => self.origin.has_read(slot, part.group()),
            Target::CapsIndicator => self.origin.overview,
            Target::Macro(_) | Target::ProfileName(_) => false,
        };
        if read { Source::Keyboard } else { Source::File }
    }
}

/// The connected keyboard, or the one the settings were made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Board {
    pub model: &'static Model,
    pub version: Option<u16>,
}

impl Board {
    pub fn layout(self) -> Layout {
        self.model.layout
    }

    pub fn firmware(self) -> Firmware {
        Firmware::new(self.model.product_id, self.version)
    }

    /// False: the app hides the control and mentions Fn+D instead.
    pub fn takes_latency(self) -> bool {
        self.firmware().takes_latency()
    }

    pub fn takes_zones(self) -> bool {
        self.firmware().takes_zones()
    }

    pub(crate) fn takes(self, part: Part) -> bool {
        match part {
            Part::Latency => self.takes_latency(),
            Part::Zones => self.takes_zones(),
            _ => true,
        }
    }

    pub(crate) fn leds(self) -> impl Iterator<Item = u8> {
        let keys = self.layout().keys().iter().filter_map(|key| key.led_index);
        keys.chain(gmmk_proto::layout::side_lights().iter().copied())
    }

    /// Indices of all keys whose function can be changed.
    pub(crate) fn assignable(self) -> impl Iterator<Item = u8> {
        let keys = self.layout().keys().iter().filter(|key| !key.is_fn());
        keys.map(|key| key.index)
    }
}

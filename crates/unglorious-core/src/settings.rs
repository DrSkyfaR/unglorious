//! What we know about the settings stored on a keyboard.

use std::collections::BTreeMap;

use gmmk_proto::{
    Action, Effect, Firmware, Invalid, KeyLights, Keymap, Latency, Layout, Level, Lighting, Macro,
    Options, Slot, Zones,
};
use serde::{Deserialize, Serialize};

/// Changed keys of a layer by key index; all others have the factory function.
pub type LayerKeys = BTreeMap<u8, Action>;

/// Effect and brightness read from the keyboard. Speed and colour of an effect
/// cannot be read, so this is less than a [`Lighting`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shown {
    pub effect: Effect,
    pub brightness: Level,
}

/// The keyboard keeps one such set for every combination of profile and layer.
/// `None` means that this program has neither written nor read the value yet.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SlotSettings {
    pub lighting: Option<Lighting>,
    /// Only if `lighting` is not known.
    pub shown: Option<Shown>,
    pub win_lock: Option<bool>,
    pub key_colours: Option<bool>,
    pub zones: Option<Zones>,
    pub latency: Option<Latency>,
    pub key_lights: Option<KeyLights>,
    /// Common brightness of all `key_lights`.
    pub key_brightness: Option<Level>,
    pub keys: Option<LayerKeys>,
}

impl SlotSettings {
    /// What the keyboard shows, from either source.
    pub fn shown(&self) -> Option<Shown> {
        let written = self.lighting.as_ref().map(|lighting| Shown {
            effect: lighting.effect,
            brightness: lighting.brightness_level(),
        });
        written.or(self.shown)
    }
}

/// Fields of older versions, such as the polling rate, are ignored.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Last selected profile and layer.
    pub active: Option<Slot>,
    /// Caps Lock indicator on the side lights, for all slots.
    pub caps_indicator: Option<bool>,
    pub macros: Vec<Macro>,
    /// Names the user gave to profiles. The keyboard does not know them.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub profile_names: BTreeMap<u8, String>,
    /// By profile, then layer, both 1-3.
    profiles: BTreeMap<u8, BTreeMap<u8, SlotSettings>>,
}

impl Settings {
    pub fn slot(&self, slot: Slot) -> Option<&SlotSettings> {
        self.profiles.get(&slot.profile())?.get(&slot.layer())
    }

    pub fn slot_mut(&mut self, slot: Slot) -> &mut SlotSettings {
        self.profiles
            .entry(slot.profile())
            .or_default()
            .entry(slot.layer())
            .or_default()
    }

    /// Everything that is sent along with an effect. Unknown values are the
    /// factory ones.
    pub fn options(&self, slot: Slot) -> Options {
        let fallback = Options::default();
        let values = self.slot(slot).cloned().unwrap_or_default();
        Options {
            win_lock: values.win_lock.unwrap_or(fallback.win_lock),
            key_colours: values.key_colours.unwrap_or(fallback.key_colours),
            caps_indicator: self.caps_indicator.unwrap_or(fallback.caps_indicator),
            zones: values.zones.unwrap_or(fallback.zones),
            latency: values.latency.unwrap_or(fallback.latency),
        }
    }

    /// Notes the factory values for all unknown options, because they are about
    /// to be written. Returns them as text, so that this does not go unnoticed.
    pub fn assume_options(&mut self, slot: Slot) -> Vec<String> {
        let options = self.options(slot);
        let mut assumed = Vec::new();
        let caps = &mut self.caps_indicator;
        if caps.is_none() {
            *caps = Some(options.caps_indicator);
            assumed.push("Caps Lock indicator on".into());
        }
        let values = self.slot_mut(slot);
        if values.latency.is_none() {
            values.latency = Some(options.latency);
            assumed.push(format!("input latency {} ms", options.latency.millis()));
        }
        if values.win_lock.is_none() {
            values.win_lock = Some(options.win_lock);
            assumed.push("Win lock off".into());
        }
        if values.key_colours.is_none() {
            values.key_colours = Some(options.key_colours);
            assumed.push("key colours shown".into());
        }
        if values.zones.is_none() {
            values.zones = Some(options.zones);
            assumed.push("all lights on".into());
        }
        assumed
    }

    pub fn find_macro(&self, id: u8) -> Result<&Macro, Invalid> {
        self.macros
            .iter()
            .find(|m| m.id == id)
            .ok_or_else(|| Invalid(format!("there is no macro {id}")))
    }

    pub(crate) fn keys(&self, slot: Slot) -> impl Iterator<Item = (u8, Action)> + '_ {
        let keys = self.slot(slot).and_then(|s| s.keys.as_ref());
        keys.into_iter()
            .flatten()
            .map(|(index, action)| (*index, *action))
    }

    pub(crate) fn keymap(
        &self,
        layout: Layout,
        firmware: Firmware,
        slot: Slot,
    ) -> Result<Keymap, Invalid> {
        let mut keymap = Keymap::factory(layout);
        for (index, action) in self.keys(slot) {
            let key = layout
                .key_at(index)
                .ok_or_else(|| Invalid(format!("this keyboard has no key {index}")))?;
            keymap.assign(key, action, firmware)?;
        }
        Ok(keymap)
    }
}

//! Every single thing a user can change, and its value.

use gmmk_proto::{
    Action, Effect, KeyLight, Latency, Level, Macro, Rgb, Slot, Zones, options::speed_to_wire,
};
use serde::{Deserialize, Serialize};
use unglorious_core::Settings;

/// One setting of a profile and layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Effect,
    Brightness,
    Speed,
    /// The single colour, also remembered while the effect is multicoloured.
    Colour,
    Multicolour,
    WinLock,
    KeyColoursShown,
    Zones,
    Latency,
    /// Common brightness of all key colours.
    KeyBrightness,
    /// Colour of one light by LED index.
    Light(u8),
    /// Function of one key by key index.
    Key(u8),
}

impl Part {
    /// Colour and speed of an effect. The keyboard never returns them.
    pub fn is_look(self) -> bool {
        matches!(self, Self::Speed | Self::Colour | Self::Multicolour)
    }

    pub fn group(self) -> Group {
        match self {
            Self::Key(_) => Group::Keys,
            Self::Light(_) | Self::KeyBrightness => Group::KeyColours,
            _ => Group::Light,
        }
    }
}

/// What the keyboard can only take as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Group {
    /// Effect, brightness and all switches.
    Light,
    KeyColours,
    Keys,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Target {
    Slot(Slot, Part),
    CapsIndicator,
    /// Macros belong to the whole keyboard.
    Macro(u8),
    /// Kept on this computer only.
    ProfileName(u8),
}

impl Target {
    /// The same thing after a macro got another number.
    pub(crate) fn renumbered(self, old: u8, new: u8) -> Self {
        match self {
            Self::Macro(id) if id == old => Self::Macro(new),
            other => other,
        }
    }

    pub fn slot(self) -> Option<Slot> {
        match self {
            Self::Slot(slot, _) => Some(slot),
            _ => None,
        }
    }
}

macro_rules! values {
    ($($(#[$text:meta])* $variant:ident($type:ty) = $getter:ident;)*) => {
        #[derive(Debug, Clone, PartialEq)]
        pub enum Value { $($(#[$text])* $variant($type),)* }

        impl Value {
            $(pub(crate) fn $getter(self) -> Option<$type> {
                match self {
                    Self::$variant(value) => Some(value),
                    _ => None,
                }
            })*
        }
    };
}

values! {
    Effect(Effect) = effect;
    Level(Level) = level;
    Speed(u8) = speed;
    Colour(Rgb) = colour;
    Switch(bool) = switch;
    Zones(Zones) = zones;
    Latency(Latency) = latency;
    /// `None` is a light without a colour of its own.
    Light(Option<KeyLight>) = light;
    /// `None` is the factory function.
    Action(Option<Action>) = action;
    Macro(Option<Macro>) = into_macro;
    /// Empty for a profile without a name.
    Name(String) = name;
}

impl Value {
    /// See [`Target::renumbered`].
    pub(crate) fn renumbered(self, old: u8, new: u8) -> Self {
        match self {
            Self::Macro(Some(mut found)) if found.id == old => {
                found.id = new;
                Self::Macro(Some(found))
            }
            Self::Action(Some(Action::Macro(id))) if id == old => {
                Self::Action(Some(Action::Macro(new)))
            }
            other => other,
        }
    }

    /// True if the keyboard would not see a difference.
    pub fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Speed(a), Self::Speed(b)) => speed_to_wire(*a) == speed_to_wire(*b),
            (Self::Light(Some(a)), Self::Light(Some(b))) => a.looks_like(*b),
            _ => self == other,
        }
    }

    /// Like [`Self::same`], but without what only this computer knows.
    pub(crate) fn same_on_keyboard(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Macro(Some(a)), Self::Macro(Some(b))) => {
                (a.repeat, &a.events) == (b.repeat, &b.events)
            }
            _ => self.same(other),
        }
    }
}

/// `None` if nobody knows the value.
pub fn stored(settings: &Settings, target: Target) -> Option<Value> {
    let (slot, part) = match target {
        Target::Slot(slot, part) => (slot, part),
        Target::CapsIndicator => return settings.caps_indicator.map(Value::Switch),
        Target::Macro(id) => return Some(Value::Macro(settings.find_macro(id).ok().cloned())),
        Target::ProfileName(profile) => {
            let name = settings.profile_names.get(&profile);
            return Some(Value::Name(name.cloned().unwrap_or_default()));
        }
    };
    let values = settings.slot(slot)?;
    let lighting = values.lighting.as_ref();
    match part {
        Part::Effect => Some(Value::Effect(values.shown()?.effect)),
        Part::Brightness => Some(Value::Level(values.shown()?.brightness)),
        Part::Speed => Some(Value::Speed(lighting?.speed)),
        Part::Colour => Some(Value::Colour(lighting?.colour?)),
        Part::Multicolour => Some(Value::Switch(lighting?.colour.is_none())),
        Part::WinLock => values.win_lock.map(Value::Switch),
        Part::KeyColoursShown => values.key_colours.map(Value::Switch),
        Part::Zones => values.zones.map(Value::Zones),
        Part::Latency => values.latency.map(Value::Latency),
        Part::KeyBrightness => values.key_brightness.map(Value::Level),
        Part::Light(led) => Some(Value::Light(values.key_lights.as_ref()?.get(led))),
        Part::Key(index) => Some(Value::Action(values.keys.as_ref()?.get(&index).copied())),
    }
}

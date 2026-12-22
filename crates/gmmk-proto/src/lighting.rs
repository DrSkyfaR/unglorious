//! Whole-board effects and per-key colours.

use serde::{Deserialize, Serialize};

use crate::{
    Command, Frame, Invalid, Level, Slot,
    layout::{Layout, side_lights},
    options::speed_to_wire,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Per-key records have no brightness field, so the colour is scaled.
    fn scaled(self, percent: u8) -> Self {
        let scale = |c: u8| ((u32::from(c) * u32::from(percent) + 50) / 100) as u8;
        Self(scale(self.0), scale(self.1), scale(self.2))
    }
}

impl std::fmt::Display for Rgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }
}

impl From<Rgb> for String {
    fn from(rgb: Rgb) -> String {
        rgb.to_string()
    }
}

impl std::str::FromStr for Rgb {
    type Err = Invalid;
    fn from_str(text: &str) -> Result<Self, Invalid> {
        let hex = text.strip_prefix('#').unwrap_or(text);
        let valid = hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit());
        let value = u32::from_str_radix(hex, 16).ok().filter(|_| valid);
        let [_, r, g, b] = value
            .ok_or_else(|| Invalid::new(format!("'{text}' is not a colour like FF8000")))?
            .to_be_bytes();
        Ok(Self(r, g, b))
    }
}

impl TryFrom<String> for Rgb {
    type Error = Invalid;
    fn try_from(text: String) -> Result<Self, Invalid> {
        text.parse()
    }
}

/// Which colours an effect accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColourChoice {
    None,
    SingleOnly,
    SingleOrMulti,
}

macro_rules! effects {
    ($($variant:ident = $id:literal, $slug:literal, $choice:ident;)*) => {
        /// Built-in effects; the discriminant is the wire value.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum Effect { $(#[serde(rename = $slug)] $variant = $id,)* }

        impl Effect {
            pub const ALL: &'static [Effect] = &[$(Effect::$variant),*];

            /// `None` for a number that no known firmware has.
            pub fn from_wire(id: u8) -> Option<Self> {
                Self::ALL.iter().copied().find(|effect| *effect as u8 == id)
            }

            pub fn slug(self) -> &'static str {
                match self { $(Self::$variant => $slug),* }
            }

            pub fn colour_choice(self) -> ColourChoice {
                match self { $(Self::$variant => ColourChoice::$choice),* }
            }
        }
    };
}

effects! {
    Off = 0, "off", None;
    Glorious = 1, "glorious", None;
    Wave1 = 2, "wave-1", SingleOrMulti;
    Wave2 = 3, "wave-2", SingleOrMulti;
    Spiral = 4, "spiral", SingleOrMulti;
    Acid = 5, "acid", None;
    Breathing = 6, "breathing", SingleOnly;
    Static = 7, "static", SingleOrMulti;
    Ripple = 8, "ripple", SingleOrMulti;
    Trace = 9, "trace", SingleOrMulti;
    FastTrace = 10, "fast-trace", SingleOrMulti;
    Matrix2 = 11, "matrix-2", SingleOrMulti;
    Matrix3 = 12, "matrix-3", SingleOrMulti;
    Rainbow = 13, "rainbow", None;
    Heartbeat = 14, "heartbeat", None;
    Digital = 15, "digital", SingleOrMulti;
    Kamehameha = 16, "kamehameha", SingleOrMulti;
    Pingpong = 17, "pingpong", SingleOrMulti;
    Surmount = 18, "surmount", SingleOrMulti;
}

impl std::str::FromStr for Effect {
    type Err = Invalid;
    fn from_str(text: &str) -> Result<Self, Invalid> {
        Self::ALL
            .iter()
            .copied()
            .find(|effect| effect.slug().eq_ignore_ascii_case(text))
            .ok_or_else(|| Invalid::new(format!("unknown effect '{text}'")))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lighting {
    pub effect: Effect,
    /// Percent; the keyboard has 20 steps.
    pub brightness: u8,
    /// Percent; higher is faster.
    pub speed: u8,
    /// `None` means multicolour, where the effect supports it.
    pub colour: Option<Rgb>,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            effect: Effect::Glorious,
            brightness: 100,
            speed: 50,
            colour: None,
        }
    }
}

impl Lighting {
    pub fn brightness_level(&self) -> Level {
        Level::from_percent(self.brightness)
    }

    fn is_multicolour(&self) -> bool {
        match self.effect.colour_choice() {
            ColourChoice::None => self.effect != Effect::Off,
            ColourChoice::SingleOnly => false,
            ColourChoice::SingleOrMulti => self.colour.is_none(),
        }
    }

    /// The frame names no slot: the keyboard uses the one of the frame before.
    /// Send it only right after the properties of the same slot.
    pub fn effect_frame(&self) -> Frame {
        let mut frame = Frame::new(Command::Effect);
        frame.set(2, self.effect as u8);
        frame.set(8, speed_to_wire(self.speed));
        frame.set(9, self.brightness_level().get());
        let multicolour = u8::from(self.is_multicolour());
        frame.set(10, multicolour);
        frame.set(12, multicolour);
        let Rgb(r, g, b) = self.colour.unwrap_or(Rgb(0xFF, 0xFF, 0xFF));
        frame.set(15, r);
        frame.set(16, g);
        frame.set(17, b);
        frame
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyLight {
    pub colour: Rgb,
    pub brightness: u8,
    #[serde(default)]
    pub breathing: bool,
}

impl KeyLight {
    fn wire(self) -> [u8; 4] {
        let Rgb(r, g, b) = self.colour.scaled(self.brightness.min(100));
        [if self.breathing { 0xFE } else { 0xFF }, r, g, b]
    }

    /// True if both come out as the same record, so that a colour read from the
    /// keyboard cannot be told apart from the stored one.
    pub fn looks_like(self, other: Self) -> bool {
        self.wire() == other.wire()
    }
}

/// Colours of single LEDs of one profile and layer, by LED index.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct KeyLights(std::collections::BTreeMap<u8, KeyLight>);

impl KeyLights {
    pub(crate) const PAGES: u8 = 3;
    pub(crate) const PER_PAGE: u8 = 40;

    fn check(layout: Layout, led: u8) -> Result<(), Invalid> {
        let is_key = layout.keys().iter().any(|key| key.led_index == Some(led));
        if is_key || side_lights().contains(&led) {
            return Ok(());
        }
        Err(Invalid::new(format!("this keyboard has no light {led}")))
    }

    /// `None` removes the colour.
    pub fn set(&mut self, layout: Layout, led: u8, light: Option<KeyLight>) -> Result<(), Invalid> {
        Self::check(layout, led)?;
        match light {
            Some(light) => self.0.insert(led, light),
            None => self.0.remove(&led),
        };
        Ok(())
    }

    pub fn iter(&self) -> impl Iterator<Item = (u8, KeyLight)> + '_ {
        self.0.iter().map(|(led, light)| (*led, *light))
    }

    pub fn get(&self, led: u8) -> Option<KeyLight> {
        self.0.get(&led).copied()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Always all pages: an omitted page would keep its old colours.
    /// Checks the lights again, because they may come from a file.
    /// `brightness` applies to all key colours of the slot.
    pub fn frames(
        &self,
        layout: Layout,
        slot: Slot,
        brightness: Level,
    ) -> Result<Vec<Frame>, Invalid> {
        for (led, _) in self.iter() {
            Self::check(layout, led)?;
        }
        Ok((0..Self::PAGES)
            .map(|page| {
                let mut frame = Frame::for_slot(Command::KeyLights, slot);
                frame.set(4, 0x53);
                frame.set(5, page);
                frame.set(6, brightness.get());
                for (led, light) in self.iter().filter(|(led, _)| led / Self::PER_PAGE == page) {
                    let base = 8 + 5 * usize::from(led % Self::PER_PAGE);
                    let [mode, r, g, b] = light.wire();
                    for (offset, value) in [mode, led, r, g, b].into_iter().enumerate() {
                        frame.set(base + offset, value);
                    }
                }
                // Only the first page erases the old colours.
                if page == 0 {
                    frame.wait_for_erase()
                } else {
                    frame
                }
            })
            .collect())
    }
}

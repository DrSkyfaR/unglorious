//! Supported boards and the ids that must never be touched.

use crate::{Effect, layout::Layout};

pub const VENDOR_ID: u16 = 0x320F;
/// Collection that takes the configuration feature report.
pub const SET_USAGE: (u16, u16) = (0xFF01, 0x0001);
/// Collection that reports events from the keyboard.
pub const EVENT_USAGE: (u16, u16) = (0xFF00, 0xFF00);
/// `bcdDevice` of a board that waits for a firmware repair.
pub const RECOVERY_VERSION: u16 = 0x2000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Model {
    pub product_id: u16,
    pub name: &'static str,
    pub layout: Layout,
    pub hardware_revision: u8,
}

pub const MODELS: [Model; 4] = [
    Model {
        product_id: 0x5044,
        name: "GMMK PRO ANSI",
        layout: Layout::Ansi,
        hardware_revision: 1,
    },
    Model {
        product_id: 0x5046,
        name: "GMMK PRO ISO",
        layout: Layout::Iso,
        hardware_revision: 1,
    },
    Model {
        product_id: 0x5092,
        name: "GMMK PRO ANSI",
        layout: Layout::Ansi,
        hardware_revision: 2,
    },
    Model {
        product_id: 0x5093,
        name: "GMMK PRO ISO",
        layout: Layout::Iso,
        hardware_revision: 2,
    },
];

impl Model {
    pub fn find(vendor_id: u16, product_id: u16) -> Option<&'static Model> {
        MODELS
            .iter()
            .find(|m| vendor_id == VENDOR_ID && m.product_id == product_id)
    }
}

/// What the firmware of a keyboard is known to do. If in doubt, the least.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Firmware {
    is_0017: bool,
}

impl Firmware {
    /// Only this board was analysed. The others count their versions separately.
    const ANALYSED: u16 = 0x5046;

    pub fn new(product_id: u16, version: Option<u16>) -> Self {
        let newer = version.is_some_and(|v| v >= 0x0017 && v != RECOVERY_VERSION);
        Self {
            is_0017: product_id == Self::ANALYSED && newer,
        }
    }

    /// Highest usage that is sent together with a modifier.
    pub fn highest_combo_usage(self) -> u8 {
        if self.is_0017 { 0x67 } else { 0x57 }
    }

    /// Older ones take the latency only from the Fn key.
    pub fn takes_latency(self) -> bool {
        self.is_0017
    }

    /// Older ones cannot switch the keys or the side lights off separately.
    pub fn takes_zones(self) -> bool {
        self.is_0017
    }

    pub fn has_fixed_speed(self, effect: Effect) -> bool {
        match effect {
            Effect::Off | Effect::Glorious | Effect::Pingpong => true,
            Effect::Breathing => !self.is_0017,
            Effect::Static => self.is_0017,
            _ => false,
        }
    }
}

/// True for a keyboard of this vendor that is in firmware update mode.
pub fn is_bootloader(vendor_id: u16, product_id: u16) -> bool {
    vendor_id == VENDOR_ID && (0xB000..=0xB0FF).contains(&product_id)
}

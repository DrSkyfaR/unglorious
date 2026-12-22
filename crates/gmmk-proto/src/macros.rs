//! On-board macros: event list and repeat mode.

use serde::{Deserialize, Serialize};

use crate::{Command, Frame, Invalid, Slot, layout::KEY_COUNT};

/// Largest delay the 15-bit field can hold.
pub const MAX_DELAY_MS: u16 = 0x7FFF;
/// One more would fit, but the keyboard would then look for the end of the list in
/// a byte that is left over from older data.
pub const MAX_EVENTS: usize = 81;

/// Keys, modifiers and mouse buttons 1-3. The firmware reads past its tables or
/// presses other keys for everything else.
fn is_playable(usage: u8) -> bool {
    matches!(usage, 0x04..=0x67 | 0xE0..=0xE7 | 0xB0..=0xB2)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MacroEvent {
    pub usage: u8,
    pub pressed: bool,
    /// Wait until the next event.
    pub delay_ms: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RepeatMode {
    #[default]
    Once,
    WhileHeld,
    Toggle,
}

impl RepeatMode {
    /// The vendor application has the last two the wrong way round.
    fn wire(self) -> u16 {
        match self {
            Self::Once => 1,
            Self::WhileHeld => 0x0000,
            Self::Toggle => 0xFFFF,
        }
    }

    /// `None` for a fixed number of repeats, which cannot be stored here yet.
    pub fn from_wire(mode: u16) -> Option<Self> {
        [Self::Once, Self::WhileHeld, Self::Toggle]
            .into_iter()
            .find(|known| known.wire() == mode)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Macro {
    pub id: u8,
    pub name: String,
    #[serde(default)]
    pub repeat: RepeatMode,
    pub events: Vec<MacroEvent>,
}

impl Macro {
    /// Rejects what the vendor application would silently cut or corrupt.
    pub fn check(&self) -> Result<(), Invalid> {
        let fail = |message: String| Err(Invalid::new(format!("macro '{}': {message}", self.name)));
        if self.id == 0 {
            return fail("id 0 is not allowed".into());
        }
        if self.events.is_empty() || self.events.len() > MAX_EVENTS {
            return fail(format!(
                "{} events, allowed are 1-{MAX_EVENTS}",
                self.events.len()
            ));
        }
        let mut held = Vec::new();
        for event in &self.events {
            if !is_playable(event.usage) {
                return fail(format!(
                    "usage {:02X} is not possible, allowed are 04-67, E0-E7 and B0-B2",
                    event.usage
                ));
            }
            if event.delay_ms > MAX_DELAY_MS {
                return fail(format!("a delay is longer than {MAX_DELAY_MS} ms"));
            }
            match (
                event.pressed,
                held.iter().position(|usage| *usage == event.usage),
            ) {
                (true, None) => held.push(event.usage),
                (false, Some(position)) => drop(held.remove(position)),
                (true, Some(_)) => return fail("a key is pressed twice without release".into()),
                (false, None) => return fail("a key is released but was never pressed".into()),
            }
        }
        if !held.is_empty() {
            return fail("a key is never released and would stay pressed".into());
        }
        Ok(())
    }

    pub fn data_frame(&self) -> Result<Frame, Invalid> {
        self.check()?;
        let mut frame = Frame::new(Command::MacroData);
        frame.set(2, self.id);
        for (position, event) in self.events.iter().enumerate() {
            let [high, low] = event.delay_ms.max(1).to_be_bytes();
            let base = 8 + 3 * position;
            frame.set(base, high | if event.pressed { 0x80 } else { 0 });
            frame.set(base + 1, low);
            frame.set(base + 2, event.usage);
        }
        Ok(frame)
    }
}

/// Repeat modes of all keys of a layer that run a macro.
pub fn modes_frame(slot: Slot, modes: impl IntoIterator<Item = (u8, RepeatMode)>) -> Frame {
    let mut frame = Frame::for_slot(Command::MacroModes, slot);
    for (index, mode) in modes {
        assert!(usize::from(index) < KEY_COUNT, "key index {index}");
        let base = 8 + 2 * usize::from(index);
        let [high, low] = mode.wire().to_be_bytes();
        frame.set(base, high);
        frame.set(base + 1, low);
    }
    frame
}

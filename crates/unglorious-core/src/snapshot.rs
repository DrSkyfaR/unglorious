//! What a keyboard answered in one go.

use gmmk_proto::{
    Answer, Command, Frame, Query, Slot,
    reading::Page,
    state::{self, ActiveState, KeymapState, LightState, MacroModes, SlotTable},
};

/// Raw answers and their meaning. Only the reader makes one, so holding one
/// means that the data came from a keyboard and not from a settings file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub active: ActiveState,
    pub slots: SlotTable,
    answers: Vec<Answer>,
}

impl Snapshot {
    pub(crate) fn new(active: ActiveState, slots: SlotTable, answers: Vec<Answer>) -> Self {
        Self {
            active,
            slots,
            answers,
        }
    }

    /// Values that the first answer and the table of all slots give differently.
    /// Either a change waits for the next switch of the slot, or this firmware
    /// orders the table in another way, and then its values are not what they seem.
    pub fn contradictions(&self) -> Vec<&'static str> {
        let active = &self.active;
        let Some(stored) = self.slots.get(active.slot) else {
            return vec!["active slot"];
        };
        let caps = self.slots.caps_indicator.known();
        [
            ("effect", stored.effect.known() == Some(active.effect)),
            ("Win lock", stored.win_lock.known() == Some(active.win_lock)),
            (
                "key colours on or off",
                stored.key_colours.known() == Some(active.key_colours),
            ),
            ("Caps Lock indicator", caps == Some(active.caps_indicator)),
        ]
        .into_iter()
        .filter_map(|(name, same)| (!same).then_some(name))
        .collect()
    }

    /// Raw answers in the order of reading.
    pub fn answers(&self) -> &[Answer] {
        &self.answers
    }

    pub fn answer(&self, query: Query) -> Option<&Answer> {
        self.answers.iter().find(|answer| answer.query() == query)
    }

    /// `None` if key maps were not read. The same goes for the ones below.
    pub fn keymap(&self, slot: Slot) -> Option<KeymapState> {
        KeymapState::parse(self.answer(Query::Keymap(slot))?).ok()
    }

    pub fn macro_modes(&self, slot: Slot) -> Option<MacroModes> {
        MacroModes::parse(self.answer(Query::MacroModes(slot))?).ok()
    }

    pub fn key_lights(&self, slot: Slot) -> Option<Vec<(u8, LightState)>> {
        let mut lights = Vec::new();
        for page in Page::ALL {
            let answer = self.answer(Query::KeyLights(slot, page))?;
            lights.extend(state::key_lights(answer).ok()?);
        }
        Some(lights)
    }

    /// True if the keyboard already has exactly what this frame would store.
    pub(crate) fn holds(&self, frame: &Frame) -> bool {
        let bytes = frame.as_bytes();
        if frame.command() == Command::MacroData {
            return self.has_same(Query::MacroData(bytes[2]), frame, 8..256);
        }
        let Ok(slot) = Slot::new(bytes[2], bytes[3]) else {
            return false;
        };
        let settings = self.answer(Query::Slots).map(Answer::as_bytes);
        let stored = |offset: usize| {
            let position = usize::from((slot.profile() - 1) * Slot::COUNT + slot.layer() - 1);
            settings.map(|data| data[8 + 16 * position + offset])
        };
        match frame.command() {
            Command::Commit => self.active.slot == slot,
            // Colour and speed of an effect cannot be read.
            Command::Effect | Command::MacroData => false,
            Command::Keymap => self.has_same(Query::Keymap(slot), frame, 8..248),
            Command::MacroModes => self.has_same(Query::MacroModes(slot), frame, 8..248),
            Command::KeyLights => {
                let page = Page::ALL.into_iter().find(|page| *page as u8 == bytes[5]);
                stored(6) == Some(bytes[6])
                    && page.is_some_and(|page| {
                        self.has_same(Query::KeyLights(slot, page), frame, 8..208)
                    })
            }
            Command::Properties => {
                let same = [(2, 4), (3, 5), (4, 6), (7, 8), (8, 9), (9, 10)];
                settings.is_some_and(|data| data[158] == bytes[7])
                    && same
                        .iter()
                        .all(|(at, sent)| stored(*at) == Some(bytes[*sent]))
            }
        }
    }

    fn has_same(&self, query: Query, frame: &Frame, range: std::ops::Range<usize>) -> bool {
        self.answer(query)
            .is_some_and(|answer| answer.as_bytes()[range.clone()] == frame.as_bytes()[range])
    }
}

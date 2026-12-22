//! Changes that are not on the keyboard yet, on top of what is known.

use std::collections::{BTreeMap, BTreeSet};

use gmmk_proto::{Effect, KeyLight, Level, Rgb, Slot, lighting::ColourChoice};
use serde::{Deserialize, Serialize};
use unglorious_core::Settings;

use crate::{
    editor::plays,
    known::{Board, Known},
    value::{Group, Part, Target, Value, stored},
};

pub(crate) const WHITE: Rgb = Rgb(0xFF, 0xFF, 0xFF);

/// What has to be settled before the changes can be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    /// The present functions are unknown; all other keys go back to the factory.
    ReplaceKeys(Slot),
    /// The present key colours are unknown; all others are removed.
    ReplaceKeyColours(Slot),
    /// The effect travels with every switch, so one has to be chosen.
    ChooseEffect(Slot),
    /// Colour and speed travel together, and the colour is unknown.
    ChooseColour(Slot),
}

impl Need {
    /// False if the user has to choose something instead of agreeing.
    pub fn can_confirm(self) -> bool {
        matches!(self, Self::ReplaceKeys(_) | Self::ReplaceKeyColours(_))
    }

    pub fn slot(self) -> Slot {
        match self {
            Self::ReplaceKeys(slot)
            | Self::ReplaceKeyColours(slot)
            | Self::ChooseEffect(slot)
            | Self::ChooseColour(slot) => slot,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Draft {
    edits: BTreeMap<Target, Value>,
    /// A write was interrupted here, so nobody knows what the keyboard holds.
    pub(crate) incomplete: BTreeSet<(Slot, Group)>,
    /// The same for colour and speed of an effect. The keyboard never returns
    /// them, so only a complete write ends this, and never a read.
    pub(crate) looks: BTreeSet<Slot>,
    pub(crate) confirmed: BTreeSet<Need>,
    /// See [`Known::doubtful`].
    doubtful: BTreeSet<(Slot, Group)>,
    /// Numbers of macros made here that are not saved yet.
    pub(crate) created: BTreeSet<u8>,
    /// Names and macros on their way to the file. As with `writing`, a change
    /// back has to be kept, or the late answer would bring the old change back.
    pub(crate) saving: BTreeSet<Target>,
    /// A write is running. What is known now will soon be old, so also a change
    /// back to it has to be kept.
    pub(crate) writing: bool,
}

impl Draft {
    pub fn edit(&self, target: Target) -> Option<&Value> {
        self.edits.get(&target)
    }

    /// `None` goes back to what is known.
    pub(crate) fn set(&mut self, known: &Settings, target: Target, value: Option<Value>) {
        match value {
            Some(value) if self.keeps(known, target, &value) => {
                self.edits.insert(target, value);
            }
            _ => {
                self.edits.remove(&target);
            }
        }
    }

    /// What is known does not count here, so also a change back to it is one.
    fn is_uncertain(&self, target: Target) -> bool {
        let is_open = match target {
            Target::Slot(slot, part) => {
                self.incomplete.contains(&(slot, part.group()))
                    || part.is_look() && self.looks.contains(&slot)
            }
            _ => false,
        };
        self.writing || is_open || self.saving.contains(&target)
    }

    fn keeps(&self, known: &Settings, target: Target, value: &Value) -> bool {
        self.is_uncertain(target)
            || stored(known, target).is_none_or(|present| !present.same(value))
    }

    /// Drops everything the keyboard has by now. Call this with each new state.
    pub(crate) fn settle(&mut self, known: &Known) {
        self.incomplete
            .retain(|(slot, group)| !known.origin.has_read(*slot, *group));
        self.doubtful.clone_from(&known.doubtful);
        self.tidy(&known.settings);
    }

    /// All frames of these groups have arrived.
    pub(crate) fn completed(&mut self, groups: &BTreeSet<(Slot, Group)>) {
        self.incomplete.retain(|group| !groups.contains(group));
        self.looks
            .retain(|slot| !groups.contains(&(*slot, Group::Light)));
        self.confirmed.clear();
    }

    /// Gives a macro made here another number, everywhere.
    pub(crate) fn renumber(&mut self, old: u8, new: u8) {
        self.edits = std::mem::take(&mut self.edits)
            .into_iter()
            .map(|(target, value)| (target.renumbered(old, new), value.renumbered(old, new)))
            .collect();
        self.saving = std::mem::take(&mut self.saving)
            .into_iter()
            .map(|target| target.renumbered(old, new))
            .collect();
        if self.created.remove(&old) {
            self.created.insert(new);
        }
    }

    /// Macros made here whose number means another macro by now.
    pub(crate) fn taken(&self, known: &Known) -> Vec<u8> {
        let is_taken = |id: &u8| {
            let Some(Value::Macro(Some(ours))) = self.edit(Target::Macro(*id)) else {
                return false;
            };
            let other = known.settings.find_macro(*id);
            known.is_foreign(*id) || other.is_ok_and(|other| other != ours)
        };
        self.created.iter().copied().filter(is_taken).collect()
    }

    /// The end of a write. Drops changes that are none.
    pub(crate) fn tidy(&mut self, known: &Settings) {
        self.writing = false;
        let edits = std::mem::take(&mut self.edits);
        for (target, value) in edits {
            self.set(known, target, Some(value));
        }
    }

    /// Notes a write that stopped somewhere. What it wanted to store has to be
    /// kept completely, because the keyboard may have lost the old data.
    pub(crate) fn interrupted(&mut self, known: &Settings, write: &Unfinished, board: Board) {
        self.incomplete.extend(&write.groups);
        self.looks.extend(&write.looks);
        for &(slot, group) in &write.groups {
            let mut targets: Vec<Target> = parts(group, board)
                .into_iter()
                .map(|part| Target::Slot(slot, part))
                .collect();
            if group == Group::Light {
                targets.push(Target::CapsIndicator);
            }
            if group == Group::Keys {
                let keys = write.wanted.slot(slot).and_then(|v| v.keys.as_ref());
                let played = keys.into_iter().flat_map(|keys| keys.values().copied());
                targets.extend(played.filter_map(plays).map(Target::Macro));
            }
            for target in targets {
                // The user may have gone on editing meanwhile.
                if !self.edits.contains_key(&target) {
                    self.set(known, target, stored(&write.wanted, target));
                }
            }
        }
    }

    /// Drops changes that were set back to what is known before.
    pub(crate) fn discard(&mut self, targets: impl Fn(Target) -> bool) {
        let mut edits = std::mem::take(&mut self.edits);
        edits.retain(|target, _| !targets(*target) || self.is_uncertain(*target));
        self.edits = edits;
    }

    pub(crate) fn targets(&self) -> impl Iterator<Item = Target> + '_ {
        self.edits.keys().copied()
    }

    pub fn on<'a>(&'a self, known: &'a Settings, board: Board) -> Wanted<'a> {
        Wanted {
            known,
            draft: self,
            board,
        }
    }
}

/// A write that did not reach its end. Also kept as a note next to the settings
/// file, for the case that the program ends in the middle of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unfinished {
    pub groups: BTreeSet<(Slot, Group)>,
    /// Slots that got colour and speed too.
    pub looks: BTreeSet<Slot>,
    /// The settings file before the write.
    pub before: Settings,
    pub wanted: Settings,
}

impl Unfinished {
    /// Forgets the slots that were written with success since then.
    pub(crate) fn still_open(mut self, file: &Settings) -> Self {
        let is_open = |slot: Slot| self.before.slot(slot) == file.slot(slot);
        self.groups.retain(|(slot, _)| is_open(*slot));
        self.looks.retain(|slot| is_open(*slot));
        self
    }
}

/// All parts of a group on this keyboard.
fn parts(group: Group, board: Board) -> Vec<Part> {
    match group {
        Group::Keys => board.assignable().map(Part::Key).collect(),
        Group::KeyColours => {
            let lights = board.leds().map(Part::Light);
            lights.chain([Part::KeyBrightness]).collect()
        }
        Group::Light => {
            use Part::*;
            let all = [
                Effect,
                Brightness,
                Speed,
                Colour,
                Multicolour,
                WinLock,
                KeyColoursShown,
                Zones,
                Latency,
            ];
            all.into_iter().filter(|part| board.takes(*part)).collect()
        }
    }
}

/// The state the user wants: what is known with the changes on top.
#[derive(Clone, Copy)]
pub struct Wanted<'a> {
    pub known: &'a Settings,
    pub draft: &'a Draft,
    pub board: Board,
}

impl Wanted<'_> {
    pub fn get(&self, target: Target) -> Option<Value> {
        let edit = self.draft.edit(target).cloned();
        edit.or_else(|| stored(self.known, target))
    }

    fn part(&self, slot: Slot, part: Part) -> Option<Value> {
        self.get(Target::Slot(slot, part))
    }

    pub fn effect(&self, slot: Slot) -> Option<Effect> {
        self.part(slot, Part::Effect)?.effect()
    }

    pub fn brightness(&self, slot: Slot) -> Option<Level> {
        self.part(slot, Part::Brightness)?.level()
    }

    pub fn speed(&self, slot: Slot) -> Option<u8> {
        self.part(slot, Part::Speed)?.speed()
    }

    /// The single colour. An effect that needs one but was stored without shows
    /// white.
    pub fn colour(&self, slot: Slot) -> Option<Rgb> {
        let colour = self.part(slot, Part::Colour).and_then(Value::colour);
        let needs_one = self.choice(slot) == Some(ColourChoice::SingleOnly);
        let has_none = needs_one && self.multicolour_switch(slot) == Some(true);
        colour.or(has_none.then_some(WHITE))
    }

    fn multicolour_switch(&self, slot: Slot) -> Option<bool> {
        self.part(slot, Part::Multicolour)?.switch()
    }

    /// Whether the effect runs in many colours.
    pub fn multicolour(&self, slot: Slot) -> Option<bool> {
        match self.choice(slot)? {
            ColourChoice::None => Some(self.effect(slot)? != Effect::Off),
            ColourChoice::SingleOnly => Some(false),
            ColourChoice::SingleOrMulti => self.multicolour_switch(slot),
        }
    }

    pub fn choice(&self, slot: Slot) -> Option<ColourChoice> {
        self.effect(slot).map(Effect::colour_choice)
    }

    pub fn light(&self, slot: Slot, led: u8) -> Option<Option<KeyLight>> {
        self.part(slot, Part::Light(led))?.light()
    }

    /// All keys that play a macro: slot, key index and number of the macro.
    pub fn macro_keys(&self) -> Vec<(Slot, u8, u8)> {
        let mut found = Vec::new();
        for slot in Slot::all() {
            for index in self.board.assignable() {
                let action = self.part(slot, Part::Key(index)).and_then(Value::action);
                let id = action.flatten().and_then(plays);
                found.extend(id.map(|id| (slot, index, id)));
            }
        }
        found
    }

    /// Slots to write for a changed macro. The keyboard keeps the events once and
    /// the repeat mode with every key.
    fn macro_slots(&self, id: u8, view: Slot) -> Vec<Slot> {
        let macro_of = |value: Option<Value>| value.and_then(Value::into_macro).flatten();
        let new = macro_of(self.get(Target::Macro(id)));
        let old = macro_of(stored(self.known, Target::Macro(id)));
        let same_mode = new.map(|m| m.repeat) == old.map(|m| m.repeat);
        let keys = self.macro_keys().into_iter();
        let mut slots: Vec<Slot> = keys.filter(|key| key.2 == id).map(|key| key.0).collect();
        slots.dedup();
        if same_mode {
            slots.sort_by_key(|slot| *slot != view);
            slots.truncate(1);
        }
        slots
    }

    /// False for a value the present effect does not use. It stays for later.
    fn counts(&self, target: Target) -> bool {
        let Target::Slot(slot, part) = target else {
            return !matches!(target, Target::ProfileName(_));
        };
        let choice = self.choice(slot);
        match part {
            Part::Multicolour => choice == Some(ColourChoice::SingleOrMulti),
            Part::Colour => {
                choice.is_some_and(|c| c != ColourChoice::None)
                    && self.multicolour(slot) != Some(true)
            }
            Part::Speed => self.effect(slot).is_some_and(|e| self.has_speed(e)),
            _ => true,
        }
    }

    /// Whether the speed of an effect can be seen and set.
    pub fn has_speed(&self, effect: Effect) -> bool {
        effect != Effect::Static && !self.board.firmware().has_fixed_speed(effect)
    }

    /// Changes that still have to be written. Names and macros that no key plays
    /// stay on this computer.
    pub fn pending(&self) -> Vec<Target> {
        let has_macros = self.draft.targets().any(|t| matches!(t, Target::Macro(_)));
        let played = if has_macros {
            self.macro_keys()
        } else {
            Vec::new()
        };
        let differs = |target: &Target| {
            let now = stored(self.known, *target);
            let edit = self.draft.edit(*target);
            if let Target::Macro(id) = target
                && !played.iter().any(|key| key.2 == *id)
            {
                return false;
            }
            edit.is_some_and(|edit| now.is_none_or(|now| !now.same_on_keyboard(edit)))
        };
        let targets = self.draft.targets();
        targets
            .filter(|target| self.counts(*target) && differs(target))
            .collect()
    }

    /// Whether an interrupted write left this open.
    pub(crate) fn is_unfinished(&self, slot: Slot, group: Group) -> bool {
        self.draft.incomplete.contains(&(slot, group))
            || group == Group::Light && self.draft.looks.contains(&slot) && self.sends_look(slot)
    }

    /// What has to be written, as the keyboard takes it. The Caps Lock indicator
    /// belongs to all slots and travels with the one in `view`.
    pub fn groups(&self, view: Slot) -> BTreeSet<(Slot, Group)> {
        let mut groups = self.draft.incomplete.clone();
        // Unknown ones are shown as unknown, so there is nothing to repair.
        let looks = self
            .draft
            .looks
            .iter()
            .filter(|slot| self.sends_look(**slot));
        groups.extend(looks.map(|slot| (*slot, Group::Light)));
        for target in self.pending() {
            match target {
                Target::Slot(slot, part) => drop(groups.insert((slot, part.group()))),
                Target::CapsIndicator => drop(groups.insert((view, Group::Light))),
                Target::Macro(id) => {
                    let slots = self.macro_slots(id, view).into_iter();
                    groups.extend(slots.map(|slot| (slot, Group::Keys)));
                }
                Target::ProfileName(_) => {}
            }
        }
        groups
    }

    /// Everything that is open, whether it was confirmed or not.
    pub fn needs(&self, view: Slot) -> Vec<Need> {
        let mut needs = Vec::new();
        for (slot, group) in self.groups(view) {
            let values = self.known.slot(slot);
            let is_doubtful = self.draft.doubtful.contains(&(slot, group));
            let covers = |mut parts: Box<dyn Iterator<Item = Part> + '_>| {
                parts.all(|part| self.draft.edit(Target::Slot(slot, part)).is_some())
            };
            match group {
                Group::Keys => {
                    let known = !is_doubtful && values.is_some_and(|v| v.keys.is_some());
                    if !known && !covers(Box::new(self.board.assignable().map(Part::Key))) {
                        needs.push(Need::ReplaceKeys(slot));
                    }
                }
                Group::KeyColours => {
                    let known = !is_doubtful && values.is_some_and(|v| v.key_lights.is_some());
                    if !known && !covers(Box::new(self.board.leds().map(Part::Light))) {
                        needs.push(Need::ReplaceKeyColours(slot));
                    }
                }
                Group::Light if self.effect(slot).is_none() => needs.push(Need::ChooseEffect(slot)),
                Group::Light => {
                    let uses_colour = self.multicolour(slot) != Some(true)
                        && self.choice(slot) != Some(ColourChoice::None);
                    if self.sends_look(slot) && uses_colour && self.colour(slot).is_none() {
                        needs.push(Need::ChooseColour(slot));
                    }
                }
            }
        }
        needs
    }

    /// Needs that stop a write.
    pub fn open_needs(&self, view: Slot) -> Vec<Need> {
        let mut needs = self.needs(view);
        needs.retain(|need| !(need.can_confirm() && self.draft.confirmed.contains(need)));
        needs
    }

    /// True if colour and speed are known or chosen. If not, the keyboard keeps
    /// the ones it has stored for the effect.
    pub(crate) fn sends_look(&self, slot: Slot) -> bool {
        let known = self.known.slot(slot).is_some_and(|v| v.lighting.is_some());
        let chosen = [Part::Speed, Part::Colour, Part::Multicolour];
        let is_chosen = |part| {
            let target = Target::Slot(slot, part);
            self.draft.edit(target).is_some() && self.counts(target)
        };
        known || chosen.into_iter().any(is_chosen)
    }
}

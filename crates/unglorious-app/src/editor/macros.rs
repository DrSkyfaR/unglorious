//! Macros of the whole keyboard. Every change keeps the list of events valid, so
//! that a macro can be written at any time.

use std::collections::BTreeSet;

use gmmk_proto::{
    Action, Invalid, Macro, MacroEvent, RepeatMode, Slot,
    macros::{MAX_DELAY_MS, MAX_EVENTS},
};

use super::{Done, Editor, check_name};
use crate::{
    local::{Local, is_used},
    value::{Part, Target, Value, stored},
};

/// Pause after a key that was added without recording.
pub const DEFAULT_DELAY: u16 = 50;

impl Editor {
    /// All macros by number, also those no key uses.
    pub fn macros(&self) -> Vec<Macro> {
        let known = self.known.settings.macros.iter().map(|m| m.id);
        let edited = self.draft.targets().filter_map(|target| match target {
            Target::Macro(id) => Some(id),
            _ => None,
        });
        let ids: BTreeSet<u8> = known.chain(edited).collect();
        ids.into_iter()
            .filter_map(|id| self.find_macro(id))
            .collect()
    }

    /// Keys that play a macro, by key index, on all profiles and layers.
    pub fn macro_keys(&self, id: u8) -> Vec<(Slot, u8)> {
        self.wanted()
            .macro_keys()
            .into_iter()
            .filter_map(|(slot, index, used)| (used == id).then_some((slot, index)))
            .collect()
    }

    /// Adds an empty macro and returns its number.
    pub fn add_macro(&mut self, name: &str) -> Result<u8, Invalid> {
        let name = check_name(name)?;
        let id = self.macro_number(None, |_, present| present.is_none())?;
        self.draft.created.insert(id);
        self.put(Macro {
            id,
            name,
            repeat: RepeatMode::default(),
            events: Vec::new(),
        });
        Ok(id)
    }

    /// Finds a number that no other macro has, starting with the preferred one.
    /// `fits` decides about numbers of macros that are there already.
    pub(crate) fn macro_number(
        &self,
        preferred: Option<u8>,
        fits: impl Fn(u8, Option<&Macro>) -> bool,
    ) -> Result<u8, Invalid> {
        // Where keys were never read, one could play a macro we do not know of.
        let all_seen = Slot::all().all(|slot| {
            let values = self.known.settings.slot(slot);
            let is_known = values.is_some_and(|values| values.keys.is_some());
            is_known || self.known.played.contains_key(&slot)
        });
        let first = if all_seen { 1 } else { 128 };
        let used: BTreeSet<u8> = self.wanted().macro_keys().iter().map(|m| m.2).collect();
        let is_free = |id: &u8| {
            !self.known.is_foreign(*id)
                && match self.find_macro(*id) {
                    Some(found) => fits(*id, Some(&found)),
                    None => *id >= first && !used.contains(id) && fits(*id, None),
                }
        };
        let mut numbers = preferred.into_iter().chain(1..=u8::MAX);
        let id = numbers.find(is_free);
        id.ok_or_else(|| Invalid("there is no room for another macro".into()))
    }

    /// The number was found with [`Self::macro_number`].
    pub(crate) fn created_macro(&mut self, id: u8) {
        self.draft.created.insert(id);
    }

    fn put(&mut self, new: Macro) {
        self.change([(Target::Macro(new.id), Some(Value::Macro(Some(new))))]);
    }

    fn change_macro(&mut self, id: u8, change: impl FnOnce(&mut Macro) -> Done) -> Done {
        let found = self.find_macro(id);
        let mut found = found.ok_or_else(|| Invalid(format!("there is no macro {id}")))?;
        change(&mut found)?;
        self.put(found);
        Ok(())
    }

    pub fn rename_macro(&mut self, id: u8, name: &str) -> Done {
        let name = check_name(name)?;
        self.change_macro(id, |m| {
            m.name = name;
            Ok(())
        })
    }

    pub fn set_macro_repeat(&mut self, id: u8, repeat: RepeatMode) -> Done {
        self.change_macro(id, |m| {
            m.repeat = repeat;
            Ok(())
        })
    }

    /// Replaces the events. An empty list is possible as long as no key plays it.
    pub fn set_macro_events(&mut self, id: u8, events: Vec<MacroEvent>) -> Done {
        let in_use = !self.macro_keys(id).is_empty();
        self.change_macro(id, |m| {
            m.events = events;
            for event in &mut m.events {
                // The keyboard has no shorter wait and would return this one.
                event.delay_ms = event.delay_ms.clamp(1, MAX_DELAY_MS);
            }
            if m.events.is_empty() && !in_use {
                return Ok(());
            }
            m.check()
        })
    }

    /// Changes the events and keeps the macro as it was if that is not possible.
    fn edit_events(&mut self, id: u8, edit: impl FnOnce(&mut Vec<MacroEvent>)) -> Done {
        let found = self.find_macro(id);
        let mut events = found.map(|m| m.events).unwrap_or_default();
        edit(&mut events);
        self.set_macro_events(id, events)
    }

    /// Adds press and release of a key before the event at this position.
    pub fn insert_macro_key(&mut self, id: u8, position: usize, usage: u8) -> Done {
        self.edit_events(id, |events| {
            let position = position.min(events.len());
            let event = |pressed| MacroEvent {
                usage,
                pressed,
                delay_ms: DEFAULT_DELAY,
            };
            events.splice(position..position, [event(true), event(false)]);
        })
    }

    /// Removes an event and the one that belongs to it, so that no key stays
    /// pressed.
    pub fn remove_macro_event(&mut self, id: u8, position: usize) -> Done {
        self.edit_events(id, |events| {
            if let Some(partner) = partner(events, position) {
                events.remove(position.max(partner));
                events.remove(position.min(partner));
            }
        })
    }

    /// Swaps an event with the next one. Both keep their waiting time in place,
    /// because the rhythm of the macro should stay.
    pub fn swap_macro_events(&mut self, id: u8, position: usize) -> Done {
        self.edit_events(id, |events| swap(events, position))
    }

    /// Whether [`Self::swap_macro_events`] would work, for each event.
    pub fn macro_swaps(new: &Macro) -> Vec<bool> {
        let can_swap = |position| {
            let mut other = new.clone();
            swap(&mut other.events, position);
            position + 1 < new.events.len() && other.check().is_ok()
        };
        (0..new.events.len()).map(can_swap).collect()
    }

    pub fn set_macro_delay(&mut self, id: u8, position: usize, millis: u16) -> Done {
        self.edit_events(id, |events| {
            if let Some(event) = events.get_mut(position) {
                event.delay_ms = millis;
            }
        })
    }

    pub fn set_all_macro_delays(&mut self, id: u8, millis: u16) -> Done {
        self.edit_events(id, |events| {
            events.iter_mut().for_each(|e| e.delay_ms = millis);
        })
    }

    /// Also gives the keys that played it their factory function back.
    pub fn delete_macro(&mut self, id: u8) {
        let keys = self.macro_keys(id).into_iter();
        let keys = keys.map(|(slot, index)| {
            let target = Target::Slot(slot, Part::Key(index));
            (target, Some(Value::Action(None)))
        });
        let mut changes: Vec<_> = keys.collect();
        changes.push((Target::Macro(id), Some(Value::Macro(None))));
        self.change(changes);
    }

    /// See [`Local`].
    pub(crate) fn unsaved_local(&self) -> Local {
        let known = &self.known.settings;
        let mut local = Local::default();
        for target in self.draft.targets() {
            match target {
                Target::ProfileName(profile) => {
                    local.names.push((profile, self.profile_name(profile)));
                }
                Target::Macro(id) => {
                    let new = self.find_macro(id);
                    let name = |m: &Option<Macro>| m.as_ref().map(|m| m.name.clone());
                    let old = stored(known, target).and_then(Value::into_macro).flatten();
                    let renamed = new.is_some() && name(&new) != name(&old);
                    let on_its_way = self.draft.saving.contains(&target);
                    if renamed || on_its_way || !is_used(known, id) {
                        local.macros.push((id, new));
                        local.created.extend(self.draft.created.get(&id));
                    }
                }
                _ => {}
            }
        }
        local
    }

    /// The answer is [`Self::local_saved`] or [`Self::local_not_saved`].
    pub(crate) fn saving_local(&mut self, local: &Local) {
        self.draft.saving = local.targets().collect();
    }

    pub(crate) fn local_saved(&mut self, local: &Local) {
        local.apply(&mut self.known.settings);
        for (id, _) in &local.macros {
            self.draft.created.remove(id);
        }
        self.local_not_saved();
    }

    pub(crate) fn local_not_saved(&mut self) {
        self.draft.saving.clear();
        if !self.draft.writing {
            self.draft.tidy(&self.known.settings);
        }
    }
}

fn swap(events: &mut [MacroEvent], position: usize) {
    if position + 1 < events.len() {
        events.swap(position, position + 1);
        let delay = events[position].delay_ms;
        events[position].delay_ms = events[position + 1].delay_ms;
        events[position + 1].delay_ms = delay;
    }
}

/// Position of the release for a press and the other way round.
fn partner(events: &[MacroEvent], position: usize) -> Option<usize> {
    let event = events.get(position)?;
    let matches = |other: &MacroEvent| other.usage == event.usage && other.pressed != event.pressed;
    if event.pressed {
        let after = events[position..].iter().position(matches)?;
        Some(position + after)
    } else {
        events[..position].iter().rposition(matches)
    }
}

/// Turns recorded key presses into a macro. `None` in `delay` keeps the real
/// timing.
#[derive(Debug, Clone, Default)]
pub struct Recorder {
    events: Vec<MacroEvent>,
    held: Vec<u8>,
    last: u64,
}

impl Recorder {
    /// `time` in milliseconds from any start. False if it was left out: repeats
    /// of a held key, and everything that no longer fits.
    pub fn key(&mut self, usage: u8, pressed: bool, time: u64) -> bool {
        let position = self.held.iter().position(|held| *held == usage);
        // Every held key still needs room for its release.
        let room = self.events.len() + self.held.len() + 2 <= MAX_EVENTS;
        match (pressed, position) {
            (true, None) if room => self.held.push(usage),
            (false, Some(position)) => drop(self.held.remove(position)),
            _ => return false,
        }
        if let Some(last) = self.events.last_mut() {
            let waited = time.saturating_sub(self.last).clamp(1, MAX_DELAY_MS.into());
            last.delay_ms = waited as u16;
        }
        self.last = time;
        self.events.push(MacroEvent {
            usage,
            pressed,
            delay_ms: DEFAULT_DELAY,
        });
        true
    }

    pub fn len(&self) -> usize {
        self.events.len()
    }

    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    pub fn is_full(&self) -> bool {
        self.events.len() + self.held.len() + 2 > MAX_EVENTS
    }

    /// Releases what is still held. With a fixed delay all waits are the same.
    pub fn finish(mut self, delay: Option<u16>) -> Vec<MacroEvent> {
        for usage in std::mem::take(&mut self.held) {
            self.events.push(MacroEvent {
                usage,
                pressed: false,
                delay_ms: DEFAULT_DELAY,
            });
        }
        if let Some(delay) = delay {
            self.events.iter_mut().for_each(|e| e.delay_ms = delay);
        }
        self.events
    }
}

/// Number of the macro that an action plays.
pub(crate) fn plays(action: Action) -> Option<u8> {
    match action {
        Action::Macro(id) => Some(id),
        _ => None,
    }
}

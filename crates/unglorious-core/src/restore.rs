//! Writes a backup back to a keyboard.
//!
//! Only what is different gets written, and only what this program understands:
//! the bytes of the file are never sent as they are.

use std::collections::BTreeSet;

use gmmk_proto::{
    Action, Answer, Command, Firmware, Frame, Layout, Macro, MacroEvent, Query, Reading, Slot,
    state::{Assigned, SlotState, macro_events},
};

use crate::{Settings, Shown, SlotSettings, Snapshot, backup::Saved, remember, sequence};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    /// Empty if the keyboard already has everything that can be restored.
    pub frames: Vec<Frame>,
    /// What the frames change, for people.
    pub changes: Vec<String>,
    /// What stays as it is on the keyboard, although the backup has it.
    pub left_out: Vec<String>,
}

/// Compares a backup with the keyboard. Without `live` nothing is taken as equal.
///
/// Planning again with a later read shows whether everything has arrived: then
/// no frames are left.
pub fn plan(saved: &Saved, live: Option<&Snapshot>, layout: Layout, firmware: Firmware) -> Plan {
    let mut target = Settings::default();
    remember(&mut target, &saved.snapshot, layout);
    if target.caps_indicator.is_none() {
        let caps = live.map(|live| live.slots.caps_indicator);
        target.caps_indicator = caps.and_then(Reading::known);
    }
    let mut work = Work {
        old: &saved.snapshot,
        live,
        layout,
        firmware,
        target,
        plan: Plan::default(),
        skipped: Vec::new(),
        can_select: false,
    };
    let active = saved.snapshot.active.slot;
    for slot in Slot::all() {
        work.slot(slot, slot == active);
    }
    work.shared_macros();
    work.unused_macros();
    work.select(active);
    work.plan
}

/// Moves macros that only the settings file had out of the way, if a macro of
/// the keyboard took their number. `after` is `before` with everything that was
/// read.
pub fn keep_own_macros(before: &Settings, after: &mut Settings) {
    for own in &before.macros {
        let is_played = Slot::all()
            .flat_map(|slot| before.keys(slot))
            .any(|(_, action)| action == Action::Macro(own.id));
        let used: BTreeSet<u8> = after.macros.iter().map(|m| m.id).collect();
        let free = (1..=u8::MAX).find(|id| !used.contains(id));
        let read = after.macros.iter_mut().find(|m| m.id == own.id);
        if let Some(read) = read.filter(|read| !is_played && read.events != own.events)
            && let Some(id) = free
        {
            read.name = format!("macro {}", read.id);
            after.macros.push(Macro { id, ..own.clone() });
        }
    }
}

struct Work<'a> {
    old: &'a Snapshot,
    live: Option<&'a Snapshot>,
    layout: Layout,
    firmware: Firmware,
    /// The backup as settings; what we cannot express is `None`.
    target: Settings,
    plan: Plan,
    /// Slots that keep their key functions, although the backup has others.
    skipped: Vec<Slot>,
    /// The active slot of the backup will have a valid effect.
    can_select: bool,
}

/// Names of values of one slot that differ.
#[derive(Default)]
struct Found {
    changed: Vec<String>,
    /// Different too, but the backup has no value we could write.
    unknown: Vec<String>,
}

impl Found {
    fn compare<T: PartialEq>(
        &mut self,
        name: &str,
        old: Option<Reading<T>>,
        live: Option<Reading<T>>,
    ) {
        if old == live {
            return;
        }
        match old.and_then(Reading::known) {
            Some(_) => self.changed.push(name.into()),
            None => self.unknown.push(name.into()),
        }
    }

    /// Nobody knows the value, but a frame has to carry one.
    fn use_factory_value(&mut self, name: &str) {
        self.unknown.retain(|unknown| unknown != name);
        self.changed.push(format!("{name} (factory value)"));
    }
}

fn place(slot: Slot) -> String {
    format!("profile {}, layer {}", slot.profile(), slot.layer())
}

/// What the keys of a slot do, without the bytes that have no meaning.
fn functions(snapshot: &Snapshot, slot: Slot, layout: Layout) -> Option<Vec<(u8, Assigned)>> {
    let changes = snapshot.keymap(slot)?.changes(layout).into_iter();
    Some(changes.map(|(key, does)| (key.index, does)).collect())
}

/// Events as they are sent: a delay of 0 becomes 1. `None` if they were not read.
fn events(snapshot: &Snapshot, id: u8) -> Option<Option<Vec<MacroEvent>>> {
    let mut events = macro_events(snapshot.answer(Query::MacroData(id))?).ok()?;
    for event in events.iter_mut().flatten() {
        event.delay_ms = event.delay_ms.max(1);
    }
    Some(events)
}

impl Work<'_> {
    fn slot(&mut self, slot: Slot, is_active: bool) {
        let mut found = Found::default();
        let options = self.options(slot, is_active, &mut found);
        if is_active {
            // The keyboard does not check the number of the effect it starts.
            let live = self.live.and_then(|live| live.slots.get(slot));
            let is_valid = live.is_some_and(|live| live.effect.known().is_some());
            self.can_select = is_valid || options.is_some();
        }
        let keys = self.keys(slot, &mut found);
        // Colours alone would leave half a record in the place of an erased one,
        // and then the keyboard cannot be read any more.
        let has_record = self.live.is_none_or(|live| live.slots.get(slot).is_some());
        let lights = self.key_lights(slot, has_record || options.is_some(), &mut found);
        for mut frames in [options, keys, lights].into_iter().flatten() {
            // Everything is stored at once, so one selection at the end is enough.
            frames.retain(|frame| frame.command() != Command::Commit);
            if let Some(last) = frames.pop() {
                frames.push(last.wait_until_idle());
            }
            for frame in frames {
                // The keyboard has each macro once, whichever slots play it.
                let is_macro = frame.command() == Command::MacroData;
                let is_same = |planned: &Frame| planned.as_bytes() == frame.as_bytes();
                if !(is_macro && self.plan.frames.iter().any(is_same)) {
                    self.plan.frames.push(frame);
                }
            }
        }
        for (names, texts) in [
            (found.changed, &mut self.plan.changes),
            (found.unknown, &mut self.plan.left_out),
        ] {
            if !names.is_empty() {
                texts.push(format!("{}: {}", place(slot), names.join(", ")));
            }
        }
    }

    /// Effect, brightness and switches share one frame.
    fn options(&mut self, slot: Slot, is_active: bool, found: &mut Found) -> Option<Vec<Frame>> {
        const CAPS: &str = "Caps Lock indicator (all profiles)";
        let old = self.old.slots.get(slot).copied();
        let live = self.live.and_then(|live| live.slots.get(slot)).copied();
        macro_rules! compare {
            ($name:literal, $field:ident) => {
                found.compare($name, old.map(|s| s.$field), live.map(|s| s.$field))
            };
        }
        compare!("effect", effect);
        compare!("brightness", brightness);
        compare!("Win lock", win_lock);
        compare!("key colours on or off", key_colours);
        if self.firmware.takes_zones() {
            compare!("light zones", zones);
        }
        if self.firmware.takes_latency() {
            compare!("input latency", latency);
        }
        if is_active {
            let caps = self.live.map(|live| live.slots.caps_indicator);
            found.compare(CAPS, Some(self.old.slots.caps_indicator), caps);
        }

        fn first<T>(old: Option<Reading<T>>, live: Option<Reading<T>>) -> Option<T> {
            old.and_then(Reading::known)
                .or_else(|| live.and_then(Reading::known))
        }
        macro_rules! value {
            ($field:ident) => {
                first(old.map(|s: SlotState| s.$field), live.map(|s| s.$field))
            };
        }
        let values = self.target.slot_mut(slot);
        *values = SlotSettings {
            shown: value!(effect)
                .zip(value!(brightness))
                .map(|(effect, brightness)| Shown { effect, brightness }),
            win_lock: value!(win_lock),
            key_colours: value!(key_colours),
            zones: value!(zones),
            latency: value!(latency),
            key_brightness: value!(key_brightness),
            key_lights: values.key_lights.take(),
            keys: values.keys.take(),
            lighting: None,
        };
        let is_open = [
            ("Win lock", values.win_lock.is_none()),
            ("key colours on or off", values.key_colours.is_none()),
            (
                "light zones",
                values.zones.is_none() && self.firmware.takes_zones(),
            ),
            (
                "input latency",
                values.latency.is_none() && self.firmware.takes_latency(),
            ),
            (CAPS, self.target.caps_indicator.is_none()),
        ];
        let frames = sequence::options(&self.target, slot).ok();
        let frames = frames.filter(|_| !found.changed.is_empty());
        if frames.is_none() {
            // Without a known effect and brightness there is no valid frame.
            found.unknown.append(&mut found.changed);
        } else {
            for (name, _) in is_open.into_iter().filter(|(_, is_open)| *is_open) {
                found.use_factory_value(name);
            }
            let caps = self.target.options(slot).caps_indicator;
            self.target.caps_indicator = Some(caps);
        }
        // Older firmware ignores these two in the frame.
        if self.live.is_some() {
            let zones = old.map(|s| s.zones) != live.map(|s| s.zones);
            let latency = old.map(|s| s.latency) != live.map(|s| s.latency);
            for (name, is_left) in [
                ("light zones", zones && !self.firmware.takes_zones()),
                ("input latency", latency && !self.firmware.takes_latency()),
            ] {
                if is_left {
                    let text = format!("{name} (this firmware does not take it from a program)");
                    found.unknown.push(text);
                }
            }
        }
        frames
    }

    /// Key functions together with the macros they play.
    ///
    /// Compared slot by slot and not as [`Settings`], which have only one repeat
    /// mode for each macro of the whole keyboard.
    fn keys(&mut self, slot: Slot, found: &mut Found) -> Option<Vec<Frame>> {
        let old = functions(self.old, slot, self.layout)?;
        let live = self.live;
        let mode = |snapshot: &Snapshot, index| snapshot.macro_modes(slot)?.get(index);
        let same_events = |id| live.and_then(|live| events(live, id)) == events(self.old, id);
        let played: Vec<(u8, u8)> = old
            .iter()
            .filter_map(|(index, does)| match does {
                Assigned::Known(Action::Macro(id)) => Some((*index, *id)),
                _ => None,
            })
            .collect();
        let same_functions = live
            .and_then(|live| functions(live, slot, self.layout))
            .as_ref()
            == Some(&old);
        let same_modes = live.is_some_and(|live| {
            let mut indices = played.iter().map(|(index, _)| *index);
            indices.all(|index| mode(live, index) == mode(self.old, index))
        });
        if same_functions && same_modes && played.iter().all(|(_, id)| same_events(*id)) {
            return None;
        }
        let name = "key functions and their macros".to_owned();
        let frames = sequence::keys(&self.target, self.layout, self.firmware, slot);
        let Ok(mut frames) = frames else {
            found.unknown.push(name);
            self.skipped.push(slot);
            return None;
        };
        found.changed.push(name);
        frames.retain(|frame| match frame.command() {
            Command::Keymap => !same_functions,
            Command::MacroModes => !same_modes,
            Command::MacroData => !same_events(frame.as_bytes()[2]),
            _ => true,
        });
        Some(frames)
    }

    fn key_lights(&self, slot: Slot, has_record: bool, found: &mut Found) -> Option<Vec<Frame>> {
        const BRIGHTNESS: &str = "key colour brightness";
        let brightness = |snapshot: &Snapshot| snapshot.slots.get(slot).map(|s| s.key_brightness);
        let (old, live) = (brightness(self.old), self.live.and_then(brightness));
        let mut own = Found::default();
        own.compare(BRIGHTNESS, old, live);
        let new_brightness = !own.changed.is_empty();
        found.unknown.append(&mut own.unknown);

        let same_colours = self
            .live
            .is_some_and(|live| live.key_lights(slot) == self.old.key_lights(slot));
        if same_colours && !new_brightness {
            return None;
        }
        let frames = sequence::key_lights(&self.target, self.layout, slot, false);
        let Some(frames) = frames.ok().filter(|_| has_record) else {
            found.unknown.push("key colours".into());
            return None;
        };
        found.changed.push("key colours".into());
        let values = self.target.slot(slot);
        if values.is_none_or(|values| values.key_brightness.is_none()) {
            found.use_factory_value(BRIGHTNESS);
        }
        Some(frames)
    }

    /// A slot that keeps its key functions may still play a macro that changes.
    fn shared_macros(&mut self) {
        let Some(live) = self.live else {
            return;
        };
        for frame in &self.plan.frames {
            let id = frame.as_bytes()[2];
            let plays = |slot: &&Slot| {
                let keymap = live.keymap(**slot);
                keymap.is_some_and(|keymap| keymap.macros().any(|played| played == id))
            };
            if frame.command() == Command::MacroData {
                for slot in self.skipped.iter().filter(plays) {
                    let text = format!("macro {id}, which {} plays too", place(*slot));
                    self.plan.changes.push(text);
                }
            }
        }
    }

    /// Nothing can play them, so writing them would only wear the flash.
    fn unused_macros(&mut self) {
        let played: BTreeSet<u8> = Slot::all()
            .filter_map(|slot| self.old.keymap(slot))
            .flat_map(|keymap| keymap.macros().collect::<Vec<_>>())
            .collect();
        let written = |answer: &Answer| {
            let Query::MacroData(id) = answer.query() else {
                return None;
            };
            let events = macro_events(answer).ok()??;
            (!events.is_empty() && !played.contains(&id)).then(|| id.to_string())
        };
        let unused: Vec<String> = self.old.answers().iter().filter_map(written).collect();
        if !unused.is_empty() {
            let text = format!("macros that no key plays: {}", unused.join(", "));
            self.plan.left_out.push(text);
        }
    }

    /// Also makes the keyboard use what was stored before.
    fn select(&mut self, active: Slot) {
        let now = self.live.map(|live| live.active.slot);
        let mut target = Some(active);
        if now != target {
            let text = format!("active: {}", place(active));
            if self.can_select {
                self.plan.changes.push(text);
            } else {
                self.plan.left_out.push(text);
                target = now;
            }
        }
        if now != target || !self.plan.frames.is_empty() {
            self.plan.frames.extend(target.map(Frame::commit));
        }
    }
}

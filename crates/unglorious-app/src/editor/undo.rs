//! Undo, redo and discard.

use gmmk_proto::Slot;

use super::Editor;
use crate::{
    history::Step,
    value::{Target, Value, stored},
};

impl Editor {
    pub fn can_undo(&self) -> bool {
        let useful = |step: &Step| self.differs(step, |(before, _)| before);
        self.history.is_open() || self.history.past.iter().any(useful)
    }

    pub fn can_redo(&self) -> bool {
        let useful = |step: &Step| self.differs(step, |(_, after)| after);
        !self.history.is_open() && self.history.future.iter().any(useful)
    }

    fn differs(
        &self,
        step: &Step,
        side: impl Fn(&(Option<Value>, Option<Value>)) -> &Option<Value>,
    ) -> bool {
        step.iter().any(|(target, values)| match side(values) {
            Some(value) => self.wanted().get(*target).as_ref() != Some(value),
            // Back to unknown: possible as long as it was not written.
            None => self.draft.edit(*target).is_some(),
        })
    }

    /// Shows the slot where something happened. False if there was nothing left.
    pub fn undo(&mut self) -> bool {
        self.end_gesture();
        while let Some(step) = self.history.past.pop() {
            let changed = self.apply(&step, |(before, _)| before);
            self.history.future.push(step);
            if changed {
                return true;
            }
        }
        false
    }

    pub fn redo(&mut self) -> bool {
        self.end_gesture();
        while let Some(step) = self.history.future.pop() {
            let changed = self.apply(&step, |(_, after)| after);
            self.history.past.push(step);
            if changed {
                return true;
            }
        }
        false
    }

    fn apply(
        &mut self,
        step: &Step,
        side: impl Fn(&(Option<Value>, Option<Value>)) -> &Option<Value>,
    ) -> bool {
        if !self.differs(step, &side) {
            return false;
        }
        for (target, values) in step {
            let value = side(values).clone();
            self.draft.set(&self.known.settings, *target, value);
        }
        let mut slots = step.keys().filter_map(|target| target.slot()).peekable();
        if let Some(&first) = slots.peek()
            && slots.all(|slot| slot != self.view)
        {
            self.view = first;
        }
        true
    }

    /// Drops the changes of one slot. Can be undone.
    pub fn discard(&mut self, slot: Slot) {
        self.drop_edits(|target| target.slot() == Some(slot));
    }

    /// Drops all changes that would be written. Can be undone.
    pub fn discard_all(&mut self) {
        let pending = self.wanted().pending();
        let is_local = |target: Target| match target {
            Target::ProfileName(_) => true,
            Target::Macro(_) => !pending.contains(&target),
            _ => false,
        };
        self.drop_edits(|target| !is_local(target));
    }

    fn drop_edits(&mut self, chosen: impl Fn(Target) -> bool) {
        self.end_gesture();
        let targets: Vec<Target> = self.draft.targets().filter(|t| chosen(*t)).collect();
        let present = |target| stored(&self.known.settings, target);
        let back: Vec<_> = targets.iter().map(|t| (*t, present(*t))).collect();
        self.change(back);
        self.draft.confirmed.clear();
        self.draft.discard(chosen);
    }
}

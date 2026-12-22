//! Undo and redo. A step names single values, so it still fits after a write
//! or after something else changed the keyboard.

use std::collections::BTreeMap;

use crate::value::{Target, Value};

const LIMIT: usize = 200;

/// Value before and after. `None` was unknown.
pub(crate) type Step = BTreeMap<Target, (Option<Value>, Option<Value>)>;

#[derive(Debug, Clone, Default)]
pub(crate) struct History {
    pub past: Vec<Step>,
    pub future: Vec<Step>,
    /// Collects a drag of the mouse or of a slider.
    gesture: Option<Step>,
}

impl History {
    pub fn begin(&mut self) {
        self.end();
        self.gesture = Some(Step::new());
    }

    pub fn end(&mut self) {
        if let Some(step) = self.gesture.take() {
            self.push(step);
        }
    }

    pub fn record(&mut self, step: Step) {
        let Some(gesture) = &mut self.gesture else {
            return self.push(step);
        };
        for (target, (before, after)) in step {
            gesture.entry(target).or_insert((before, None)).1 = after;
        }
    }

    /// See [`Target::renumbered`].
    pub fn renumber(&mut self, old: u8, new: u8) {
        let steps = self.past.iter_mut().chain(&mut self.future);
        for step in steps.chain(&mut self.gesture) {
            let other = |value: Option<Value>| value.map(|value| value.renumbered(old, new));
            *step = std::mem::take(step)
                .into_iter()
                .map(|(target, (before, after))| {
                    (target.renumbered(old, new), (other(before), other(after)))
                })
                .collect();
        }
    }

    pub fn is_open(&self) -> bool {
        self.gesture.as_ref().is_some_and(|step| !step.is_empty())
    }

    fn push(&mut self, mut step: Step) {
        step.retain(|_, (before, after)| before != after);
        if step.is_empty() {
            return;
        }
        self.future.clear();
        self.past.push(step);
        if self.past.len() > LIMIT {
            self.past.remove(0);
        }
    }
}

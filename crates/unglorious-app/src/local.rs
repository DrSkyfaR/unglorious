//! What is saved without a write to the keyboard, because the keyboard does not
//! know it: names, and macros that no key uses yet.

use std::collections::BTreeSet;

use gmmk_proto::{Action, Macro, Slot};
use unglorious_core::Settings;

use crate::value::Target;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Local {
    pub names: Vec<(u8, String)>,
    /// `None` removes the macro.
    pub macros: Vec<(u8, Option<Macro>)>,
    /// Numbers that were chosen here. Another window can have chosen the same.
    pub created: BTreeSet<u8>,
}

impl Local {
    pub fn is_empty(&self) -> bool {
        self.names.is_empty() && self.macros.is_empty()
    }

    pub(crate) fn targets(&self) -> impl Iterator<Item = Target> + '_ {
        let names = self.names.iter().map(|(profile, _)| *profile);
        let macros = self.macros.iter().map(|(id, _)| *id);
        let names = names.map(Target::ProfileName);
        names.chain(macros.map(Target::Macro))
    }

    pub(crate) fn renumber(&mut self, old: u8, new: u8) {
        for (id, content) in self.macros.iter_mut().filter(|(id, _)| *id == old) {
            *id = new;
            if let Some(content) = content {
                content.id = new;
            }
        }
        if self.created.remove(&old) {
            self.created.insert(new);
        }
    }

    /// Of a macro on the keyboard only the name changes. Its events are what the
    /// keyboard has until the next write.
    pub(crate) fn apply(&self, settings: &mut Settings) {
        for (profile, name) in &self.names {
            if name.is_empty() {
                settings.profile_names.remove(profile);
            } else {
                settings.profile_names.insert(*profile, name.clone());
            }
        }
        for (id, new) in &self.macros {
            let used = is_used(settings, *id);
            let old = settings.macros.iter().position(|m| m.id == *id);
            match (new, old) {
                (Some(new), Some(old)) if used => settings.macros[old].name = new.name.clone(),
                (Some(new), Some(old)) => settings.macros[old] = new.clone(),
                (Some(new), None) => settings.macros.push(new.clone()),
                (None, Some(old)) if !used => drop(settings.macros.remove(old)),
                (None, _) => {}
            }
        }
    }
}

/// Whether a key on the keyboard plays this macro, as far as known.
pub(crate) fn is_used(settings: &Settings, id: u8) -> bool {
    Slot::all().any(|slot| {
        let keys = settings.slot(slot).and_then(|values| values.keys.as_ref());
        keys.is_some_and(|keys| keys.values().any(|action| *action == Action::Macro(id)))
    })
}

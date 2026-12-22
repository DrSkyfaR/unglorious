//! What the keyboard has directly before a write, however well it answers.

use std::collections::BTreeSet;

use gmmk_proto::Slot;
use unglorious_core::{Error, Keyboard, Scope, Settings, SlotSet, Snapshot, remember, sequence};

use super::{
    Event, Phase, ReadBack, WriteJob,
    jobs::Stoppable,
    worker::{Current, Worker, high_number},
};
use crate::{
    draft::Draft,
    failure::Failure,
    known::{Board, Known, Origin},
    value::{Group, Target},
};

/// A key press on the keyboard or a hiccup of the bus can disturb a read.
const ATTEMPTS: u32 = 3;

pub(super) fn learn(settings: Settings, read: &Snapshot, board: Board) -> Known {
    let mut settings = settings;
    let notes = remember(&mut settings, read, board.layout());
    let played = |slot| Some((slot, read.keymap(slot)?.macros().collect()));
    Known {
        settings,
        origin: Origin {
            overview: true,
            layers: Slot::all().collect(),
        },
        notes,
        played: Slot::all().filter_map(played).collect(),
        doubtful: BTreeSet::new(),
    }
}

fn names(read: &Snapshot) -> Vec<String> {
    let names = read.contradictions().into_iter();
    names.map(str::to_owned).collect()
}

impl Worker {
    /// Reads, and tries again if that did not work. A keyboard that has answered
    /// before is able to, so its silence is an error.
    pub(super) fn fetch(
        &mut self,
        keyboard: &mut Keyboard<Stoppable>,
        board: Board,
        scope: Scope,
        phase: Phase,
    ) -> Result<Snapshot, Error> {
        let id = (board.model.product_id, board.version);
        let mut attempt = 1;
        loop {
            let result = keyboard.read(scope, |done, total| self.progress(phase, done, total));
            let error = match result {
                Ok(read) => {
                    self.readable.insert(id);
                    return Ok(read);
                }
                Err(Error::CannotRead(reason)) if self.readable.contains(&id) => {
                    Error::ReadStopped(reason)
                }
                Err(error) => error,
            };
            if matches!(error, Error::ReadStopped(_)) {
                self.readable.insert(id);
            }
            let can_help = matches!(error, Error::ReadStopped(_) | Error::CannotRead(_));
            if !can_help || attempt == ATTEMPTS || self.is_stopping() {
                return Err(error);
            }
            attempt += 1;
        }
    }

    /// Values of the last write, or of a program that was killed, can wait for the
    /// next `0x01`. Then the keyboard uses other ones than it has stored. Sending
    /// it only loads what is stored, and a write sends it anyway.
    fn overview(
        &mut self,
        keyboard: &mut Keyboard<Stoppable>,
        board: Board,
    ) -> Result<Snapshot, Error> {
        let read = self.fetch(keyboard, board, Scope::Overview, Phase::Checking)?;
        if read.contradictions().is_empty() {
            return Ok(read);
        }
        keyboard.write(&sequence::select(read.active.slot), |_, _| {})?;
        self.fetch(keyboard, board, Scope::Overview, Phase::Checking)
    }

    /// The present state for planning a write. There is no snapshot if the
    /// keyboard does not tell, or if its answers contradict each other.
    pub(super) fn check(
        &mut self,
        keyboard: &mut Keyboard<Stoppable>,
        current: &mut Current,
        job: &WriteJob,
        file: &Settings,
    ) -> Result<(Known, Option<Snapshot>), Failure> {
        let board = current.board;
        if let ReadBack::Missing(_) = self.status.read_back {
            // Perhaps it was only disturbed. One question is enough here.
            match keyboard.read(Scope::Overview, |_, _| {}) {
                Err(Error::CannotRead(_)) => return Ok((Known::from_file(file.clone()), None)),
                Err(error) => return Err(error.into()),
                Ok(_) => current.is_stale = true,
            }
        }
        let overview = self.overview(keyboard, board)?;
        let contradictions = names(&overview);
        if !contradictions.is_empty() {
            self.status.read_back = ReadBack::Contradictory(contradictions);
            return Ok((self.doubt(current, file), None));
        }
        current.is_stale |= self.status.read_back != ReadBack::Works || *file != current.file;
        current.doubtful = None;
        self.status.read_back = ReadBack::Works;

        let wanted = job.draft.on(&current.known.settings, board);
        let slots: SlotSet = wanted.groups(job.view).into_iter().map(|g| g.0).collect();
        let (scope, before) = if current.is_stale {
            (Scope::Everything, file.clone())
        } else {
            (Scope::Slots(slots), current.known.settings.clone())
        };
        let read = self.fetch(keyboard, board, scope, Phase::Checking)?;
        if !read.contradictions().is_empty() {
            return Err(Failure::Read(format!(
                "the answers do not agree about the active slot ({})",
                names(&read).join(", ")
            )));
        }
        let mut known = learn(before, &read, board);
        if !current.is_stale {
            // A partial read follows a complete one.
            for (slot, played) in &current.known.played {
                known.played.entry(*slot).or_insert_with(|| played.clone());
            }
        }
        Ok((known, Some(read)))
    }

    /// The last state there is, marked as uncertain.
    fn doubt(&mut self, current: &mut Current, file: &Settings) -> Known {
        let everything = || {
            let both = |slot| [(slot, Group::Keys), (slot, Group::KeyColours)];
            Slot::all().flat_map(both).collect()
        };
        let last = self.last.get(&current.board.model.product_id).cloned();
        let mut known = last.unwrap_or_else(|| Known::from_file(file.clone()));
        known.settings.profile_names.clone_from(&file.profile_names);
        known.origin = Origin::default();
        known.doubtful = current.doubtful.get_or_insert_with(everything).clone();
        known
    }

    /// New macros of this window can have a number that another window has used
    /// meanwhile. They move, together with their keys.
    pub(super) fn renumber(
        &self,
        product_id: u16,
        draft: &mut Draft,
        known: &Known,
    ) -> Result<(), Failure> {
        let mut numbers = Vec::new();
        for old in draft.taken(known) {
            if self.saved_macros.contains(&(product_id, old)) && !known.is_foreign(old) {
                continue;
            }
            let is_used = |id| known.uses(id) || draft.edit(Target::Macro(id)).is_some();
            let new = high_number(is_used)?;
            draft.renumber(old, new);
            numbers.push((old, new));
        }
        if !numbers.is_empty() {
            self.emit(Event::Renumbered {
                product_id,
                numbers,
            });
        }
        Ok(())
    }
}

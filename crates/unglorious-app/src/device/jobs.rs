//! Reading everything, and writing with a check before and after.

use std::{
    collections::BTreeSet,
    io,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use gmmk_proto::{Frame, ReadRequest, Slot};
use unglorious_core::{Error, Keyboard, Readable, Scope, Settings, Transport};

use super::{
    Event, Link, Phase, Progress, ReadBack, State, WriteJob,
    check::learn,
    worker::{Current, Worker},
};
use crate::{
    draft::Unfinished,
    failure::Failure,
    known::{Board, Known, Origin},
    plan::{Assumed, Refusal, plan},
    value::{Group, Target, stored},
};

/// Refuses further requests once the app is closing. Frames always go through.
pub(super) struct Stoppable {
    link: Link,
    stop: Option<Arc<AtomicBool>>,
}

impl Transport for Stoppable {
    fn send(&mut self, frame: &Frame) -> io::Result<()> {
        self.link.send(frame)
    }

    fn pause(&mut self, duration: Duration) {
        self.link.pause(duration);
    }
}

impl Readable for Stoppable {
    fn request(&mut self, request: &ReadRequest) -> io::Result<()> {
        if self
            .stop
            .as_ref()
            .is_some_and(|s| s.load(Ordering::Relaxed))
        {
            return Err(io::Error::other("the program is closing"));
        }
        self.link.request(request)
    }

    fn answer(&mut self) -> io::Result<Vec<u8>> {
        self.link.answer()
    }
}

/// How a write ended after all frames were sent.
struct Written {
    known: Known,
    groups: BTreeSet<(Slot, Group)>,
    verified: bool,
    assumed: Vec<Assumed>,
    failure: Option<Failure>,
}

enum Unwritten {
    Refused {
        known: Option<Box<Known>>,
        failure: Failure,
    },
    Interrupted {
        write: Box<Unfinished>,
        failure: Failure,
    },
}

impl<E: Into<Failure>> From<E> for Unwritten {
    fn from(failure: E) -> Self {
        Self::Refused {
            known: None,
            failure: failure.into(),
        }
    }
}

impl Worker {
    pub(super) fn read(&mut self) {
        let Some(mut current) = self.current.take() else {
            return;
        };
        let result = self.read_into(&mut current);
        let known = Box::new(current.known.clone());
        let board = current.board;
        self.current = Some(current);
        if self.is_stopping() {
            return;
        }
        if !matches!(result, Err(Failure::File { .. } | Failure::Busy)) {
            self.emit(Event::Known { board, known });
        }
        let state = match result {
            Ok(unfinished) => {
                self.resume(board, unfinished);
                State::Ready
            }
            Err(failure) => State::Failed(failure),
        };
        self.set_state(state);
    }

    /// Offers the changes of a write that the program did not survive.
    fn resume(&mut self, board: Board, unfinished: Option<Unfinished>) {
        if let Some(write) = unfinished {
            self.emit(Event::Unfinished {
                product_id: board.model.product_id,
                write: Box::new(write),
            });
        }
    }

    pub(super) fn progress(&mut self, phase: Phase, done: usize, total: usize) {
        let progress = Progress { phase, done, total };
        self.set_state(match phase {
            Phase::Reading => State::Reading(progress),
            _ => State::Writing(progress),
        });
    }

    fn open(&mut self, current: &Current, can_stop: bool) -> Result<Keyboard<Stoppable>, Error> {
        let link = self.setup.host.open(&current.found)?;
        let stop = can_stop.then(|| Arc::clone(&self.stop));
        Ok(Keyboard::new(Stoppable { link, stop }))
    }

    /// The result is a write that an earlier start did not finish.
    fn read_into(&mut self, current: &mut Current) -> Result<Option<Unfinished>, Failure> {
        self.progress(Phase::Reading, 0, 1);
        let board = current.board;
        let id = board.model.product_id;
        let store = self.lock(id, true)?;
        let file = store.load()?;
        current.file = file.clone();
        // Until the read has worked, the last one counts more than the file. What
        // it says can be old by now, so it is no proof of anything.
        let last = self.last.get(&id).cloned();
        current.known = last.unwrap_or_else(|| Known::from_file(file.clone()));
        current.known.origin = Origin::default();
        current.is_stale = true;
        let mut keyboard = self.open(current, true)?;
        let result = self.fetch(&mut keyboard, board, Scope::Everything, Phase::Reading);
        let read_back = match result {
            Ok(read) if read.contradictions().is_empty() => {
                current.known = learn(file.clone(), &read, board);
                current.is_stale = false;
                self.last.insert(id, current.known.clone());
                ReadBack::Works
            }
            Ok(read) => {
                let names = read.contradictions();
                ReadBack::Contradictory(names.into_iter().map(str::to_owned).collect())
            }
            Err(Error::CannotRead(reason)) => ReadBack::Missing(reason),
            Err(error) => return Err(error.into()),
        };
        self.status.read_back = read_back;
        let is_new = self.resumed.insert(id);
        let unfinished = store.unfinished::<Unfinished>().filter(|_| is_new);
        let unfinished = unfinished.map(|write| write.still_open(&file));
        Ok(unfinished.filter(|write| !write.groups.is_empty()))
    }

    pub(super) fn write(&mut self, job: &WriteJob) {
        let current = self.current.take();
        let Some(mut current) = current.filter(|c| c.board.model.product_id == job.product_id)
        else {
            // A keyboard of another model is found again by the next look.
            let failure = Failure::Other("it is not connected".into());
            return self.emit(Event::NotWritten {
                known: None,
                failure,
            });
        };
        if !self.is_same(&current) {
            self.look_again();
            self.emit(Event::NotWritten {
                known: None,
                failure: Failure::Exchanged,
            });
            return self.set_state(State::Failed(Failure::Exchanged));
        }
        // The first read failed, so what the keyboard holds is still open.
        let read = match self.status.read_back {
            ReadBack::NotTried => self.read_into(&mut current),
            _ => Ok(None),
        };
        self.progress(Phase::Checking, 0, 1);
        let result = match read {
            Ok(unfinished) => {
                self.resume(current.board, unfinished);
                self.write_with(&mut current, job)
            }
            Err(failure) => Err(failure.into()),
        };
        let (event, failure) = match result {
            Ok(written) => {
                current.known = written.known.clone();
                let event = Event::Written {
                    known: Box::new(written.known),
                    groups: written.groups,
                    verified: written.verified,
                    assumed: written.assumed,
                    failure: written.failure.clone(),
                };
                (event, written.failure)
            }
            Err(Unwritten::Refused { known, failure }) => {
                if let Some(known) = &known {
                    current.known = Known::clone(known);
                }
                let event = Event::NotWritten {
                    known,
                    failure: failure.clone(),
                };
                (event, Some(failure))
            }
            Err(Unwritten::Interrupted { write, failure }) => {
                current.is_stale = true;
                let event = Event::Interrupted {
                    write,
                    failure: failure.clone(),
                };
                (event, Some(failure))
            }
        };
        let id = current.board.model.product_id;
        if self.last.contains_key(&id) || current.known.origin.overview {
            self.last.insert(id, current.known.clone());
        }
        self.current = Some(current);
        self.emit(event);
        self.set_state(failure.map_or(State::Ready, State::Failed));
    }

    fn write_with(&mut self, current: &mut Current, job: &WriteJob) -> Result<Written, Unwritten> {
        let board = current.board;
        let store = self.lock(board.model.product_id, false)?;
        let file = store.load()?;
        let mut keyboard = self.open(current, false)?;
        let (known, snapshot) = self.check(&mut keyboard, current, job, &file)?;
        current.is_stale = snapshot.is_none();
        current.file = file.clone();

        let mut draft = job.draft.clone();
        self.renumber(board.model.product_id, &mut draft, &known)?;
        draft.settle(&known);
        let wanted = draft.on(&known.settings, board);
        let plan = match plan(&wanted, job.view, snapshot.as_ref()) {
            Ok(plan) => plan,
            Err(refusal) => {
                let failure = match refusal {
                    Refusal::Needs(needs) => Failure::Blocked(needs),
                    Refusal::Invalid(invalid) => Failure::Other(invalid.to_string()),
                };
                return Err(Unwritten::Refused {
                    known: Some(Box::new(known)),
                    failure,
                });
            }
        };
        let mut pending = store.prepare(&plan.settings)?;
        let write = Unfinished {
            groups: plan.groups.clone(),
            looks: plan.looks.clone(),
            before: file,
            wanted: plan.settings.clone(),
        };
        if !write.groups.is_empty() {
            store.begin(&write)?;
            self.resumed.insert(board.model.product_id);
        }
        let sent = keyboard.write(&plan.frames, |done, total| {
            self.progress(Phase::Writing, done, total);
        });
        if let Err(error) = sent {
            return Err(Unwritten::Interrupted {
                write: Box::new(write),
                failure: error.into(),
            });
        }

        // Without an answer nothing is known better than before.
        if let Some(doubtful) = &mut current.doubtful {
            doubtful.retain(|group| !plan.groups.contains(group));
        }
        let mut written = Written {
            known: Known {
                settings: plan.settings.clone(),
                origin: Origin::default(),
                notes: Vec::new(),
                played: known.played.clone(),
                doubtful: current.doubtful.clone().unwrap_or_default(),
            },
            groups: plan.groups.clone(),
            verified: false,
            assumed: plan.assumed.clone(),
            failure: None,
        };
        let mut content = plan.settings.clone();
        if snapshot.is_some() {
            let slots = plan.groups.iter().map(|(slot, _)| *slot).collect();
            let read = self.fetch(&mut keyboard, board, Scope::Slots(slots), Phase::Verifying);
            match read {
                Ok(read) if read.contradictions().is_empty() => {
                    written.known = learn(plan.settings, &read, board);
                    for (slot, played) in known.played.clone() {
                        written.known.played.entry(slot).or_insert(played);
                    }
                    written.verified = true;
                    let missing = missing(&wanted.pending(), &wanted, &written.known.settings);
                    if !missing.is_empty() {
                        written.failure = Some(Failure::NotStored(missing));
                    }
                    // The file gets what the keyboard really has. If that does not
                    // work, the one with the planned values is ready.
                    if let Ok(real) = store.prepare(&written.known.settings) {
                        pending = real;
                        content = written.known.settings.clone();
                    }
                }
                // Everything was accepted, only the proof is missing.
                _ => current.is_stale = true,
            }
        }
        match pending.commit() {
            Ok(()) => current.file = content,
            Err(error) => written.failure = Some(error.into()),
        }
        store.finish();
        Ok(written)
    }
}

fn missing(pending: &[Target], wanted: &crate::draft::Wanted<'_>, now: &Settings) -> Vec<Target> {
    let is_missing = |target: &&Target| {
        let value = wanted.get(**target);
        value.is_some_and(|value| stored(now, **target).is_none_or(|real| !real.same(&value)))
    };
    pending.iter().filter(is_missing).copied().collect()
}

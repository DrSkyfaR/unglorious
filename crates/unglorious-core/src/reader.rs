//! Reads settings from the keyboard. Nothing here can write.

use std::{io, time::Duration};

use gmmk_proto::{
    Answer, Query, ReadRequest, Reply, Slot,
    reading::Page,
    state::{ActiveState, KeymapState, SlotTable},
};

use crate::{Error, Keyboard, Readable, Snapshot};

const POLL: Duration = Duration::from_millis(10);
const POLLS: u32 = 100;
/// After a short answer the first request may still be in progress. Repeating it
/// at once could put its late result into the answer to the next request.
const REPEAT_WAIT: Duration = Duration::from_millis(100);
/// Limits how often a request is repeated after short answers.
const ATTEMPTS: u32 = 5;

/// Some of the nine combinations of profile and layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SlotSet(u16);

impl SlotSet {
    fn bit(slot: Slot) -> u16 {
        1 << ((slot.profile() - 1) * Slot::COUNT + slot.layer() - 1)
    }

    pub fn contains(self, slot: Slot) -> bool {
        self.0 & Self::bit(slot) != 0
    }

    pub fn iter(self) -> impl Iterator<Item = Slot> {
        Slot::all().filter(move |slot| self.contains(*slot))
    }
}

impl FromIterator<Slot> for SlotSet {
    fn from_iter<I: IntoIterator<Item = Slot>>(slots: I) -> Self {
        Self(slots.into_iter().fold(0, |set, slot| set | Self::bit(slot)))
    }
}

/// How much is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Active slot and properties of all slots.
    Overview,
    /// Also key maps, key colours and the macros in use, but only of these slots.
    Slots(SlotSet),
    /// The same for all slots.
    Everything,
    /// All data there is, including macros no key uses.
    Backup,
}

impl Scope {
    fn slots(self) -> SlotSet {
        match self {
            Self::Overview => SlotSet::default(),
            Self::Slots(slots) => slots,
            Self::Everything | Self::Backup => Slot::all().collect(),
        }
    }

    /// Requests in order. The first one decides whether the others follow.
    /// For `Slots` and `Everything`, the macros in use come before the last one.
    pub fn queries(self) -> Vec<Query> {
        let mut queries = vec![Query::Active, Query::Slots];
        if self == Self::Overview {
            return queries;
        }
        if self == Self::Backup {
            queries.push(Query::PollingRate);
        }
        for slot in self.slots().iter() {
            queries.extend([Query::Keymap(slot), Query::MacroModes(slot)]);
            queries.extend(Page::ALL.map(|page| Query::KeyLights(slot, page)));
        }
        if self == Self::Backup {
            queries.extend((0..=u8::MAX).map(Query::MacroData));
        }
        // Shows whether the slot was switched meanwhile. It also leaves a valid
        // slot behind, which a request for a macro does not.
        queries.push(Query::Active);
        queries
    }
}

/// Why there is no answer.
enum Failure {
    /// Nothing usable came back.
    Silent(String),
    Device(io::Error),
}

impl<T: Readable> Keyboard<T> {
    /// Reads and checks the settings. Starts with one request that every
    /// firmware should survive, and goes on only if its answer makes sense.
    pub fn read(
        &mut self,
        scope: Scope,
        mut progress: impl FnMut(usize, usize),
    ) -> Result<Snapshot, Error> {
        self.wait_until_idle();
        let mut queries = scope.queries();
        let first = self.ask(Query::Active).map_err(|failure| match failure {
            Failure::Silent(reason) => Error::CannotRead(reason),
            Failure::Device(error) => Error::Device(error),
        })?;
        let active = ActiveState::parse(&first)
            .map_err(|error| Error::CannotRead(format!("the first answer is wrong ({error})")))?;
        let slots = self.ask_more(Query::Slots)?;
        let table = SlotTable::parse(&slots)
            .map_err(|error| Error::CannotRead(format!("an answer is wrong ({error})")))?;
        let mut answers = vec![first, slots];
        progress(answers.len(), queries.len());

        while let Some(query) = queries.get(answers.len()).copied() {
            let is_last = answers.len() + 1 == queries.len();
            if is_last && matches!(scope, Scope::Slots(_) | Scope::Everything) {
                let missing = macros_in_use(&answers, &queries);
                if !missing.is_empty() {
                    let end = queries.len() - 1;
                    queries.splice(end..end, missing);
                    continue;
                }
            }
            let answer = self.ask_more(query)?;
            if query == Query::Active {
                let now = ActiveState::parse(&answer);
                if now.as_ref() != Ok(&active) {
                    let reason = "a setting was changed on the keyboard meanwhile";
                    return Err(Error::ReadStopped(reason.into()));
                }
            }
            answers.push(answer);
            progress(answers.len(), queries.len());
        }
        Ok(Snapshot::new(active, table, answers))
    }

    fn ask_more(&mut self, query: Query) -> Result<Answer, Error> {
        self.ask(query).map_err(|failure| {
            Error::ReadStopped(match failure {
                Failure::Silent(reason) => reason,
                Failure::Device(error) => error.to_string(),
            })
        })
    }

    fn ask(&mut self, query: Query) -> Result<Answer, Failure> {
        let request = ReadRequest::new(query);
        // A late answer must not be taken for the one to the next request.
        self.idle = false;
        self.transport.request(&request).map_err(failed)?;
        let command = query.command();
        let mut attempts = 1;
        for _ in 0..POLLS {
            self.transport.pause(POLL);
            match request.check(&self.transport.answer().map_err(failed)?) {
                Reply::Complete(answer) => {
                    self.idle = true;
                    return Ok(answer);
                }
                Reply::NotReady => {}
                Reply::Short if attempts < ATTEMPTS => {
                    attempts += 1;
                    self.transport.pause(REPEAT_WAIT);
                    self.transport.request(&request).map_err(failed)?;
                }
                Reply::Short => {
                    let reason = format!("the answers to request {command:02X} are too short");
                    return Err(Failure::Silent(reason));
                }
            }
        }
        Err(Failure::Silent(format!(
            "no answer to request {command:02X}"
        )))
    }
}

/// A keyboard that refuses the request is there, but does not know it.
fn failed(error: io::Error) -> Failure {
    match error.kind() {
        io::ErrorKind::BrokenPipe | io::ErrorKind::TimedOut => {
            Failure::Silent(format!("the keyboard refused a request ({error})"))
        }
        _ => Failure::Device(error),
    }
}

/// Macros that keys refer to and that are not in the list yet.
fn macros_in_use(answers: &[Answer], queries: &[Query]) -> Vec<Query> {
    let mut missing = Vec::new();
    for keymap in answers.iter().filter_map(|a| KeymapState::parse(a).ok()) {
        for id in keymap.macros() {
            let query = Query::MacroData(id);
            if !queries.contains(&query) && !missing.contains(&query) {
                missing.push(query);
            }
        }
    }
    missing
}

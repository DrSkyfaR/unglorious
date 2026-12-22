//! Finds the keyboard and works through the queue.

use std::{
    collections::{BTreeSet, HashMap},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, RecvTimeoutError},
    },
    time::Instant,
};

use gmmk_proto::Slot;
use unglorious_core::{Access, Found, Settings, Store};

use super::{
    Command, Connected, Event, ReadBack, Scan, Setup, State, Status, Unsupported, UnsupportedReason,
};
use crate::{
    failure::Failure,
    known::{Board, Known},
    local::Local,
    value::Group,
};

/// The keyboard in use.
pub(super) struct Current {
    pub found: Found,
    pub board: Board,
    /// See [`super::Host::identity`].
    pub identity: String,
    pub known: Known,
    /// Content of the settings file when it was last seen. A difference means that
    /// another program was at work.
    pub file: Settings,
    /// The next write has to read everything again first.
    pub is_stale: bool,
    /// See [`Known::doubtful`]. `None` as long as the answers fit together.
    pub doubtful: Option<BTreeSet<(Slot, Group)>>,
}

pub(super) struct Worker {
    pub setup: Setup,
    send: Box<dyn Fn(Event) + Send>,
    pub stop: Arc<AtomicBool>,
    pub status: Status,
    /// What the others know, so that nothing is told twice.
    told: Status,
    pub current: Option<Current>,
    /// What each model had when it was read last. A read that fails later must not
    /// replace this with an old file.
    pub last: HashMap<u16, Known>,
    /// Models and versions that have answered. Silence is a failure there and not
    /// a missing function.
    pub readable: BTreeSet<(u16, Option<u16>)>,
    /// Numbers of macros that this process saved itself.
    pub saved_macros: BTreeSet<(u16, u8)>,
    /// Models whose unfinished write is known in this process.
    pub resumed: BTreeSet<u16>,
    selected: Option<String>,
    seen: Option<Vec<String>>,
    /// Since when the connected devices are the same.
    changed: Instant,
}

impl Worker {
    pub fn new(setup: Setup, send: Box<dyn Fn(Event) + Send>, stop: Arc<AtomicBool>) -> Self {
        Self {
            setup,
            send,
            stop,
            status: Status::default(),
            told: Status::default(),
            current: None,
            last: HashMap::new(),
            readable: BTreeSet::new(),
            saved_macros: BTreeSet::new(),
            resumed: BTreeSet::new(),
            selected: None,
            seen: None,
            changed: Instant::now(),
        }
    }

    pub fn run(mut self, queue: &Receiver<Command>) {
        self.look();
        loop {
            let timing = &self.setup.timing;
            let wait = match self.status.state {
                State::Searching => timing.poll.min(timing.settle / 10),
                _ => timing.poll,
            };
            match queue.recv_timeout(wait) {
                Ok(Command::Quit) | Err(RecvTimeoutError::Disconnected) => return,
                Ok(Command::Select(port)) => {
                    self.selected = Some(port);
                    self.seen = None;
                }
                Ok(Command::Read) => {
                    if self.current.is_none() {
                        self.seen = None;
                    }
                    self.read();
                }
                Ok(Command::Write(job)) => self.write(&job),
                Ok(Command::SaveLocal { product_id, local }) => self.save_local(product_id, local),
                Ok(Command::ForgetUnfinished(product_id)) => {
                    if let Ok(store) = self.lock(product_id, false) {
                        store.finish();
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.look();
        }
    }

    pub fn emit(&self, event: Event) {
        (self.send)(event);
    }

    pub fn set_state(&mut self, state: State) {
        self.status.state = state;
        if self.told != self.status {
            self.told = self.status.clone();
            self.emit(Event::Status(self.status.clone()));
        }
    }

    pub fn is_stopping(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Looks for new and missing keyboards.
    fn look(&mut self) {
        let now = self.setup.host.fingerprint();
        let changed = self.seen.as_ref() != Some(&now);
        // Access rights can come without a new device.
        let waiting = matches!(self.status.state, State::Searching | State::NoPermission);
        if self.is_stopping() || !(changed || waiting) {
            return;
        }
        if changed {
            self.changed = Instant::now();
            self.seen = Some(now);
        }
        match self.setup.host.scan() {
            Ok(scan) => self.choose(scan),
            Err(error) => self.disconnect(State::Failed(Failure::Other(error.to_string()))),
        }
    }

    fn choose(&mut self, scan: Scan) {
        let Scan {
            keyboards,
            unsupported,
        } = scan;
        let supported: Vec<&Found> = keyboards.iter().filter(|f| f.model.is_some()).collect();
        self.status.choices = supported
            .iter()
            .map(|found| Connected::from(*found))
            .collect();
        let same_model = |a: &Found| supported.iter().filter(|b| a.model == b.model).count() > 1;
        if let Some(twin) = supported.iter().copied().find(|found| same_model(found)) {
            self.status.keyboard = Some(twin.into());
            return self.disconnect(State::Twins);
        }
        let selected = |found: &&Found| self.selected.as_ref() == Some(&found.node.port);
        let ready = |found: &&Found| found.access == Access::Ready;
        let mut candidates = supported.iter().copied();
        let chosen = candidates
            .clone()
            .find(selected)
            .or_else(|| candidates.clone().find(ready))
            .or_else(|| candidates.next())
            .or_else(|| keyboards.first());
        let Some(found) = chosen else {
            self.status.keyboard = None;
            let state = unsupported.into_iter().next();
            return self.disconnect(state.map_or(State::NoDevice, State::Unsupported));
        };
        self.status.keyboard = Some(found.into());
        let state = match (found.access, found.model) {
            (Access::Ready, Some(model)) => {
                let board = Board {
                    model,
                    version: found.node.version,
                };
                return self.connect(found.clone(), board);
            }
            (Access::Ready | Access::UpdateMode, _) => return self.disconnect(State::Bootloader),
            (Access::Denied, _) => State::NoPermission,
            (Access::OtherFirmware, _) => State::Unsupported(Unsupported {
                name: found.name.clone(),
                vendor_id: found.node.vendor_id,
                product_id: found.node.product_id,
                version: found.node.version,
                reason: UnsupportedReason::OtherFirmware,
            }),
        };
        // Both can be wrong for a moment after plugging in.
        let is_new = self.changed.elapsed() < self.setup.timing.settle;
        self.disconnect(if is_new { State::Searching } else { state });
    }

    /// Leaves the keyboard alone and shows why.
    fn disconnect(&mut self, state: State) {
        self.current = None;
        self.status.read_back = ReadBack::NotTried;
        self.set_state(state);
    }

    fn connect(&mut self, found: Found, board: Board) {
        let identity = self.setup.host.identity(&found);
        if self
            .current
            .as_ref()
            .is_some_and(|c| c.identity == identity)
        {
            // Something else was plugged in or out.
            return self.set_state(self.status.state.clone());
        }
        self.status.read_back = ReadBack::NotTried;
        self.current = Some(Current {
            found,
            board,
            identity,
            known: Known::default(),
            file: Settings::default(),
            is_stale: true,
            doubtful: None,
        });
        self.read();
    }

    /// Whether this is still the keyboard that was read. It can be exchanged
    /// between two looks, for example by a USB switch.
    pub fn is_same(&mut self, current: &Current) -> bool {
        let Ok(scan) = self.setup.host.scan() else {
            return false;
        };
        let old = &current.found;
        let same_model = |found: &&Found| found.model == old.model;
        let mut found = scan.keyboards.iter().filter(same_model);
        // A second one of the same model has to be sorted out first.
        let (Some(now), None) = (found.next(), found.next()) else {
            return false;
        };
        now.node.path == old.node.path
            && now.node.version == old.node.version
            && now.access == Access::Ready
            && self.setup.host.identity(now) == current.identity
    }

    /// Finds everything new, whatever was seen before.
    pub fn look_again(&mut self) {
        self.current = None;
        self.seen = None;
    }

    /// The same lock as the command line uses. Held only during a job, so that
    /// none of the two shuts the other one out.
    pub fn lock(&self, product_id: u16, give_up_on_stop: bool) -> Result<Store, Failure> {
        let end = Instant::now() + self.setup.timing.lock;
        let wait = || Instant::now() < end && !(give_up_on_stop && self.is_stopping());
        let directory = self.setup.directory.clone();
        Store::open_while(directory, product_id, wait).map_err(Failure::from)
    }

    fn save_local(&mut self, product_id: u16, mut local: Local) {
        let mut numbers = Vec::new();
        let mut save = || -> Result<(), Failure> {
            let store = self.lock(product_id, false)?;
            let mut settings = store.load()?;
            for old in local.created.clone() {
                let ours = local.macros.iter().find(|(id, _)| *id == old);
                let ours = ours.and_then(|(_, content)| content.as_ref());
                let is_other = settings.find_macro(old).is_ok_and(|m| Some(m) != ours);
                if is_other && !self.saved_macros.contains(&(product_id, old)) {
                    let known = self.last.get(&product_id);
                    let is_used = |id| {
                        settings.find_macro(id).is_ok()
                            || local.macros.iter().any(|(other, _)| *other == id)
                            || known.is_some_and(|known| known.uses(id))
                    };
                    let new = high_number(is_used)?;
                    local.renumber(old, new);
                    numbers.push((old, new));
                }
            }
            local.apply(&mut settings);
            store.prepare(&settings)?.commit()?;
            Ok(())
        };
        let result = save();
        if !numbers.is_empty() {
            self.emit(Event::Renumbered {
                product_id,
                numbers,
            });
        }
        if let Err(failure) = result {
            return self.emit(Event::LocalNotSaved {
                product_id,
                local,
                failure,
            });
        }
        for (id, content) in &local.macros {
            if content.is_some() {
                self.saved_macros.insert((product_id, *id));
            } else {
                self.saved_macros.remove(&(product_id, *id));
            }
        }
        if let Some(last) = self.last.get_mut(&product_id) {
            local.apply(&mut last.settings);
        }
        if let Some(current) = &mut self.current
            && current.board.model.product_id == product_id
        {
            local.apply(&mut current.known.settings);
            // Any other difference still shows that another program was at work.
            local.apply(&mut current.file);
        }
        self.emit(Event::LocalSaved { product_id, local });
    }
}

/// For a macro that has to move. New ones start at the other end, so one that is
/// made in the window right now does not get the same number.
pub(super) fn high_number(is_used: impl Fn(u8) -> bool) -> Result<u8, Failure> {
    let free = (1..=u8::MAX).rev().find(|id| !is_used(*id));
    free.ok_or_else(|| Failure::Other("there is no room for another macro".into()))
}

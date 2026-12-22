//! One thread that owns the keyboard, with a queue in both directions.

use std::{
    collections::BTreeSet,
    io,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender, TryRecvError},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use gmmk_proto::Slot;

use super::{Host, Status, worker::Worker};
use crate::{
    draft::{Draft, Unfinished},
    failure::Failure,
    known::{Board, Known},
    local::Local,
    plan::Assumed,
    value::Group,
};

#[derive(Debug, Clone, Copy)]
pub struct Timing {
    /// How often to look for plugged keyboards.
    pub poll: Duration,
    /// How long to wait for another program that uses the keyboard.
    pub lock: Duration,
    /// Access rights are set, and interfaces appear, a moment after plugging in.
    pub settle: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            poll: Duration::from_secs(1),
            lock: Duration::from_secs(10),
            settle: Duration::from_millis(1500),
        }
    }
}

pub struct Setup {
    pub host: Box<dyn Host>,
    /// Directory of the settings files.
    pub directory: PathBuf,
    pub timing: Timing,
}

#[derive(Debug, Clone)]
pub struct WriteJob {
    pub product_id: u16,
    pub draft: Draft,
    /// Slot that is active afterwards.
    pub view: Slot,
}

#[derive(Debug, Clone)]
pub enum Command {
    /// Uses the keyboard at this USB port.
    Select(String),
    Read,
    Write(Box<WriteJob>),
    SaveLocal {
        product_id: u16,
        local: Local,
    },
    /// Nobody wants the changes of an unfinished write any more.
    ForgetUnfinished(u16),
    Quit,
}

#[derive(Debug, Clone)]
pub enum Event {
    Status(Status),
    /// Read from the keyboard, or from the file if that is not possible.
    Known {
        board: Board,
        known: Box<Known>,
    },
    /// Everything was sent. `verified` is false if it could not be read back.
    Written {
        known: Box<Known>,
        groups: BTreeSet<(Slot, Group)>,
        verified: bool,
        assumed: Vec<Assumed>,
        /// The keyboard or the file does not have everything.
        failure: Option<Failure>,
    },
    /// Nothing was sent.
    NotWritten {
        /// If the keyboard was read before the write was refused.
        known: Option<Box<Known>>,
        failure: Failure,
    },
    /// Some frames were sent and then no more.
    Interrupted {
        write: Box<Unfinished>,
        failure: Failure,
    },
    /// The program ended in the middle of this write. Comes after the first read.
    Unfinished {
        product_id: u16,
        write: Box<Unfinished>,
    },
    /// Macros made here have other numbers from now on, because the old ones are
    /// taken. Each entry is the old and the new number.
    Renumbered {
        product_id: u16,
        numbers: Vec<(u8, u8)>,
    },
    LocalSaved {
        product_id: u16,
        local: Local,
    },
    LocalNotSaved {
        product_id: u16,
        local: Local,
        failure: Failure,
    },
}

pub struct Service {
    commands: Sender<Command>,
    events: Receiver<Event>,
    /// Ends a read, but never a write.
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Service {
    /// `notify` is called on the thread of the service after each event.
    pub fn start(setup: Setup, notify: impl Fn() + Send + 'static) -> io::Result<Self> {
        let (commands, queue) = mpsc::channel();
        let (sender, events) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let send = move |event| {
            // Nobody listens any more while the app is closing.
            let _ = sender.send(event);
            notify();
        };
        let worker = Worker::new(setup, Box::new(send), Arc::clone(&stop));
        let thread = thread::Builder::new()
            .name("keyboard".into())
            .spawn(move || worker.run(&queue))?;
        Ok(Self {
            commands,
            events,
            stop,
            thread: Some(thread),
        })
    }

    pub fn send(&self, command: Command) {
        // Fails only after the thread has ended, which `next` reports.
        let _ = self.commands.send(command);
    }

    /// The next event, without waiting. An error means that the thread is gone.
    pub fn next(&self) -> Result<Option<Event>, Failure> {
        match self.events.try_recv() {
            Ok(event) => Ok(Some(event)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => {
                Err(Failure::Other("the program has an internal error".into()))
            }
        }
    }
}

/// Waits until everything that was asked for is done.
impl Drop for Service {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.send(Command::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

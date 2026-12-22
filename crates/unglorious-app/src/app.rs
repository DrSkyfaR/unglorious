//! Puts the editor and the keyboard together. Lives on the thread of the
//! interface and never waits, except when it is closed.

use std::{collections::HashMap, io, path::Path};

use gmmk_proto::{Invalid, model::MODELS};
use unglorious_core::access::{self, AccessHelp};
use unglorious_core::{
    Error, directory, peek,
    report::{self, Report, Request, System},
};

use crate::{
    demo::{DemoKeyboard, Directory, Scenario},
    device::{Command, Event, Service, Setup, State, Status, SystemHost, Timing, WriteJob},
    draft::Need,
    editor::Editor,
    exchange::{self, ExchangeError, Imported},
    failure::Failure,
    known::{Board, Known},
    local::Local,
    plan::Assumed,
};

/// Something the interface may want to tell the user. All other changes are seen
/// by looking at [`App::status`] and [`App::editor`] again.
#[derive(Debug, Clone, PartialEq)]
pub enum Notice {
    /// The settings were read, or taken from the file.
    Loaded,
    Written {
        /// False if the keyboard could not be read afterwards.
        verified: bool,
        /// Values nobody knew and that were sent along.
        assumed: Vec<Assumed>,
    },
    Failed(Failure),
    /// The program ended in the middle of a write the last time. What was missing
    /// is a change again.
    Unfinished,
    /// Names, or macros that no key plays. Tried again after the next job.
    LocalNotSaved(Failure),
}

/// Why a write did not start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// Ask the user, then call [`Editor::confirm`] and write again.
    Needs(Vec<Need>),
    NotReady,
}

pub struct App {
    // Dropped first: it may still write to the files of the demo.
    service: Service,
    editor: Option<Editor>,
    /// Changes for other models, until they are connected again.
    others: HashMap<u16, Editor>,
    status: Status,
    failure: Option<Failure>,
    is_writing: bool,
    /// What [`Self::retry`] repeats.
    write_failed: bool,
    /// Names and macros are on their way to the file.
    is_saving: bool,
    /// What could not be saved.
    not_saved: Local,
    /// There is a note about a write that never ended.
    has_unfinished: bool,
    system: System,
    demo: Option<Directory>,
}

impl App {
    /// Uses real keyboards. `notify` is called on another thread whenever
    /// [`Self::poll`] has something to do.
    pub fn start(notify: impl Fn() + Send + 'static) -> Result<Self, Error> {
        let directory = directory().ok_or_else(|| Error::Storage {
            path: "HOME".into(),
            source: io::Error::new(io::ErrorKind::NotFound, "is not set"),
        })?;
        let setup = Setup {
            host: Box::new(SystemHost::default()),
            directory,
            timing: Timing::default(),
        };
        Self::with(setup, System::current(), notify)
    }

    /// Uses a simulated keyboard, and files that vanish at the end.
    pub fn demo(
        scenario: Scenario,
        notify: impl Fn() + Send + 'static,
    ) -> Result<(Self, DemoKeyboard), Error> {
        let files = Directory::new(scenario).map_err(Error::Device)?;
        let keyboard = DemoKeyboard::new(scenario, 1.0);
        let setup = Setup {
            host: Box::new(keyboard.host()),
            directory: files.settings(),
            timing: Timing::default(),
        };
        let mut app = Self::with(setup, files.system(), notify)?;
        app.demo = Some(files);
        Ok((app, keyboard))
    }

    pub fn with(
        setup: Setup,
        system: System,
        notify: impl Fn() + Send + 'static,
    ) -> Result<Self, Error> {
        Ok(Self {
            editor: stored_editor(&setup.directory),
            service: Service::start(setup, notify).map_err(Error::Device)?,
            others: HashMap::new(),
            status: Status::default(),
            failure: None,
            is_writing: false,
            write_failed: false,
            is_saving: false,
            not_saved: Local::default(),
            has_unfinished: false,
            system,
            demo: None,
        })
    }

    pub fn is_demo(&self) -> bool {
        self.demo.is_some()
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    /// The last failure, also after the keyboard was unplugged. A success
    /// removes it.
    pub fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    /// `None` until a keyboard was seen at least once on this computer.
    pub fn editor(&self) -> Option<&Editor> {
        self.editor.as_ref()
    }

    /// Changes only what is on the screen. See [`Self::write`].
    pub fn editor_mut(&mut self) -> Option<&mut Editor> {
        self.editor.as_mut()
    }

    /// Takes over what happened since the last call.
    pub fn poll(&mut self) -> Vec<Notice> {
        let mut notices = Vec::new();
        loop {
            match self.service.next() {
                Ok(Some(event)) => notices.extend(self.take(event)),
                Ok(None) => break,
                Err(failure) => {
                    self.is_writing = false;
                    let state = State::Failed(failure.clone());
                    if self.status.state != state {
                        self.status.state = state;
                        self.failure = Some(failure.clone());
                        notices.push(Notice::Failed(failure));
                    }
                    break;
                }
            }
        }
        self.save_local();
        notices
    }

    fn take(&mut self, event: Event) -> Option<Notice> {
        match event {
            Event::Status(status) => {
                self.status = status;
                match &self.status.state {
                    State::Ready => self.failure = None,
                    // Failed writes were announced with their own event.
                    State::Failed(failure) if self.failure.as_ref() != Some(failure) => {
                        self.failure = Some(failure.clone());
                        self.write_failed = false;
                        return Some(Notice::Failed(failure.clone()));
                    }
                    _ => {}
                }
                None
            }
            Event::Known { board, known } => {
                self.not_saved = Local::default();
                self.edit(board, *known);
                Some(Notice::Loaded)
            }
            Event::Written {
                known,
                groups,
                verified,
                assumed,
                failure,
            } => {
                self.is_writing = false;
                self.has_unfinished = false;
                self.not_saved = Local::default();
                self.editor.as_mut()?.written(*known, &groups);
                Some(match failure {
                    Some(failure) => self.fail(failure),
                    None => Notice::Written { verified, assumed },
                })
            }
            Event::NotWritten { known, failure } => {
                self.editor.as_mut()?.refused(known.map(|known| *known));
                Some(self.fail(failure))
            }
            Event::Interrupted { write, failure } => {
                self.has_unfinished = true;
                self.editor.as_mut()?.interrupted(&write);
                Some(self.fail(failure))
            }
            Event::Unfinished { product_id, write } => {
                self.has_unfinished = true;
                let editor = self.editor_of(product_id)?;
                editor.resume(&write);
                editor.has_changes().then_some(Notice::Unfinished)
            }
            Event::Renumbered {
                product_id,
                numbers,
            } => {
                let editor = self.editor_of(product_id)?;
                for (old, new) in numbers {
                    editor.renumber(old, new);
                }
                None
            }
            Event::LocalSaved { product_id, local } => {
                self.is_saving = false;
                self.editor_of(product_id)?.local_saved(&local);
                None
            }
            Event::LocalNotSaved {
                product_id,
                local,
                failure,
            } => {
                self.is_saving = false;
                // Not sent again at once, or it would never end.
                self.not_saved = local;
                self.editor_of(product_id)?.local_not_saved();
                Some(Notice::LocalNotSaved(failure))
            }
        }
    }

    fn fail(&mut self, failure: Failure) -> Notice {
        self.is_writing = false;
        self.write_failed = true;
        self.failure = Some(failure.clone());
        Notice::Failed(failure)
    }

    fn editor_of(&mut self, product_id: u16) -> Option<&mut Editor> {
        let is_shown = |e: &Editor| e.board().model.product_id == product_id;
        match &mut self.editor {
            Some(editor) if is_shown(editor) => Some(editor),
            _ => self.others.get_mut(&product_id),
        }
    }

    /// Another model gets its own editor, so that no change is lost or mixed up.
    fn edit(&mut self, board: Board, known: Known) {
        let id = board.model.product_id;
        if let Some(old) = self.editor.take() {
            self.others.insert(old.board().model.product_id, old);
        }
        let mut editor = match self.others.remove(&id) {
            Some(mut editor) => {
                editor.learn(known);
                editor
            }
            None => Editor::new(board, known),
        };
        // The firmware can differ from the last time.
        editor.board = board;
        self.editor = Some(editor);
    }

    // ----- keyboard

    /// Writes all changes and then uses the shown slot. The result comes as a
    /// [`Notice`]. Without changes it only switches the slot.
    pub fn write(&mut self) -> Result<(), Refused> {
        if !self.can_write() {
            return Err(Refused::NotReady);
        }
        let Some(editor) = &mut self.editor else {
            return Err(Refused::NotReady);
        };
        let needs = editor.needs();
        if !needs.is_empty() {
            return Err(Refused::Needs(needs));
        }
        let job = WriteJob {
            product_id: editor.board().model.product_id,
            view: editor.view(),
            draft: editor.begin_write(),
        };
        self.is_writing = true;
        self.service.send(Command::Write(Box::new(job)));
        Ok(())
    }

    /// Whether the keyboard is there and nothing is going on.
    pub fn can_write(&self) -> bool {
        let is_idle = matches!(self.status.state, State::Ready | State::Failed(_));
        let connected = self.status.keyboard.as_ref().and_then(|k| k.board);
        let fits = |editor: &Editor| connected.is_some_and(|b| b.model == editor.board().model);
        is_idle && !self.is_writing && self.editor.as_ref().is_some_and(fits)
    }

    /// While this is true, closing the app would wait.
    pub fn is_writing(&self) -> bool {
        self.is_writing
    }

    /// Repeats what failed last: the write with all present changes, or the read.
    pub fn retry(&mut self) -> Result<(), Refused> {
        if self.write_failed && self.can_write() {
            return self.write();
        }
        self.read_again();
        Ok(())
    }

    /// Reads the keyboard again. Changes stay.
    pub fn read_again(&mut self) {
        if !self.is_writing {
            self.service.send(Command::Read);
        }
    }

    /// Uses the keyboard at this port, see [`Status::choices`].
    pub fn select_keyboard(&mut self, port: &str) {
        self.service.send(Command::Select(port.to_owned()));
    }

    // ----- files

    /// Names, and macros that no key plays, do not wait for a write. This runs
    /// with every [`Self::poll`] and when the app is closed.
    pub fn save_local(&mut self) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        let local = editor.unsaved_local();
        if local.is_empty() || self.is_saving || local == self.not_saved {
            return;
        }
        editor.saving_local(&local);
        self.is_saving = true;
        self.service.send(Command::SaveLocal {
            product_id: editor.board().model.product_id,
            local,
        });
    }

    /// True if names or macros could not be saved. Closing the app tries it once
    /// more, but that can fail too.
    pub fn has_unsaved(&self) -> bool {
        !self.not_saved.is_empty()
            && (self.editor.as_ref()).is_some_and(|editor| !editor.unsaved_local().is_empty())
    }

    /// One profile with all changes, as text.
    pub fn export_profile(&self, profile: u8) -> Result<String, Invalid> {
        let editor = self.editor.as_ref();
        let editor = editor.ok_or_else(|| Invalid("there is no profile yet".into()))?;
        exchange::export(editor, profile)
    }

    /// Replaces an existing file, so ask before.
    pub fn save_profile(&self, profile: u8, path: &Path) -> Result<(), ExchangeError> {
        let text = self.export_profile(profile)?;
        exchange::save(&text, path).map_err(ExchangeError::File)
    }

    /// Loads a file into a profile as one undo step. Nothing is written to the
    /// keyboard yet, and nothing changes if the file is not valid.
    pub fn open_profile(&mut self, profile: u8, path: &Path) -> Result<Imported, ExchangeError> {
        self.import_profile(profile, &exchange::load(path)?)
    }

    pub fn import_profile(&mut self, profile: u8, text: &str) -> Result<Imported, ExchangeError> {
        let editor = self.editor.as_mut();
        let editor = editor.ok_or_else(|| Invalid("there is no keyboard yet".into()))?;
        exchange::import(editor, profile, text)
    }

    /// Text for people who add support for keyboards. Opens no device and sends
    /// nothing. See [`report::CONTENTS`] and [`report::next_step`].
    pub fn report(&self, request: &Request) -> Result<Report, Error> {
        report::collect(&self.system, request)
    }

    /// For [`crate::State::NoPermission`].
    pub fn access_help(&self) -> AccessHelp {
        access::help(&self.system.root)
    }

    /// Replaces an existing file, so ask before.
    pub fn save_report(&self, text: &str, path: &Path) -> Result<(), Error> {
        report::save(text, path, true)
    }
}

impl Drop for App {
    fn drop(&mut self) {
        // The service finishes its queue before it ends. What is on its way can
        // be older, so everything is sent again.
        for editor in self.others.values().chain(&self.editor) {
            let product_id = editor.board().model.product_id;
            let local = editor.unsaved_local();
            if !local.is_empty() {
                self.service.send(Command::SaveLocal { product_id, local });
            }
            if self.has_unfinished && !self.is_writing && !editor.has_changes() {
                self.service.send(Command::ForgetUnfinished(product_id));
            }
        }
    }
}

/// Lets the user work without a keyboard if there is a file from last time.
fn stored_editor(directory: &Path) -> Option<Editor> {
    MODELS.iter().find_map(|model| {
        let settings = peek(directory, model.product_id).ok()??;
        let board = Board {
            model,
            version: None,
        };
        Some(Editor::new(board, Known::from_file(settings)))
    })
}

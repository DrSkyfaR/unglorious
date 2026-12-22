//! The one object QML talks to. It only translates between QML and
//! [`unglorious_app::App`]; decisions are made there.

use core::pin::Pin;
use std::path::PathBuf;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use unglorious_app::{App, Failure, Notice, Recorder, preferences::Preferences};

use crate::{
    args::args,
    describe,
    variant::{List, Map, ToVariant, map},
};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        include!("cxx-qt-lib/qmap.h");
        type QMap_QString_QVariant = cxx_qt_lib::QMap<cxx_qt_lib::QMapPair_QString_QVariant>;
        include!("cxx-qt-lib/qlist.h");
        type QList_QVariant = cxx_qt_lib::QList<cxx_qt_lib::QVariant>;
        type QList_i32 = cxx_qt_lib::QList<i32>;
        include!("portals.h");
        #[rust_name = "use_portals"]
        fn usePortals();
        include!("signals.h");
        #[rust_name = "catch_signals"]
        fn catchSignals();
        #[rust_name = "quit_on_signal"]
        fn quitOnSignal();
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        // Keyboard, progress and failure.
        #[qproperty(QMap_QString_QVariant, status, READ, NOTIFY = status_changed)]
        // Keys there are. Changes only with another keyboard.
        #[qproperty(QMap_QString_QVariant, board, READ, NOTIFY = board_changed)]
        // Everything about the shown profile and layer.
        #[qproperty(QMap_QString_QVariant, slot, READ, NOTIFY = slot_changed)]
        #[qproperty(QList_QVariant, macros, READ, NOTIFY = macros_changed)]
        #[qproperty(QMap_QString_QVariant, preferences, READ, NOTIFY = preferences_changed)]
        // Choices of the command line.
        #[qproperty(QMap_QString_QVariant, options, READ, CONSTANT)]
        type Session = super::SessionRust;

        #[qsignal]
        fn status_changed(self: Pin<&mut Session>);
        #[qsignal]
        fn board_changed(self: Pin<&mut Session>);
        #[qsignal]
        fn slot_changed(self: Pin<&mut Session>);
        #[qsignal]
        fn macros_changed(self: Pin<&mut Session>);
        #[qsignal]
        fn preferences_changed(self: Pin<&mut Session>);
        // Something finished: loaded, written, failed or local-not-saved. Or
        // unfinished: a write of the last time never ended.
        #[qsignal]
        fn notice(self: Pin<&mut Session>, kind: QString, details: QMap_QString_QVariant);
    }

    // ----- keyboard
    #[auto_cxx_name]
    extern "RustQt" {
        // Starts to write. The result lists what the user has to decide first.
        #[qinvokable]
        fn write(self: Pin<&mut Session>) -> QList_QVariant;
        // Agrees to replace unknown data and writes.
        #[qinvokable]
        fn confirm_and_write(self: Pin<&mut Session>) -> QList_QVariant;
        #[qinvokable]
        fn retry(self: Pin<&mut Session>) -> QList_QVariant;
        #[qinvokable]
        fn read_again(self: Pin<&mut Session>);
        #[qinvokable]
        fn select_keyboard(self: Pin<&mut Session>, port: &QString);
    }

    // ----- shown profile and layer. All of it can be undone.
    #[auto_cxx_name]
    extern "RustQt" {
        #[qinvokable]
        fn show(self: Pin<&mut Session>, profile: i32, layer: i32);
        // Everything up to the end is one undo step.
        #[qinvokable]
        fn begin_gesture(self: Pin<&mut Session>);
        #[qinvokable]
        fn end_gesture(self: Pin<&mut Session>);
        #[qinvokable]
        fn undo(self: Pin<&mut Session>);
        #[qinvokable]
        fn redo(self: Pin<&mut Session>);
        #[qinvokable]
        fn discard(self: Pin<&mut Session>);
        #[qinvokable]
        fn set_effect(self: Pin<&mut Session>, id: &QString);
        // An empty colour means many colours.
        #[qinvokable]
        fn set_colour(self: Pin<&mut Session>, colour: &QString);
        // brightness, speed, keyBrightness or latency
        #[qinvokable]
        fn set_number(self: Pin<&mut Session>, name: &QString, value: i32);
        // winLock, keyColoursShown or capsIndicator
        #[qinvokable]
        fn set_switch(self: Pin<&mut Session>, name: &QString, on: bool);
        // all, keys-only or sides-only
        #[qinvokable]
        fn set_zones(self: Pin<&mut Session>, zones: &QString);
        // An empty colour erases.
        #[qinvokable]
        fn paint(self: Pin<&mut Session>, leds: &QList_i32, colour: &QString, breathing: bool);
        #[qinvokable]
        fn erase_colours(self: Pin<&mut Session>);
        // LED numbers of a group of the catalogue.
        #[qinvokable]
        fn group_leds(self: &Session, name: &QString) -> QList_i32;
        // An empty action restores the factory function. False if it is impossible.
        #[qinvokable]
        fn bind(self: Pin<&mut Session>, index: i32, action: &QString) -> bool;
        #[qinvokable]
        fn reset_keys(self: Pin<&mut Session>);
        #[qinvokable]
        fn rename_profile(self: Pin<&mut Session>, profile: i32, name: &QString) -> bool;
    }

    // ----- lists
    #[auto_cxx_name]
    extern "RustQt" {
        #[qinvokable]
        fn effects(self: &Session) -> QList_QVariant;
        // `letters`: qwerty or qwertz, because shortcuts name positions.
        #[qinvokable]
        fn actions(self: &Session, letters: &QString) -> QList_QVariant;
        // Action for a pressed key. Empty if the keyboard cannot send it.
        #[qinvokable]
        fn action_of(self: &Session, scan_code: i32, held: i32) -> QString;
        // An action with other modifiers held: 1 Ctrl, 2 Shift, 4 Alt, 8 Super.
        #[qinvokable]
        fn action_with(self: &Session, action: &QString, held: i32) -> QString;
    }

    // ----- macros
    #[auto_cxx_name]
    extern "RustQt" {
        #[qinvokable]
        fn add_macro(self: Pin<&mut Session>, name: &QString) -> i32;
        #[qinvokable]
        fn delete_macro(self: Pin<&mut Session>, id: i32);
        #[qinvokable]
        fn rename_macro(self: Pin<&mut Session>, id: i32, name: &QString) -> bool;
        // once, while-held or toggle
        #[qinvokable]
        fn set_macro_repeat(self: Pin<&mut Session>, id: i32, mode: &QString);
        // `key` is an action such as `a`, `ctrl` or `mouse:left`.
        #[qinvokable]
        fn insert_macro_key(self: Pin<&mut Session>, id: i32, position: i32, key: &QString)
        -> bool;
        #[qinvokable]
        fn remove_macro_event(self: Pin<&mut Session>, id: i32, position: i32) -> bool;
        #[qinvokable]
        fn swap_macro_events(self: Pin<&mut Session>, id: i32, position: i32) -> bool;
        #[qinvokable]
        fn set_macro_delay(self: Pin<&mut Session>, id: i32, position: i32, millis: i32);
        #[qinvokable]
        fn set_all_macro_delays(self: Pin<&mut Session>, id: i32, millis: i32);
        #[qinvokable]
        fn start_recording(self: Pin<&mut Session>);
        // Returns how many events there are now.
        #[qinvokable]
        fn record(self: Pin<&mut Session>, scan_code: i32, pressed: bool, time: f64) -> i32;
        // Replaces the events. `delay` 0 keeps the real timing.
        #[qinvokable]
        fn finish_recording(self: Pin<&mut Session>, id: i32, delay: i32) -> bool;
    }

    // ----- files and choices about the app
    #[auto_cxx_name]
    extern "RustQt" {
        #[qinvokable]
        fn save_profile(self: &Session, profile: i32, file: &QUrl) -> QMap_QString_QVariant;
        #[qinvokable]
        fn open_profile(
            self: Pin<&mut Session>,
            profile: i32,
            file: &QUrl,
        ) -> QMap_QString_QVariant;
        #[qinvokable]
        fn report(self: &Session, note: &QString) -> QString;
        #[qinvokable]
        fn save_report(self: &Session, text: &QString, file: &QUrl) -> QMap_QString_QVariant;
        // Command that gives access to the keyboard.
        #[qinvokable]
        fn access_help(self: &Session) -> QMap_QString_QVariant;
        // theme, language, motion or legends
        #[qinvokable]
        fn set_preference(self: Pin<&mut Session>, name: &QString, value: &QString);
    }

    impl cxx_qt::Threading for Session {}
    impl cxx_qt::Initialize for Session {}
}

pub struct SessionRust {
    pub status: Map,
    pub board: Map,
    pub slot: Map,
    pub macros: List,
    pub preferences: Map,
    pub options: Map,
    /// `None` if the app could not start, see `status`.
    pub app: Option<App>,
    pub recorder: Recorder,
    pub chosen: Preferences,
    /// Where the choices are kept. The demo keeps them nowhere.
    pub preferences_file: Option<PathBuf>,
}

impl Default for SessionRust {
    fn default() -> Self {
        let args = args();
        let file = Preferences::file().filter(|_| args.demo.is_none());
        let chosen = file.as_deref().map(Preferences::load).unwrap_or_default();
        Self {
            status: describe::failed_start(""),
            board: describe::board(None),
            slot: Map::default(),
            macros: List::default(),
            preferences: Map::default(),
            options: describe::options(args),
            app: None,
            recorder: Recorder::default(),
            chosen: args.apply(chosen),
            preferences_file: file,
        }
    }
}

impl cxx_qt::Initialize for qobject::Session {
    fn initialize(mut self: Pin<&mut Self>) {
        let thread = self.qt_thread();
        // Fails only while the window is being destroyed.
        let notify = move || drop(thread.queue(|session| session.poll()));
        let app = match args().demo {
            Some(scenario) => App::demo(scenario, notify).map(|(app, _)| app),
            None => App::start(notify),
        };
        match app {
            Ok(app) => self.as_mut().rust_mut().app = Some(app),
            Err(error) => {
                self.as_mut().rust_mut().status = describe::failed_start(&error.to_string());
            }
        }
        let chosen = describe::preferences(&self.chosen);
        self.as_mut().rust_mut().preferences = chosen;
        self.refresh();
    }
}

impl qobject::Session {
    fn poll(mut self: Pin<&mut Self>) {
        let mut rust = self.as_mut().rust_mut();
        let Some(app) = &mut rust.app else { return };
        let notices = app.poll();
        self.as_mut().refresh();
        for notice in notices {
            let (kind, details) = match &notice {
                Notice::Loaded => ("loaded", map! {}),
                Notice::Written { verified, assumed } => {
                    let assumed = describe::assumed(assumed);
                    (
                        "written",
                        map! { "verified" => *verified, "assumed" => assumed },
                    )
                }
                Notice::Unfinished => ("unfinished", map! {}),
                Notice::Failed(failure) => {
                    let mut details = describe::failure(failure);
                    if let Failure::Blocked(needs) = failure {
                        let editor = self.app.as_ref().and_then(App::editor);
                        let needs = describe::needs(editor, needs);
                        details.insert("needs".into(), needs.to_variant());
                    }
                    ("failed", details)
                }
                Notice::LocalNotSaved(failure) => ("local-not-saved", describe::failure(failure)),
            };
            self.as_mut().notice(QString::from(kind), details);
        }
    }

    /// Tells QML about everything that is different now.
    pub fn refresh(mut self: Pin<&mut Self>) {
        let mut rust = self.as_mut().rust_mut();
        let Some(app) = &mut rust.app else { return };
        app.save_local();
        let status = describe::status(app);
        let editor = app.editor();
        let board = describe::board(editor);
        let slot = editor.map(describe::slot).unwrap_or_default();
        let macros = editor.map(describe::macros).unwrap_or_default();
        macro_rules! update {
            ($field:ident, $signal:ident) => {
                if self.$field != $field {
                    self.as_mut().rust_mut().$field = $field;
                    self.as_mut().$signal();
                }
            };
        }
        update!(status, status_changed);
        update!(board, board_changed);
        update!(slot, slot_changed);
        update!(macros, macros_changed);
    }
}

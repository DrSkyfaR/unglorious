//! Window of Unglorious. A library only so that tests can start the program
//! without being linked to Qt themselves.

mod args;
mod commands;
mod describe;
mod session;
mod variant;

use std::process::ExitCode;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

/// The whole program.
pub fn run() -> ExitCode {
    // Prints the help and stops here if the command line is wrong.
    args::args();
    session::qobject::use_portals();
    session::qobject::catch_signals();
    let mut app = QGuiApplication::new();
    session::qobject::quit_on_signal();
    // Connects the window with its desktop file, which has the icon.
    QGuiApplication::set_desktop_file_name(&QString::from("de.levelxstudios.Unglorious"));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // A window that cannot be made must not leave a process behind.
        let failed = engine
            .as_mut()
            .on_object_creation_failed(|_, _| std::process::exit(1));
        failed.release();
        engine.load(&QUrl::from("qrc:/qt/qml/Unglorious/qml/Main.qml"));
    }
    let result = app.as_mut().map_or(1, |app| app.exec());
    u8::try_from(result).map_or(ExitCode::FAILURE, ExitCode::from)
}

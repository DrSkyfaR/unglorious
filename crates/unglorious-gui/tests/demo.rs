//! Starts the real program with the simulated keyboard and without a screen.
//! The pictures are not looked at: without a graphics card the board is missing.

use std::path::Path;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

/// Nothing of the user is touched, and no window appears.
fn program(folder: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_unglorious-gui"));
    for variable in ["XDG_DATA_HOME", "XDG_CONFIG_HOME", "XDG_CACHE_HOME"] {
        command.env(variable, folder);
    }
    command
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env("DBUS_SESSION_BUS_ADDRESS", "disabled:")
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("QT_QUICK_BACKEND", "software")
        // The one for the desktop looks for a session bus and complains.
        .env("QT_QPA_PLATFORMTHEME", "generic")
        .env("QT_FORCE_STDERR_LOGGING", "1");
    command
}

fn draw(name: &str, args: &[&str]) -> (Output, Option<Vec<u8>>) {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let picture = folder.join("page.png");
    let _ = std::fs::remove_file(&picture);
    let mut command = program(&folder);
    command
        .arg("--demo")
        .args(args)
        .arg("--screenshot")
        .arg(&picture);
    let output = command.output().unwrap();
    (output, std::fs::read(picture).ok())
}

fn is_drawn(name: &str, args: &[&str]) {
    let (output, picture) = draw(name, args);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{name}: {said}");
    for bad in [
        "Error",
        "Binding loop",
        "qrc:",
        "is not a type",
        "Unable to assign",
    ] {
        assert!(!said.contains(bad), "{name}: {said}");
    }
    assert!(picture.unwrap().starts_with(b"\x89PNG"));
}

#[test]
fn every_page_is_drawn() {
    for page in [
        "lighting",
        "single-keys",
        "keys",
        "macros",
        "device",
        "report",
        "settings",
    ] {
        is_drawn(
            page,
            &["--page", page, "--size", "900x600", "--language", "de"],
        );
    }
}

#[test]
fn every_situation_is_drawn() {
    for (name, _) in unglorious_app::demo::Scenario::ALL {
        is_drawn(name, &[name, "--theme", "light", "--language", "en"]);
    }
}

#[test]
fn a_wrong_scenario_is_refused() {
    let (output, picture) = draw("wrong", &["nonsense"]);
    assert!(!output.status.success());
    assert!(picture.is_none());
}

/// Is not left behind by a failed test.
struct Child(std::process::Child);

impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

/// Ends like a closed window: exit code 0, and the files of the demo are gone.
/// Ctrl+C takes the same way, but a script can have switched it off for this test.
#[test]
fn a_signal_quits_cleanly() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("signal");
    let _ = std::fs::remove_dir_all(&folder);
    let temporary = folder.join("tmp");
    std::fs::create_dir_all(&temporary).unwrap();
    let is_empty = || std::fs::read_dir(&temporary).unwrap().next().is_none();
    let mut program = program(&folder);
    program.env("XDG_RUNTIME_DIR", &temporary).arg("--demo");
    let mut child = Child(program.spawn().unwrap());
    let end = Instant::now() + Duration::from_secs(30);
    while is_empty() {
        assert!(Instant::now() < end, "the demo never started");
        std::thread::sleep(Duration::from_millis(20));
    }
    let kill = Command::new("kill").arg(child.0.id().to_string()).status();
    assert!(kill.unwrap().success());
    let status = loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            break status;
        }
        assert!(Instant::now() < end, "it did not end");
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(status.success(), "{status}");
    assert!(is_empty(), "files are left behind");
}

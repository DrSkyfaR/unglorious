//! Commands that must not need or touch a keyboard.

use std::{
    path::PathBuf,
    process::{Command, Output},
};

fn unglorious(arguments: &[&str]) -> Output {
    let data = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("dry-run-data");
    Command::new(env!("CARGO_BIN_EXE_unglorious"))
        .args(arguments)
        .env("XDG_DATA_HOME", data)
        .output()
        .unwrap()
}

fn text(output: &Output) -> String {
    assert!(output.status.success());
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn read_shows_its_requests() {
    let overview = text(&unglorious(&["--dry-run", "read"]));
    let first = "Active\n    0: 07 81 01 01 5A 00";
    assert!(overview.starts_with(first), "{overview}");
    assert_eq!(overview.matches(": 07 ").count(), 2);

    let all = text(&unglorious(&["--dry-run", "read", "--all", "--remember"]));
    assert_eq!(all.matches(": 07 ").count(), 2 + 9 * 5 + 1);
    assert!(all.contains("each macro that a key uses"));
}

#[test]
fn backup_shows_its_requests_and_writes_no_file() {
    let file = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("never-written.json");
    let output = unglorious(&["--dry-run", "backup", file.to_str().unwrap()]);
    assert_eq!(text(&output).matches(": 07 8").count(), 305);
    assert!(!file.exists());
}

#[test]
fn the_polling_rate_is_gone() {
    assert!(
        !unglorious(&["--dry-run", "polling-rate", "500"])
            .status
            .success()
    );
}

//! Runs `unglorious report`. It only reads system files, so any machine will do.

use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

fn report(options: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_unglorious"))
        .arg("report")
        .args(options)
        .output()
        .unwrap()
}

#[test]
fn existing_file_needs_force() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("existing-report.txt");
    fs::write(&path, "mine").unwrap();
    let file = path.to_str().unwrap();

    let refused = report(&["-o", file]);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("--force"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "mine");

    let replaced = report(&["-o", file, "--force"]);
    assert!(replaced.status.success());
    assert!(String::from_utf8_lossy(&replaced.stdout).contains("Nothing was sent."));
    assert!(
        fs::read_to_string(&path)
            .unwrap()
            .contains("report, format")
    );
}

#[test]
fn printed_report_is_separate_from_the_hints() {
    let output = report(&["-o", "-", "--device", "1234:0000", "--note", "hello"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("\nnote\n  hello\n"));
    assert!(!text.contains("Nothing was sent."));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Nothing was sent."));
}

#[test]
fn bad_device_ids_are_refused() {
    for ids in ["320F", "320F:", "+20F:5046", "320F:50460"] {
        let output = report(&["-o", "-", "--device", ids]);
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("two hex numbers"),
            "{ids}"
        );
        assert!(output.stdout.is_empty(), "{ids}");
    }
}

#[test]
fn unwritable_place_leads_to_another_option() {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("missing/report.txt");
    let output = report(&["-o", path.to_str().unwrap()]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--output -"));
}

#[test]
fn closed_pipe_is_not_an_error() {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let mut command = Command::new(env!("CARGO_BIN_EXE_unglorious"));
    command.args(["report", "-o", "-"]);
    command.stdout(writer.try_clone().unwrap()).stderr(writer);
    assert!(command.status().unwrap().success());
}

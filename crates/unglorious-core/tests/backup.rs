use std::{fs, os::unix::fs::PermissionsExt};

use gmmk_proto::{Layout, Slot};
use hidraw_io::Node;
use unglorious_core::simulator::Simulator;
use unglorious_core::{Error, Keyboard, Scope, backup};

fn node() -> Node {
    Node {
        path: "/nonexistent/hidraw".into(),
        vendor_id: 0x320F,
        product_id: 0x5046,
        name: "test".into(),
        version: Some(7),
        port: "1".into(),
        collections: Vec::new(),
    }
}

#[test]
fn backup_has_every_raw_answer() {
    let mut fake = Simulator::new();
    fake.macros[200][..6].copy_from_slice(&[0x80, 9, 4, 0, 1, 4]);
    fake.macros[200][6..9].fill(0);
    let odd = fake.slot(Slot::new(1, 2).unwrap());
    odd.record[2] = 77;
    (odd.keymap[60], odd.keymap[180]) = (6, 12);
    let macros = fake.macros.clone();
    let mut keyboard = Keyboard::new(fake);
    let mut steps = 0;
    let snapshot = keyboard.read(Scope::Backup, |done, _| steps = done);
    let document = backup::document(&snapshot.unwrap(), &node(), Layout::Iso);
    assert!(keyboard.into_transport().writes().is_empty());

    // 3 overall, 5 for each of 9 slots, 256 macros and the check at the end.
    let raw = document["raw"].as_array().unwrap();
    assert_eq!((raw.len(), steps), (305, 305));
    let of_macro = &raw[48 + 200];
    assert_eq!(of_macro["command"], "85");
    assert_eq!(of_macro["address"][0], 200);
    let hex: String = macros[200].iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(of_macro["answer"].as_str().unwrap()[16..], hex);

    assert_eq!(document["keyboard"]["firmware"], "0007");
    let parsed = &document["parsed"];
    assert_eq!(parsed["active"]["effect"], "wave-1");
    let odd = &parsed["slots"][1];
    assert_eq!(odd["properties"]["effect"]["raw"], 77);
    assert_eq!(odd["changed_keys"][0]["key"], "CapsLock");
    assert_eq!(odd["changed_keys"][0]["action"]["kind"], 6);
    let macros = parsed["macros"].as_array().unwrap();
    assert_eq!(macros.len(), 1);
    assert_eq!(macros[0]["id"], 200);
}

#[test]
fn files_are_private_and_never_replaced() {
    let directory = std::env::temp_dir().join(format!("unglorious-backup-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let path = directory.join("backup.json");
    let document = serde_json::json!({ "a": 1 });
    backup::check_free(&path).unwrap();
    backup::save(&document, &path).unwrap();
    let mode = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);

    assert!(matches!(backup::check_free(&path), Err(Error::Unknown(_))));
    let again = backup::save(&serde_json::json!({}), &path);
    assert!(again.unwrap_err().to_string().contains("already exists"));
    assert!(fs::read_to_string(&path).unwrap().contains("\"a\": 1"));
    fs::remove_dir_all(directory).unwrap();
}

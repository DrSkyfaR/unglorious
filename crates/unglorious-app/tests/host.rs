//! Detection in a made-up sysfs. Opens nothing.

mod common;

use std::{fs, os::unix::fs::symlink, path::Path};

use common::Directory;
use unglorious_app::device::{Host, SystemHost, UnsupportedReason};
use unglorious_core::Access;

/// Adds a node as the kernel shows it. `number` counts connections.
fn plug(root: &Path, node: &str, port: &str, number: u32, ids: (&str, &str)) {
    let (vendor, product) = ids;
    let usb = root.join("devices").join(port);
    let name = format!("0003:{vendor}:{product}.{number:04X}");
    let hid = usb.join(format!("{port}:1.2")).join(&name);
    fs::create_dir_all(hid.join("hidraw").join(node)).unwrap();
    fs::write(usb.join("bcdDevice"), "0007\n").unwrap();
    let uevent = format!("HID_ID=0003:0000{vendor}:0000{product}\nHID_NAME=Some device\n");
    fs::write(hid.join("uevent"), uevent).unwrap();
    fs::write(hid.join("report_descriptor"), [0x05, 0x01]).unwrap();
    symlink(&hid, hid.join("hidraw").join(node).join("device")).unwrap();
    let class = root.join("class");
    fs::create_dir_all(&class).unwrap();
    let _ = fs::remove_file(class.join(node));
    symlink(hid.join("hidraw").join(node), class.join(node)).unwrap();
}

#[test]
fn devices_are_sorted_out_by_id() {
    let directory = Directory::new();
    let root = &directory.0;
    let mut host = SystemHost::new(root.join("class"));
    assert!(host.fingerprint().is_empty());
    assert!(host.scan().unwrap().keyboards.is_empty());

    plug(root, "hidraw901", "1-1", 1, ("046D", "C52B"));
    plug(root, "hidraw902", "1-2", 2, ("320F", "50A1"));
    plug(root, "hidraw903", "1-2", 3, ("320F", "50A1"));
    let scan = host.scan().unwrap();
    assert!(scan.keyboards.is_empty());
    // One entry per device, and none for other brands.
    assert_eq!(scan.unsupported.len(), 1);
    assert_eq!(scan.unsupported[0].reason, UnsupportedReason::UnknownModel);
    assert_eq!(scan.unsupported[0].version, Some(7));

    plug(root, "hidraw904", "1-3", 4, ("320F", "5046"));
    let scan = host.scan().unwrap();
    assert_eq!(scan.keyboards.len(), 1);
    // Without the settings interface it runs another firmware.
    assert_eq!(scan.keyboards[0].access, Access::OtherFirmware);
    assert!(host.open(&scan.keyboards[0]).is_err());
}

#[test]
fn a_new_connection_is_noticed_with_the_same_name() {
    let directory = Directory::new();
    let root = &directory.0;
    let mut host = SystemHost::new(root.join("class"));
    plug(root, "hidraw904", "1-3", 4, ("320F", "5046"));
    let before = host.fingerprint();
    let found = host.scan().unwrap().keyboards.remove(0);
    let identity = host.identity(&found);
    assert_eq!(host.fingerprint(), before);
    plug(root, "hidraw904", "1-3", 5, ("320F", "5046"));
    assert_ne!(host.fingerprint(), before);
    assert_ne!(host.identity(&found), identity);
}

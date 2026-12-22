//! Reports about fake sysfs trees.

use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
};

use gmmk_proto::{Effect, Lighting, Slot};
use unglorious_core::{
    Error, Settings, Store, UDEV_RULE,
    report::{Report, Request, System, collect, save},
};

const KEYBOARD: [u8; 8] = [0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0xC0, 0x00];
/// Settings interface of a GMMK PRO ISO.
const SETTINGS: [u8; 23] = [
    0x06, 0x01, 0xFF, 0x09, 0x01, 0xA1, 0x01, 0x85, 0x07, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08,
    0x96, 0xFF, 0x00, 0xB1, 0x02, 0xC0, 0x00,
];
const SERIAL: &str = "SN7-secret.42x";

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("unglorious-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn write(&self, path: &str, content: impl AsRef<[u8]>) {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    fn device(&self, port: &str, ids: (&str, &str), version: &str, name: &str) {
        let usb = format!("sys/bus/usb/devices/{port}");
        self.write(&format!("{usb}/idVendor"), format!("{}\n", ids.0));
        self.write(&format!("{usb}/idProduct"), format!("{}\n", ids.1));
        self.write(&format!("{usb}/bcdDevice"), format!("{version}\n"));
        self.write(&format!("{usb}/product"), format!("{name}\n"));
    }

    /// Adds a HID interface and returns its sysfs directory.
    fn interface(&self, port: &str, number: u8, node: &str, descriptor: &[u8]) -> String {
        let path = format!("sys/bus/usb/devices/{port}/{port}:1.{number}");
        for (file, value) in [
            ("bInterfaceNumber", number),
            ("bInterfaceClass", 3),
            ("bInterfaceSubClass", 1),
            ("bInterfaceProtocol", 1),
        ] {
            self.write(&format!("{path}/{file}"), format!("{value:02x}\n"));
        }
        self.write(&format!("{path}/hid/report_descriptor"), descriptor);
        self.write(&format!("{path}/hid/hidraw/{node}/dev"), "");
        self.write(&format!("dev/{node}"), "");
        symlink("/drivers/usbhid", self.0.join(&path).join("driver")).unwrap();
        path
    }

    fn system(&self) -> System {
        System {
            root: self.0.clone(),
            settings: Some(self.0.join("settings")),
            desktop: Some("KDE".into()),
            session: Some("wayland".into()),
        }
    }

    fn report(&self, request: &Request) -> Report {
        collect(&self.system(), request).unwrap()
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[track_caller]
fn assert_contains(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "{part:?} is missing in:\n{text}");
    }
}

#[test]
fn unknown_device_of_the_vendor() {
    let tree = Tree::new("unknown");
    tree.write("etc/os-release", "NAME=x\nID=fedora\nVERSION_ID=\"43\"\n");
    tree.write("proc/sys/kernel/osrelease", "7.3.9-1\n");
    tree.write(&format!("usr/lib/udev/rules.d/{UDEV_RULE}"), "");
    tree.device("1-2", ("320f", "5fff"), "0102", "New\x1b[2J\u{202e} Board");
    tree.interface("1-2", 0, "hidraw3", &KEYBOARD);
    let report = tree.report(&Request {
        devices: Vec::new(),
        note: Some("does not light up\n\x1b]0;x\x07second line".into()),
    });
    assert_eq!((report.devices, report.others.len()), (1, 0));
    assert_contains(
        &report.text,
        &[
            "report, format 1\n",
            concat!("tool version  ", env!("CARGO_PKG_VERSION"), "\n"),
            "distribution  fedora 43\n",
            "kernel        7.3.9-1\n",
            "desktop       KDE\n",
            "session       wayland\n",
            "installed in /usr/lib/udev/rules.d\n",
            "  does not light up\n",
            "\n320F:5FFF New [2J Board\n",
            "bcdDevice   0102\n",
            "support     unknown device\n",
            "bootloader  unknown\n",
            "interface 00, class 03/01/01, driver usbhid\n",
            "hidraw3, access ok\n",
            "collection 0001:0006\n",
            "descriptor, 8 bytes\n      05 01 09 06 A1 01 C0 00\n",
        ],
    );
    let control = |c: char| c.is_control() && c != '\n';
    assert!(!report.text.contains(control));
}

#[test]
fn devices_of_shared_vendors_stay_out() {
    let tree = Tree::new("shared");
    tree.device("1-1", ("093a", "2510"), "0100", "Glorious looking mouse");
    tree.interface("1-1", 0, "hidraw0", &KEYBOARD);
    tree.device("1-2", ("093a", "822a"), "0100", "Model O 2");
    tree.interface("1-2", 0, "hidraw1", &KEYBOARD);
    tree.device("1-3", ("0781", "5581"), "0100", "Storage");

    let report = tree.report(&Request::default());
    assert_eq!(report.devices, 1);
    assert_contains(
        &report.text,
        &["093A:822A", "not supported yet: Model O 2 Wireless (usb)"],
    );
    for hidden in ["2510", "looking", "0781", "Storage"] {
        assert!(!report.text.contains(hidden), "{hidden}");
    }
    assert_eq!(report.others.len(), 1, "only HID devices are offered");
    assert_eq!(report.others[0].name, "Glorious looking mouse");

    let report = tree.report(&Request {
        devices: vec![(0x093A, 0x2510), (0x1234, 0x5678)],
        note: None,
    });
    assert_eq!(report.devices, 2);
    assert_eq!(report.missing, [(0x1234, 0x5678)]);
    assert_contains(&report.text, &["093A:2510 Glorious", "1234:5678 was asked"]);
}

#[test]
fn serial_numbers_never_appear() {
    let tree = Tree::new("serial");
    for (port, product) in [("1-1", "5046"), ("1-2", "5fff"), ("1-3", "0001")] {
        let vendor = if port == "1-3" { "1234" } else { "320f" };
        tree.device(port, (vendor, product), SERIAL, &format!("Board {SERIAL}"));
        let usb = format!("sys/bus/usb/devices/{port}");
        tree.write(&format!("{usb}/manufacturer"), format!("Maker{SERIAL}\n"));
        let path = tree.interface(port, 0, "hidraw7", &KEYBOARD);
        tree.write(&format!("{path}/interface"), SERIAL);
        tree.write(&format!("{path}/hid/hidraw/hidraw{SERIAL}/dev"), "");
        fs::remove_file(tree.0.join(&path).join("driver")).unwrap();
        let driver = tree.0.join(&path).join("driver");
        symlink(Path::new("/drivers").join(SERIAL), driver).unwrap();
        // One device tells its serial number only through the HID device.
        let uevent = format!("HID_NAME=Board {SERIAL}\nHID_PHYS={SERIAL}\nHID_UNIQ={SERIAL}\n");
        tree.write(&format!("{path}/hid/uevent"), uevent);
        if port != "1-2" {
            tree.write(&format!("{usb}/serial"), format!("{SERIAL}\n"));
        }
    }
    tree.write("settings/320f-5046.json", format!("{{\"x\": {SERIAL}"));

    let report = tree.report(&Request::default());
    assert_eq!((report.devices, report.others.len()), (2, 1));
    assert_contains(&report.text, &["hidraw7", "the file cannot be read"]);
    let all = format!("{}{:?}", report.text, report.others).to_lowercase();
    for part in ["sn7", "secret", "42x"] {
        assert!(!all.contains(part), "{part} in:\n{all}");
    }
    let root = tree.0.to_str().unwrap();
    assert!(!report.text.contains(root), "no local paths");
}

#[test]
fn supported_keyboard_with_settings() {
    let tree = Tree::new("supported");
    tree.device("1-2", ("320f", "5046"), "0007", "GMMK Pro");
    tree.interface("1-2", 0, "hidraw4", &KEYBOARD);
    tree.interface("1-2", 2, "hidraw5", &SETTINGS);
    fs::remove_file(tree.0.join("dev/hidraw4")).unwrap();
    let node = tree.0.join("dev/hidraw5");
    fs::set_permissions(&node, fs::Permissions::from_mode(0o000)).unwrap();
    let is_root = fs::File::open(&node).is_ok();

    let report = tree.report(&Request::default());
    assert_contains(&report.text, &["stored      nothing\n"]);
    assert!(
        !tree.0.join("settings").exists(),
        "a report creates nothing"
    );

    let mut settings = Settings::default();
    let slot = settings.slot_mut(Slot::new(2, 3).unwrap());
    slot.lighting = Some(Lighting {
        effect: Effect::Static,
        ..Default::default()
    });
    slot.keys = Some([(20, "ctrl+c".parse().unwrap())].into());
    let store = Store::open_in(tree.0.join("settings"), 0x5046).unwrap();
    store.prepare(&settings).unwrap().commit().unwrap();

    // The store is still locked here, which must not block the report.
    let text = tree.report(&Request::default()).text;
    assert_contains(
        &text,
        &[
            "support     supported model GMMK PRO ISO\n",
            "bootloader  no\n",
            "active profile unknown\n",
            "profile 2, layer 3: effect static, latency unknown, key colours unknown, keys known\n",
            "hidraw4, access failed, entity not found\n",
            "collection FF01:0001, feature 07 255 bytes\n",
        ],
    );
    assert!(is_root || text.contains("hidraw5, access denied\n"));
    assert!(!text.contains("ctrl"));
}

#[test]
fn bootloader_mode() {
    let tree = Tree::new("bootloader");
    tree.device("1-1", ("320f", "b009"), "0001", "");
    tree.device("1-2", ("320f", "5046"), "2000", "Board");
    tree.device("1-3", ("2442", "b051"), "0001", "Board");
    let text = tree.report(&Request::default()).text;
    assert_eq!(text.matches("bootloader  yes").count(), 3, "{text}");
    assert_contains(&text, &["320F:B009 (no name)\n", "firmware is missing\n"]);
}

#[test]
fn no_devices() {
    let tree = Tree::new("none");
    let report = tree.report(&Request::default());
    assert_eq!((report.devices, report.others.len()), (0, 0));
    assert_contains(
        &report.text,
        &[
            "distribution  unknown\n",
            "udev rule     not installed\n",
            "No Glorious device was found.\n",
        ],
    );
}

#[test]
fn existing_files_are_kept() {
    let tree = Tree::new("file");
    let path = tree.0.join("report.txt");
    save("first", &path, false).unwrap();
    let error = save("second", &path, false).unwrap_err();
    assert!(matches!(&error, Error::Storage { source, .. }
            if source.kind() == std::io::ErrorKind::AlreadyExists));
    assert_eq!(fs::read_to_string(&path).unwrap(), "first");
    save("2nd", &path, true).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "2nd");
}

#[test]
fn links_and_missing_rights_are_errors() {
    let tree = Tree::new("links");
    tree.write("private", "mine");
    let (link, dangling) = (tree.0.join("link"), tree.0.join("dangling"));
    symlink(tree.0.join("private"), &link).unwrap();
    symlink(tree.0.join("nowhere"), &dangling).unwrap();
    for path in [&link, &dangling, &tree.0] {
        for replace in [false, true] {
            assert!(save("x", path, replace).is_err(), "{path:?} {replace}");
        }
    }
    assert_eq!(fs::read_to_string(tree.0.join("private")).unwrap(), "mine");
    assert!(!tree.0.join("nowhere").exists());

    let locked = tree.0.join("locked");
    fs::create_dir(&locked).unwrap();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let is_root = fs::write(locked.join("probe"), "").is_ok();
    assert!(is_root || save("x", &locked.join("report.txt"), false).is_err());
}

#[test]
fn receiver_behind_a_hub_and_device_without_driver() {
    let tree = Tree::new("hub");
    tree.device("1-1", ("05e3", "0610"), "0100", "Hub");
    tree.device("1-1.2", ("093a", "822d"), "0100", "Receiver");
    for number in [10, 2, 0] {
        tree.interface("1-1.2", number, &format!("hidraw{number}"), &KEYBOARD);
    }
    // The kernel shows the devices of a hub inside the hub as well.
    let devices = tree.0.join("sys/bus/usb/devices");
    symlink(devices.join("1-1.2"), devices.join("1-1/1-1.2")).unwrap();
    tree.device("1-3", ("320f", "5fff"), "0100", "Unbound");
    let unbound = tree.0.join(tree.interface("1-3", 0, "hidraw9", &KEYBOARD));
    fs::remove_dir_all(unbound.join("hid")).unwrap();
    fs::remove_file(unbound.join("driver")).unwrap();

    let report = tree.report(&Request::default());
    assert_eq!((report.devices, report.others.len()), (2, 0));
    assert!(!report.text.contains("Hub"));
    assert_contains(
        &report.text,
        &[
            "not supported yet: Model O 2 Wireless (receiver)\n",
            "driver none\n    no hidraw node\n    no report descriptor\n",
        ],
    );
    let position = |number| report.text.find(&format!("interface {number}")).unwrap();
    assert!(position("00") < position("02") && position("02") < position("0A"));
}

#[test]
fn vanishing_devices_and_damaged_values() {
    let tree = Tree::new("vanishing");
    let devices = tree.0.join("sys/bus/usb/devices");
    tree.device("1-1", ("320f", "5fff"), "0100", "Half gone");
    tree.interface("1-1", 0, "hidraw1", &KEYBOARD);
    let gone = tree.interface("1-1", 1, "hidraw2", &KEYBOARD);
    fs::remove_file(tree.0.join(gone).join("bInterfaceClass")).unwrap();
    symlink("/nowhere/1-2", devices.join("1-2")).unwrap();
    tree.device("1-3", ("320f", "5ffe"), "0100", "No product id");
    fs::remove_file(devices.join("1-3/idProduct")).unwrap();
    tree.device("1-4", ("320f", "50461"), "0100", "Bad id");
    tree.device("1-5", ("320f", "5ffd"), "zz", &"\u{202e}x".repeat(5000));
    fs::write(
        devices.join("1-5/manufacturer"),
        b"\xff\x00\nFAKE:0001\x1b]0;",
    )
    .unwrap();
    // Sizes beyond 64 bits, then an end without a beginning.
    let hostile = [
        0xA1, 0x01, 0x77, 0xFF, 0xFF, 0xFF, 0xFF, 0x97, 0xFF, 0xFF, 0xFF, 0xFF, 0x81, 0x02, 0x81,
        0x02, 0xC0, 0xC0, 0xFE,
    ];
    tree.interface("1-5", 0, "hidraw5", &hostile);

    let report = tree.report(&Request::default());
    assert_eq!(report.devices, 2);
    assert_contains(&report.text, &["hidraw1,", "bcdDevice   unknown\n"]);
    assert!(!report.text.contains("hidraw2"));
    assert!(!report.text.contains("\nFAKE"), "a name is one line");
    assert!(report.text.lines().all(|line| line.chars().count() < 120));
    assert!(!report.text.contains(['\x1b', '\u{202e}', '\0', '\u{fffd}']));
}

#[test]
fn parts_of_a_serial_number_never_appear() {
    let tree = Tree::new("parts");
    tree.device("1-1", ("320f", "5fff"), "0100", "Board 9F3C");
    tree.write("sys/bus/usb/devices/1-1/serial", "0012-9f3c\n");
    tree.device("1-2", ("320f", "5ffe"), "0100", "Board QX7W-LMNO");
    let path = tree.interface("1-2", 0, "hidraw1", &KEYBOARD);
    // The descriptor may already be gone while the serial number is still there.
    fs::remove_file(tree.0.join(&path).join("hid/report_descriptor")).unwrap();
    tree.write(&format!("{path}/hid/uevent"), "HID_UNIQ=qx7wlmno\n");
    let text = tree.report(&Request::default()).text;
    assert_eq!(text.matches(" Board [removed]\n").count(), 2, "{text}");
}

#[test]
fn update_mode_of_a_supported_keyboard_is_named() {
    let tree = Tree::new("update");
    tree.device("1-1", ("320f", "b009"), "0001", "");
    let text = tree.report(&Request::default()).text;
    assert_contains(&text, &["firmware update mode of GMMK PRO (bootloader)\n"]);
}

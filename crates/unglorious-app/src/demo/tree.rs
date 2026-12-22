//! Files of the demo, in a private directory that vanishes at the end.

use std::{
    env, fs, io,
    os::unix::fs::{DirBuilderExt, symlink},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

use gmmk_proto::{Effect, Lighting, Rgb, Slot};
use unglorious_core::{Settings, Store, UDEV_RULE, report::System};

use super::Scenario;

/// Settings interface: usage FF01:0001, feature report 7 with 255 bytes.
const DESCRIPTOR: [u8; 22] = [
    0x06, 0x01, 0xFF, 0x09, 0x01, 0xA1, 0x01, 0x85, 0x07, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08,
    0x96, 0xFF, 0x00, 0xB1, 0x02, 0xC0,
];

pub(crate) struct Directory(PathBuf);

impl Directory {
    pub fn new(scenario: Scenario) -> io::Result<Self> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let base = env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        let base = base
            .filter(|path| path.is_dir())
            .unwrap_or_else(env::temp_dir);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("unglorious-demo-{}-{count}", std::process::id());
        let directory = Self(base.join(name));
        // Fails if it exists, so nobody can prepare one with links in it.
        fs::DirBuilder::new().mode(0o700).create(&directory.0)?;
        directory.fill(scenario)?;
        Ok(directory)
    }

    pub fn settings(&self) -> PathBuf {
        self.0.join("settings")
    }

    /// Describes a computer with the simulated keyboard only.
    pub fn system(&self) -> System {
        System {
            root: self.0.join("root"),
            settings: Some(self.settings()),
            desktop: env::var("XDG_CURRENT_DESKTOP").ok(),
            session: env::var("XDG_SESSION_TYPE").ok(),
        }
    }

    fn fill(&self, scenario: Scenario) -> io::Result<()> {
        if !matches!(scenario, Scenario::Empty | Scenario::NoDevice) {
            let store = Store::open_in(self.settings(), 0x5046).map_err(io::Error::other)?;
            let pending = store.prepare(&example()).map_err(io::Error::other)?;
            pending.commit().map_err(io::Error::other)?;
        }
        let root = self.0.join("root");
        write(&root.join("etc/os-release"), "ID=demo\nVERSION_ID=1\n")?;
        write(&root.join("proc/sys/kernel/osrelease"), "0.0.0-demo\n")?;
        if scenario != Scenario::NoPermission {
            write(&root.join("etc/udev/rules.d").join(UDEV_RULE), "")?;
        }
        let device = match scenario {
            Scenario::NoDevice => return Ok(()),
            Scenario::UnknownModel => ("50a1", "0102"),
            Scenario::Bootloader => ("b046", "0100"),
            _ => ("5046", "0007"),
        };
        let usb = root.join("sys/bus/usb/devices/3-1.2");
        for (name, value) in [
            ("idVendor", "320f"),
            ("idProduct", device.0),
            ("bcdDevice", device.1),
            ("product", "Simulated keyboard"),
        ] {
            write(&usb.join(name), value)?;
        }
        let interface = usb.join("3-1.2:1.2");
        for (name, value) in [
            ("bInterfaceNumber", "02"),
            ("bInterfaceClass", "03"),
            ("bInterfaceSubClass", "00"),
            ("bInterfaceProtocol", "00"),
        ] {
            write(&interface.join(name), value)?;
        }
        symlink("/drivers/usbhid", interface.join("driver"))?;
        let hid = interface.join("hid");
        write(&hid.join("report_descriptor"), DESCRIPTOR)?;
        write(&hid.join("hidraw/hidraw0/dev"), "")?;
        write(&root.join("dev/hidraw0"), "")
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, content: impl AsRef<[u8]>) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)
}

/// What an earlier use of the program would have left.
fn example() -> Settings {
    let mut settings = Settings::default();
    let looks = [
        (1, 1, Effect::Static, Some(Rgb(0xFF, 0x80, 0x00))),
        (1, 2, Effect::Wave1, None),
        (2, 1, Effect::Spiral, None),
    ];
    for (profile, layer, effect, colour) in looks {
        let slot = Slot::new(profile, layer).expect("both are 1-3");
        settings.slot_mut(slot).lighting = Some(Lighting {
            effect,
            colour,
            ..Lighting::default()
        });
    }
    for (profile, name) in [(1, "Everyday"), (2, "Games"), (3, "Editing")] {
        settings.profile_names.insert(profile, name.into());
    }
    settings
}

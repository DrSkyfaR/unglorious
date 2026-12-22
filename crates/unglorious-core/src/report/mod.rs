//! A text file that tells us what we need to support a device.
//!
//! People pass this file on, often in public. Whatever is added here must not
//! identify a person or a single device. Nothing is ever sent by this program.

mod format;
mod known;

use std::{
    env, fs, io,
    io::Write,
    path::{Path, PathBuf},
};

use hidraw_io::{UsbDevice, clean, usb_devices};

use crate::{Error, UDEV_RULE, store};

/// Raise this when the meaning of a line changes.
pub const FORMAT_VERSION: u32 = 1;
pub const DEFAULT_FILE: &str = "unglorious-report.txt";
/// Where reports go. Everybody can get an account there, which the server the
/// project is developed on does not offer.
pub const ADDRESS: &str = "https://github.com/DrSkyfaR/unglorious/issues";

/// Shown to the user together with every report.
pub const CONTENTS: &str = "\
It contains:
  - the version of this program, your distribution, kernel, desktop and session type
  - whether the udev rule is installed
  - for each Glorious device, and each one you named: ids, name, version, interfaces,
    access rights and report descriptors
  - for a supported keyboard: which settings are known, and the names of its effects
  - your note, if you wrote one
Serial numbers, user and computer name, key presses, key assignments and macros are
left out.";

const TEXT_LENGTH: usize = 80;
const NOTE_LENGTH: usize = 4000;

/// Where to look. Tests use a directory of their own as `root`.
pub struct System {
    pub root: PathBuf,
    /// Directory with the settings files of this program.
    pub settings: Option<PathBuf>,
    pub desktop: Option<String>,
    pub session: Option<String>,
}

impl System {
    pub fn current() -> Self {
        Self {
            root: "/".into(),
            settings: store::directory(),
            desktop: env::var("XDG_CURRENT_DESKTOP").ok(),
            session: env::var("XDG_SESSION_TYPE").ok(),
        }
    }

    fn line(&self, path: &str) -> Option<String> {
        let text = fs::read_to_string(self.root.join(path)).ok()?;
        text.lines().next().map(str::to_owned)
    }

    fn distribution(&self) -> Option<String> {
        let read = |path| fs::read_to_string(self.root.join(path)).ok();
        let release = read("etc/os-release").or_else(|| read("usr/lib/os-release"))?;
        let field = |name: &str| {
            let mut lines = release.lines();
            let value = lines.find_map(|l| l.strip_prefix(name)?.strip_prefix('='))?;
            Some(value.trim_matches(['"', '\'']).to_owned())
        };
        let version = field("VERSION_ID").unwrap_or_else(|| "(no version)".into());
        Some(format!("{} {version}", field("ID")?))
    }

    fn rule_directories(&self) -> Vec<&'static str> {
        let mut directories = vec![
            "/etc/udev/rules.d",
            "/usr/local/lib/udev/rules.d",
            "/usr/lib/udev/rules.d",
        ];
        directories.retain(|d| self.root.join(&d[1..]).join(UDEV_RULE).exists());
        directories
    }
}

/// What the user asks for beyond the devices we recognise.
#[derive(Debug, Clone, Default)]
pub struct Request {
    /// Vendor and product id.
    pub devices: Vec<(u16, u16)>,
    pub note: Option<String>,
}

/// A connected device that is not in the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Other {
    pub vendor_id: u16,
    pub product_id: u16,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub text: String,
    /// Number of devices in the report.
    pub devices: usize,
    /// Requested devices that are not connected.
    pub missing: Vec<(u16, u16)>,
    /// Only for the screen, so that the user can pick one. Not in the text.
    pub others: Vec<Other>,
}

/// Collects everything. Reads system files only and opens no device.
pub fn collect(system: &System, request: &Request) -> Result<Report, Error> {
    let ids = |device: &UsbDevice| (device.vendor_id, device.product_id);
    let connected = usb_devices(&system.root).map_err(Error::Device)?;
    let mut missing = request.devices.clone();
    missing.sort_unstable();
    missing.dedup();
    missing.retain(|wanted| !connected.iter().any(|device| ids(device) == *wanted));
    let (devices, others): (Vec<_>, Vec<_>) = connected.into_iter().partition(|device| {
        let (vendor, product) = ids(device);
        known::is_relevant(vendor, product) || request.devices.contains(&(vendor, product))
    });
    let others = others.into_iter().filter(UsbDevice::is_hid);
    Ok(Report {
        text: format::report(system, request, &devices, &missing),
        devices: devices.len(),
        missing,
        others: others
            .map(|device| Other {
                vendor_id: device.vendor_id,
                product_id: device.product_id,
                name: device.name,
            })
            .collect(),
    })
}

/// True for devices that belong into a report, supported or not.
pub fn is_vendor_device(vendor_id: u16, product_id: u16) -> bool {
    known::is_relevant(vendor_id, product_id)
}

/// Writes the report. An existing file is an error unless `replace` is set.
/// Links and device nodes are never written to: a link could lead to any file.
pub fn save(text: &str, path: &Path, replace: bool) -> Result<(), Error> {
    let mut options = fs::OpenOptions::new();
    options.write(true);
    if replace {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    let write = || {
        if replace && fs::symlink_metadata(path).is_ok_and(|found| !found.is_file()) {
            let message = "is not a regular file and will not be replaced";
            return Err(io::Error::new(io::ErrorKind::InvalidInput, message));
        }
        options.open(path)?.write_all(text.as_bytes())
    };
    write().map_err(|source| Error::Storage {
        path: path.to_owned(),
        source,
    })
}

/// What to do with a finished report.
pub fn next_step() -> String {
    format!(
        "Nothing was sent. Please read the report first, then open an issue with it at {ADDRESS}"
    )
}

fn plain(text: Option<String>) -> String {
    let text = text.map(|text| clean(&text, TEXT_LENGTH));
    text.filter(|text| !text.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

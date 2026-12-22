//! Where keyboards come from: the system, or a simulation.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use hidraw_io::Node;
use unglorious_core::{Access, Error, Found, Keyboard, Readable, find, report::is_vendor_device};

/// An open connection.
pub type Link = Box<dyn Readable + Send>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsupportedReason {
    UnknownModel,
    /// A known keyboard without the vendor firmware, for example with QMK.
    OtherFirmware,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unsupported {
    pub name: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub version: Option<u16>,
    pub reason: UnsupportedReason,
}

#[derive(Debug, Clone, Default)]
pub struct Scan {
    pub keyboards: Vec<Found>,
    pub unsupported: Vec<Unsupported>,
}

pub trait Host: Send {
    /// Changes whenever something is plugged in or out. Called often, so it has
    /// to be cheap.
    fn fingerprint(&mut self) -> Vec<String>;

    /// Opens no device.
    fn scan(&mut self) -> io::Result<Scan>;

    /// Differs after a keyboard was plugged in again, even at the same port.
    fn identity(&mut self, keyboard: &Found) -> String;

    fn open(&mut self, keyboard: &Found) -> Result<Link, Error>;
}

/// Real keyboards.
#[derive(Debug, Clone)]
pub struct SystemHost {
    class: PathBuf,
}

impl Default for SystemHost {
    fn default() -> Self {
        Self::new("/sys/class/hidraw")
    }
}

impl SystemHost {
    pub fn new(class: impl Into<PathBuf>) -> Self {
        Self {
            class: class.into(),
        }
    }
}

impl Host for SystemHost {
    /// Node names are reused, but the links lead to a directory with a new number
    /// for each connection.
    fn fingerprint(&mut self) -> Vec<String> {
        let entries = fs::read_dir(&self.class).into_iter().flatten().flatten();
        let text = |path: &Path| path.to_string_lossy().into_owned();
        let mut links: Vec<String> = entries
            .map(|entry| entry.path())
            .map(|path| fs::read_link(&path).map_or_else(|_| text(&path), |link| text(&link)))
            .collect();
        links.sort_unstable();
        links
    }

    fn scan(&mut self) -> io::Result<Scan> {
        let nodes = hidraw_io::scan_in(&self.class)?;
        let keyboards = find(nodes.clone());
        let mut unsupported = Vec::new();
        let mut ports = Vec::new();
        for node in nodes {
            let is_found = keyboards.iter().any(|found| found.node.port == node.port);
            let is_ours = is_vendor_device(node.vendor_id, node.product_id);
            if is_ours && !is_found && !ports.contains(&node.port) {
                ports.push(node.port.clone());
                unsupported.push(unknown_model(node));
            }
        }
        Ok(Scan {
            keyboards,
            unsupported,
        })
    }

    fn identity(&mut self, keyboard: &Found) -> String {
        let name = keyboard.node.path.file_name().unwrap_or_default();
        let link = fs::read_link(self.class.join(name)).unwrap_or_default();
        link.to_string_lossy().into_owned()
    }

    fn open(&mut self, keyboard: &Found) -> Result<Link, Error> {
        if keyboard.access != Access::Ready {
            return Err(Error::Device(io::ErrorKind::PermissionDenied.into()));
        }
        Ok(Box::new(Keyboard::open(keyboard)?.into_transport()))
    }
}

fn unknown_model(node: Node) -> Unsupported {
    Unsupported {
        name: node.name,
        vendor_id: node.vendor_id,
        product_id: node.product_id,
        version: node.version,
        reason: UnsupportedReason::UnknownModel,
    }
}

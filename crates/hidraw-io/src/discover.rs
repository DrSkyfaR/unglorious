//! Lists hidraw nodes from sysfs. Needs no access rights to the devices.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::descriptor::{self, Collection};

const BUS_USB: u16 = 0x0003;

#[derive(Debug, Clone)]
pub struct Node {
    /// Device file, for example `/dev/hidraw3`.
    pub path: PathBuf,
    pub vendor_id: u16,
    pub product_id: u16,
    pub name: String,
    /// USB `bcdDevice`; vendors use it as firmware version.
    pub version: Option<u16>,
    /// USB port path. Equal for all interfaces of one device.
    pub port: String,
    pub collections: Vec<Collection>,
}

impl Node {
    pub fn collection(&self, (page, usage): (u16, u16)) -> Option<&Collection> {
        self.collections
            .iter()
            .find(|c| (c.usage_page, c.usage) == (page, usage))
    }
}

/// All USB hidraw nodes of the system.
pub fn scan() -> io::Result<Vec<Node>> {
    scan_in(Path::new("/sys/class/hidraw"))
}

/// Like [`scan`], for another sysfs directory.
pub fn scan_in(class: &Path) -> io::Result<Vec<Node>> {
    let entries = match fs::read_dir(class) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths: Vec<PathBuf> = entries
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    paths.sort();
    // A device can vanish while it is being read, so failures only skip it.
    Ok(paths.iter().filter_map(|path| read_node(path)).collect())
}

fn read_node(class_entry: &Path) -> Option<Node> {
    let hid = class_entry.join("device").canonicalize().ok()?;
    let uevent = fs::read_to_string(hid.join("uevent")).ok()?;
    let field = |name: &str| {
        uevent
            .lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
    };
    let mut id = field("HID_ID")?
        .split(':')
        .map(|part| u32::from_str_radix(part, 16).ok());
    let (bus, vendor, product) = (id.next()??, id.next()??, id.next()??);
    if bus != u32::from(BUS_USB) {
        return None;
    }
    // hid device -> usb interface -> usb device
    let usb = hid.parent()?.parent()?;
    let version = fs::read_to_string(usb.join("bcdDevice")).ok();
    Some(Node {
        path: Path::new("/dev").join(class_entry.file_name()?),
        vendor_id: vendor.try_into().ok()?,
        product_id: product.try_into().ok()?,
        name: field("HID_NAME").unwrap_or_default().trim().to_owned(),
        version: version.and_then(|v| u16::from_str_radix(v.trim(), 16).ok()),
        port: usb.file_name()?.to_string_lossy().into_owned(),
        collections: descriptor::parse(&fs::read(hid.join("report_descriptor")).ok()?),
    })
}

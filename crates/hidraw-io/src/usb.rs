//! Facts about USB devices from sysfs, for reports. Opens no device.

use std::{
    ffi::CString,
    fs, io,
    os::unix::ffi::OsStrExt,
    path::{Path, PathBuf},
};

use crate::text::clean_name;

const CLASS_HID: u8 = 3;
const NAME_LENGTH: usize = 80;

/// The serial number is left out on purpose, also where it is part of the name.
#[derive(Debug, Clone)]
pub struct UsbDevice {
    pub vendor_id: u16,
    pub product_id: u16,
    pub name: String,
    /// `bcdDevice`; vendors use it as firmware version.
    pub version: Option<u16>,
    pub interfaces: Vec<Interface>,
}

impl UsbDevice {
    pub fn is_hid(&self) -> bool {
        self.interfaces.iter().any(|i| i.class == CLASS_HID)
    }
}

#[derive(Debug, Clone)]
pub struct Interface {
    pub number: u8,
    pub class: u8,
    pub subclass: u8,
    pub protocol: u8,
    /// USB driver, then HID driver.
    pub drivers: Vec<String>,
    /// Raw report descriptor; empty if the kernel shows none.
    pub descriptor: Vec<u8>,
    pub hidraw: Option<Hidraw>,
}

#[derive(Debug, Clone)]
pub struct Hidraw {
    /// For example `hidraw3`.
    pub name: String,
    pub access: NodeAccess,
}

/// Whether the present user may read and write a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeAccess {
    Ok,
    Denied,
    Failed(io::ErrorKind),
}

/// All USB devices below `root`, which is `/` except in tests.
pub fn usb_devices(root: &Path) -> io::Result<Vec<UsbDevice>> {
    let entries = match fs::read_dir(root.join("sys/bus/usb/devices")) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths: Vec<PathBuf> = entries
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<_>>()?;
    paths.sort();
    // Interfaces are listed here too, but have no ids and are skipped.
    Ok(paths.iter().filter_map(|p| read_device(root, p)).collect())
}

fn read_device(root: &Path, usb: &Path) -> Option<UsbDevice> {
    let vendor_id = hex(&usb.join("idVendor"))?;
    let product_id = hex(&usb.join("idProduct"))?;
    let mut serials: Vec<String> = text(&usb.join("serial")).into_iter().collect();
    let mut paths: Vec<PathBuf> = children(usb)
        .into_iter()
        .filter(|path| path.join("bInterfaceNumber").exists())
        .collect();
    paths.sort();
    for hid in paths.iter().flat_map(|path| children(path)) {
        let uevent = text(&hid.join("uevent")).unwrap_or_default();
        let unique = uevent.lines().filter_map(|l| l.strip_prefix("HID_UNIQ="));
        serials.extend(unique.map(str::to_owned));
    }
    let maker = text(&usb.join("manufacturer")).unwrap_or_default();
    let product = text(&usb.join("product")).unwrap_or_default();
    let name = if product.starts_with(maker.trim()) {
        product
    } else {
        format!("{maker} {product}")
    };
    let mut interfaces: Vec<Interface> = paths
        .iter()
        .filter_map(|path| read_interface(root, path, &serials))
        .collect();
    interfaces.sort_by_key(|i| i.number);
    Some(UsbDevice {
        vendor_id,
        product_id,
        name: clean_name(&name, &serials, NAME_LENGTH),
        version: hex(&usb.join("bcdDevice")),
        interfaces,
    })
}

fn read_interface(root: &Path, path: &Path, serials: &[String]) -> Option<Interface> {
    let byte = |name: &str| hex(&path.join(name))?.try_into().ok();
    let hid = hid_device(path);
    let node = hid.iter().flat_map(|hid| children(&hid.join("hidraw")));
    let node = node
        .filter_map(|path| Some(path.file_name()?.to_str()?.to_owned()))
        .find(|name| {
            name.strip_prefix("hidraw")
                .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        });
    let drivers = [Some(path), hid.as_deref()].into_iter().flatten();
    Some(Interface {
        number: byte("bInterfaceNumber")?,
        class: byte("bInterfaceClass")?,
        subclass: byte("bInterfaceSubClass")?,
        protocol: byte("bInterfaceProtocol")?,
        drivers: drivers
            .filter_map(|path| fs::read_link(path.join("driver")).ok())
            .filter_map(|link| Some(link.file_name()?.to_string_lossy().into_owned()))
            .map(|name| clean_name(&name, serials, NAME_LENGTH))
            .collect(),
        descriptor: hid
            .and_then(|hid| fs::read(hid.join("report_descriptor")).ok())
            .unwrap_or_default(),
        hidraw: node.map(|name| Hidraw {
            access: access(&root.join("dev").join(&name)),
            name,
        }),
    })
}

fn hid_device(interface: &Path) -> Option<PathBuf> {
    children(interface)
        .into_iter()
        .find(|path| path.join("report_descriptor").exists())
}

/// Asks the kernel without opening the node, so nothing typed can be read.
pub fn access(path: &Path) -> NodeAccess {
    let Ok(path) = CString::new(path.as_os_str().as_bytes()) else {
        return NodeAccess::Failed(io::ErrorKind::InvalidInput);
    };
    // SAFETY: the path is a valid C string that lives until the call returns.
    if unsafe { libc::access(path.as_ptr(), libc::R_OK | libc::W_OK) } == 0 {
        return NodeAccess::Ok;
    }
    match io::Error::last_os_error().kind() {
        io::ErrorKind::PermissionDenied => NodeAccess::Denied,
        other => NodeAccess::Failed(other),
    }
}

/// Empty if the directory is missing: a device can vanish at any time.
fn children(directory: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(directory).into_iter().flatten();
    entries
        .filter_map(|entry| Some(entry.ok()?.path()))
        .collect()
}

fn text(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

fn hex(path: &Path) -> Option<u16> {
    u16::from_str_radix(text(path)?.trim(), 16).ok()
}

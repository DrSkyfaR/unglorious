//! Finds and talks to HID devices through Linux hidraw.

pub mod descriptor;
mod device;
mod discover;
mod text;
mod usb;

pub use descriptor::Collection;
pub use device::HidDevice;
pub use discover::{Node, scan, scan_in};
pub use text::clean;
pub use usb::{Hidraw, Interface, NodeAccess, UsbDevice, access, usb_devices};

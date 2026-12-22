//! Finding a keyboard and writing sequences to it.

use std::{io, thread, time::Duration};

use gmmk_proto::{
    Frame, Model, REPORT_ID, REPORT_LEN, ReadRequest,
    frame::FULL_WAIT,
    model::{RECOVERY_VERSION, SET_USAGE, is_bootloader},
};
use hidraw_io::{Collection, HidDevice, Node, NodeAccess};

use crate::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Ready,
    /// The udev rule is missing.
    Denied,
    /// In firmware update mode or waiting for a repair. Never written to.
    UpdateMode,
    /// Known ids, but not the vendor firmware (for example QMK).
    OtherFirmware,
}

#[derive(Debug, Clone)]
pub struct Found {
    pub name: String,
    pub model: Option<&'static Model>,
    pub node: Node,
    pub access: Access,
}

/// True for the settings interface of the vendor firmware.
pub(crate) fn is_configuration(collections: &[Collection]) -> bool {
    collections
        .iter()
        .find(|c| (c.usage_page, c.usage) == SET_USAGE)
        .is_some_and(|c| c.feature.get(&REPORT_ID) == Some(&(REPORT_LEN - 1)))
}

/// Sorts out supported keyboards, one entry per USB port. Opens none of them.
pub fn find(nodes: Vec<Node>) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    for node in nodes {
        let model = Model::find(node.vendor_id, node.product_id);
        let bootloader = is_bootloader(node.vendor_id, node.product_id);
        if model.is_none() && !bootloader {
            continue;
        }
        let access = if bootloader || node.version == Some(RECOVERY_VERSION) {
            Access::UpdateMode
        } else if !is_configuration(&node.collections) {
            Access::OtherFirmware
        } else {
            match hidraw_io::access(&node.path) {
                NodeAccess::Ok => Access::Ready,
                NodeAccess::Denied | NodeAccess::Failed(_) => Access::Denied,
            }
        };
        let name = model.map_or_else(|| node.name.clone(), |m| m.name.to_owned());
        let entry = Found {
            name,
            model,
            node,
            access,
        };
        match found
            .iter_mut()
            .find(|other| other.node.port == entry.node.port)
        {
            None => found.push(entry),
            // The configuration interface decides over the other interfaces.
            Some(other) if other.access == Access::OtherFirmware => *other = entry,
            Some(_) => {}
        }
    }
    found
}

/// Where frames go: a keyboard, a dry run or a test.
pub trait Transport {
    fn send(&mut self, frame: &Frame) -> io::Result<()>;

    fn pause(&mut self, duration: Duration) {
        thread::sleep(duration);
    }
}

impl Transport for HidDevice {
    fn send(&mut self, frame: &Frame) -> io::Result<()> {
        self.set_feature(frame.as_bytes())
    }
}

impl<T: Transport + ?Sized> Transport for Box<T> {
    fn send(&mut self, frame: &Frame) -> io::Result<()> {
        (**self).send(frame)
    }

    fn pause(&mut self, duration: Duration) {
        (**self).pause(duration);
    }
}

/// A [`Transport`] that can also ask the keyboard for its settings.
pub trait Readable: Transport {
    fn request(&mut self, request: &ReadRequest) -> io::Result<()>;

    /// The feature report the keyboard returns now, complete or not.
    fn answer(&mut self) -> io::Result<Vec<u8>>;
}

impl Readable for HidDevice {
    fn request(&mut self, request: &ReadRequest) -> io::Result<()> {
        self.set_feature(request.as_bytes())
    }

    fn answer(&mut self) -> io::Result<Vec<u8>> {
        self.get_feature(REPORT_ID, REPORT_LEN)
    }
}

impl<T: Readable + ?Sized> Readable for Box<T> {
    fn request(&mut self, request: &ReadRequest) -> io::Result<()> {
        (**self).request(request)
    }

    fn answer(&mut self) -> io::Result<Vec<u8>> {
        (**self).answer()
    }
}

pub struct Keyboard<T> {
    pub(crate) transport: T,
    /// False while the keyboard may still be storing something. The keyboard has
    /// room for one command only, so the next one would replace the unfinished one
    /// or damage the data it is storing.
    /// Starts as false: a stopped program may have written a moment ago.
    pub(crate) idle: bool,
}

impl Keyboard<HidDevice> {
    pub fn open(found: &Found) -> Result<Self, Error> {
        if found.model.is_none()
            || matches!(found.access, Access::UpdateMode | Access::OtherFirmware)
        {
            return Err(Error::Unknown(format!(
                "{} must not be written to",
                found.name
            )));
        }
        HidDevice::open(&found.node)
            .map(Self::new)
            .map_err(Error::Device)
    }
}

impl<T: Transport> Keyboard<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            idle: false,
        }
    }

    pub(crate) fn wait_until_idle(&mut self) {
        if !self.idle {
            self.transport.pause(FULL_WAIT);
            self.idle = true;
        }
    }

    /// Sends all frames in order and stops at the first failure. Starts with a
    /// wait, unless the keyboard is known to be idle.
    pub fn write(
        &mut self,
        frames: &[Frame],
        mut progress: impl FnMut(usize, usize),
    ) -> Result<(), Error> {
        if frames.is_empty() {
            return Ok(());
        }
        self.wait_until_idle();
        let total = frames.len();
        for (sent, frame) in frames.iter().enumerate() {
            self.idle = false;
            if let Err(source) = self.transport.send(frame) {
                // The next attempt must not disturb what did arrive.
                self.wait_until_idle();
                return Err(Error::Interrupted {
                    sent,
                    total,
                    source,
                });
            }
            self.transport.pause(frame.wait());
            self.idle = frame.wait() >= FULL_WAIT;
            progress(sent + 1, total);
        }
        Ok(())
    }

    pub fn into_transport(self) -> T {
        self.transport
    }
}

//! An open hidraw node.

use std::{
    fs::{File, OpenOptions},
    io::{self, Read},
    os::fd::AsRawFd,
    time::Duration,
};

use crate::Node;

const IOC_WRITE: libc::c_ulong = 1;
const IOC_READ: libc::c_ulong = 2;

/// `_IOC` from `asm-generic/ioctl.h` with the hidraw type `'H'`.
const fn hid_ioctl(direction: libc::c_ulong, number: libc::c_ulong, size: usize) -> libc::c_ulong {
    direction << 30 | (size as libc::c_ulong) << 16 | (b'H' as libc::c_ulong) << 8 | number
}

const fn get_raw_info() -> libc::c_ulong {
    hid_ioctl(IOC_READ, 0x03, size_of::<RawInfo>())
}

const fn set_feature(length: usize) -> libc::c_ulong {
    hid_ioctl(IOC_READ | IOC_WRITE, 0x06, length)
}

const fn get_feature(length: usize) -> libc::c_ulong {
    hid_ioctl(IOC_READ | IOC_WRITE, 0x07, length)
}

/// The length has to fit into 14 bits of the request number.
fn check_length(length: usize) -> io::Result<()> {
    if length == 0 || length >= 1 << 14 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "invalid report length",
        ));
    }
    Ok(())
}

#[repr(C)]
#[derive(Default)]
struct RawInfo {
    bus: u32,
    vendor: i16,
    product: i16,
}

#[derive(Debug)]
pub struct HidDevice {
    file: File,
}

impl HidDevice {
    pub fn open(node: &Node) -> io::Result<Self> {
        let file = OpenOptions::new().read(true).write(true).open(&node.path)?;
        let device = Self { file };
        // Node numbers are reused: make sure this is still the scanned device.
        if device.ids()? != (node.vendor_id, node.product_id) {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the device changed, scan again",
            ));
        }
        Ok(device)
    }

    fn ids(&self) -> io::Result<(u16, u16)> {
        let mut info = RawInfo::default();
        let request = get_raw_info();
        // SAFETY: HIDIOCGRAWINFO fills one hidraw_devinfo, which RawInfo mirrors.
        let result = unsafe { libc::ioctl(self.file.as_raw_fd(), request as _, &mut info) };
        if result < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok((info.vendor as u16, info.product as u16))
    }

    /// Sends a feature report; the first byte is the report ID.
    pub fn set_feature(&mut self, report: &[u8]) -> io::Result<()> {
        check_length(report.len())?;
        let request = set_feature(report.len());
        // SAFETY: HIDIOCSFEATURE(len) only reads len bytes from the buffer.
        let sent = unsafe { libc::ioctl(self.file.as_raw_fd(), request as _, report.as_ptr()) };
        match usize::try_from(sent) {
            Err(_) => Err(io::Error::last_os_error()),
            Ok(count) if count != report.len() => Err(io::Error::new(
                io::ErrorKind::WriteZero,
                format!("only {count} of {} bytes were accepted", report.len()),
            )),
            Ok(_) => Ok(()),
        }
    }

    /// Asks for a feature report of `length` bytes including the report ID. The
    /// result is shorter if the device sends less.
    pub fn get_feature(&mut self, report_id: u8, length: usize) -> io::Result<Vec<u8>> {
        check_length(length)?;
        let mut buffer = vec![0; length];
        buffer[0] = report_id;
        let request = get_feature(length);
        // SAFETY: HIDIOCGFEATURE(len) reads the first byte of the buffer and writes
        // at most len bytes to it.
        let received =
            unsafe { libc::ioctl(self.file.as_raw_fd(), request as _, buffer.as_mut_ptr()) };
        let received = usize::try_from(received).map_err(|_| io::Error::last_os_error())?;
        buffer.truncate(received);
        Ok(buffer)
    }

    /// Waits for an input report. `None` after the timeout.
    pub fn read_input(&mut self, timeout: Duration) -> io::Result<Option<Vec<u8>>> {
        let mut poll = libc::pollfd {
            fd: self.file.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let millis = timeout.as_millis().try_into().unwrap_or(libc::c_int::MAX);
        // SAFETY: one valid pollfd is passed with a count of one.
        match unsafe { libc::poll(&mut poll, 1, millis) } {
            0 => return Ok(None),
            n if n < 0 => return Err(io::Error::last_os_error()),
            _ => {}
        }
        let mut buffer = [0; 4096];
        let length = self.file.read(&mut buffer)?;
        Ok(Some(buffer[..length].to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_numbers_match_the_kernel_header() {
        // Values of HIDIOCGRAWINFO, HIDIOCSFEATURE(256) and HIDIOCGFEATURE(256).
        assert_eq!(get_raw_info(), 0x8008_4803);
        assert_eq!(set_feature(256), 0xC100_4806);
        assert_eq!(get_feature(256), 0xC100_4807);
    }

    #[test]
    fn a_file_that_is_no_hid_device_gives_an_error() {
        let file = File::open("/dev/null").unwrap();
        let mut device = HidDevice { file };
        let error = device.get_feature(7, 256).unwrap_err();
        assert_eq!(error.raw_os_error(), Some(libc::ENOTTY));
        assert!(device.set_feature(&[7; 256]).is_err());
    }

    #[test]
    fn impossible_lengths_are_refused() {
        let file = File::open("/dev/null").unwrap();
        let mut device = HidDevice { file };
        for length in [0, 1 << 14] {
            let error = device.get_feature(7, length).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        }
    }
}

//! All devices of the vendor by USB id, from `docs/protocol/devices.json`.

use std::sync::LazyLock;

use serde::Deserialize;

/// Vendor ids whose devices belong into a report even if they are not known.
/// The other ids in the list are shared by many brands.
const VENDORS: [u16; 1] = [gmmk_proto::model::VENDOR_ID];

#[derive(Deserialize)]
struct List {
    devices: Vec<Device>,
    app_only_devices: Vec<Device>,
}

#[derive(Deserialize)]
struct Device {
    name: String,
    connections: Vec<Connection>,
    /// Missing or null for some devices.
    app_connections: Option<Vec<Connection>>,
}

#[derive(Deserialize)]
struct Connection {
    #[serde(rename = "type")]
    kind: String,
    vid: String,
    pid: String,
}

/// What an id stands for. Some ids are used by several products.
pub struct Known {
    ids: (u16, u16),
    pub name: &'static str,
    /// `usb`, `receiver`, `bluetooth` or `bootloader`.
    pub kind: &'static str,
}

static KNOWN: LazyLock<Vec<Known>> = LazyLock::new(|| {
    static LIST: LazyLock<List> = LazyLock::new(|| {
        let text = include_str!("../../../../docs/protocol/devices.json");
        serde_json::from_str(text).expect("the bundled device list is valid")
    });
    let mut known: Vec<Known> = Vec::new();
    for device in LIST.devices.iter().chain(&LIST.app_only_devices) {
        let app = device.app_connections.iter().flatten();
        for link in device.connections.iter().chain(app) {
            let entry = Known {
                ids: (id(&link.vid), id(&link.pid)),
                name: &device.name,
                kind: &link.kind,
            };
            let same = |k: &Known| (k.ids, k.name, k.kind) == (entry.ids, entry.name, entry.kind);
            if !known.iter().any(same) {
                known.push(entry);
            }
        }
    }
    known
});

fn id(text: &str) -> u16 {
    let digits = text.trim_start_matches("0x");
    u16::from_str_radix(digits, 16).expect("the bundled device list has valid ids")
}

pub fn find(vendor_id: u16, product_id: u16) -> Vec<&'static Known> {
    let ids = (vendor_id, product_id);
    KNOWN.iter().filter(|known| known.ids == ids).collect()
}

pub fn is_relevant(vendor_id: u16, product_id: u16) -> bool {
    VENDORS.contains(&vendor_id) || !find(vendor_id, product_id).is_empty()
}

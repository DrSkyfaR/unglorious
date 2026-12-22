//! A file with everything a keyboard tells about itself.
//!
//! The raw answers are the backup. The parsed part is for people and may be
//! incomplete; a later restore must not depend on it.

use std::{
    fs::{self, OpenOptions},
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

use gmmk_proto::{Answer, Layout, Query, Slot, state::macro_events};
use hidraw_io::Node;
use serde_json::{Value, json};

use crate::{Error, Snapshot};

/// Raise this when the meaning of a field changes.
pub const FORMAT_VERSION: u32 = 1;

const NOT_INCLUDED: &str = "colour and speed of the effects: the keyboard does not return them";

pub fn document(snapshot: &Snapshot, node: &Node, layout: Layout) -> Value {
    let slots: Vec<Value> = Slot::all()
        .map(|slot| slot_document(snapshot, slot, layout))
        .collect();
    json!({
        "format": "unglorious-backup",
        "version": FORMAT_VERSION,
        "program": env!("CARGO_PKG_VERSION"),
        "keyboard": {
            "name": node.name,
            "vendor_id": format!("{:04x}", node.vendor_id),
            "product_id": format!("{:04x}", node.product_id),
            "firmware": node.version.map(|version| format!("{version:04x}")),
        },
        "not_included": NOT_INCLUDED,
        "raw": snapshot.answers().iter().map(raw).collect::<Vec<_>>(),
        "parsed": {
            "active": snapshot.active,
            "caps_indicator": snapshot.slots.caps_indicator,
            "slots": slots,
            "macros": macros(snapshot),
        },
    })
}

/// The request as numbers and all 256 bytes that came back.
fn raw(answer: &Answer) -> Value {
    let bytes = answer.as_bytes();
    let page = match answer.query() {
        Query::KeyLights(_, page) => Some(page as u8),
        _ => None,
    };
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    json!({
        "command": format!("{:02x}", bytes[1]),
        "address": [bytes[2], bytes[3]],
        "page": page,
        "answer": hex,
    })
}

fn slot_document(snapshot: &Snapshot, slot: Slot, layout: Layout) -> Value {
    let modes = snapshot.macro_modes(slot);
    let keys = snapshot.keymap(slot).map(|keymap| {
        let changes = keymap.changes(layout).into_iter();
        let key = |(key, action): (&gmmk_proto::Key, _)| {
            let mode = modes.as_ref().and_then(|modes| modes.get(key.index));
            json!({ "key": key.name, "action": action, "macro_mode": mode })
        };
        changes.map(key).collect::<Vec<_>>()
    });
    let lights = snapshot.key_lights(slot).map(|lights| {
        let light = |(led, state)| json!({ "led": led, "light": state });
        lights.into_iter().map(light).collect::<Vec<_>>()
    });
    json!({
        "slot": slot,
        "properties": snapshot.slots.get(slot),
        "changed_keys": keys,
        "key_colours": lights,
    })
}

/// Macros that were written at some time, whether a key uses them or not.
fn macros(snapshot: &Snapshot) -> Vec<Value> {
    let written = snapshot.answers().iter().filter_map(|answer| {
        let Query::MacroData(id) = answer.query() else {
            return None;
        };
        let events = macro_events(answer).ok()??;
        (!events.is_empty()).then(|| json!({ "id": id, "events": events }))
    });
    written.collect()
}

/// Fails early, before the keyboard is read for some seconds.
pub fn check_free(path: &Path) -> Result<(), Error> {
    if fs::symlink_metadata(path).is_ok() {
        return Err(exists(path));
    }
    Ok(())
}

/// Never replaces a file. Only the user can read it: macros can hold passwords.
pub fn save(document: &Value, path: &Path) -> Result<(), Error> {
    let storage = |source: io::Error| match source.kind() {
        io::ErrorKind::AlreadyExists => exists(path),
        _ => Error::Storage {
            path: path.to_owned(),
            source,
        },
    };
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)
        .map_err(storage)?;
    let text = format!("{document:#}\n");
    let written = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all());
    written.map_err(|source| {
        // Half a backup is worse than none.
        let _ = fs::remove_file(path);
        storage(source)
    })
}

fn exists(path: &Path) -> Error {
    Error::Unknown(format!(
        "{} already exists. A backup never replaces a file, choose another name.",
        path.display()
    ))
}

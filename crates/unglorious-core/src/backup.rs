//! A file with everything a keyboard tells about itself.
//!
//! The raw answers are the backup. The parsed part is for people and may be
//! incomplete; [`Saved`] does not look at it.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

use gmmk_proto::{
    Answer, Layout, Query, REPORT_LEN, ReadRequest, Reply, Slot,
    state::{ActiveState, SlotTable, macro_events},
};
use hidraw_io::Node;
use serde_json::{Value, json};

use crate::{Error, Scope, Settings, Snapshot, remember};

/// Raise this when the meaning of a field changes.
pub const FORMAT_VERSION: u32 = 1;

const FORMAT: &str = "unglorious-backup";
/// Several times the size of a real one.
const MAX_FILE: u64 = 4 << 20;

const NOT_INCLUDED: &str = "colour and speed of the effects: the keyboard does not return them";

pub fn document(snapshot: &Snapshot, node: &Node, layout: Layout) -> Value {
    let slots: Vec<Value> = Slot::all()
        .map(|slot| slot_document(snapshot, slot, layout))
        .collect();
    json!({
        "format": FORMAT,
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

/// A backup that was read from a file and checked. Not a [`Snapshot`], because
/// that would say that the keyboard has these values now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saved {
    pub vendor_id: u16,
    pub product_id: u16,
    pub firmware: Option<u16>,
    pub(crate) snapshot: Snapshot,
}

impl Saved {
    pub fn load(path: &Path) -> Result<Self, Error> {
        let storage = |source| Error::Storage {
            path: path.to_owned(),
            source,
        };
        let mut text = Vec::new();
        let file = File::open(path).map_err(storage)?;
        file.take(MAX_FILE + 1)
            .read_to_end(&mut text)
            .map_err(storage)?;
        let document = if text.len() as u64 > MAX_FILE {
            Err("it is too large for a backup".into())
        } else {
            serde_json::from_slice(&text).map_err(|error| format!("it is damaged ({error})"))
        };
        document
            .and_then(|document| Self::parse(&document))
            .map_err(|reason| {
                Error::Unknown(format!("{} cannot be used: {reason}.", path.display()))
            })
    }

    /// Everything has to be there and in order, as [`document`] writes it.
    pub fn parse(document: &Value) -> Result<Self, String> {
        if document["format"] != FORMAT {
            return Err("it is not a backup of this program".into());
        }
        if document["version"] != FORMAT_VERSION {
            return Err(format!(
                "it has format {}, but this version knows only format {FORMAT_VERSION}",
                document["version"]
            ));
        }
        let number = |name: &str| {
            let digits = document["keyboard"][name].as_str()?;
            let valid = digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_hexdigit());
            valid.then(|| u16::from_str_radix(digits, 16).ok())?
        };
        let ids = number("vendor_id").zip(number("product_id"));
        let (vendor_id, product_id) = ids.ok_or("it does not say which keyboard it is from")?;

        let raw = document["raw"].as_array().map_or(&[][..], Vec::as_slice);
        let queries = Scope::Backup.queries();
        if raw.len() != queries.len() {
            let (found, all) = (raw.len(), queries.len());
            return Err(format!("it has {found} of {all} answers"));
        }
        let answers = queries.into_iter().zip(raw).zip(1..);
        let answers = answers
            .map(|((query, entry), number)| {
                answer(query, entry).ok_or_else(|| format!("answer {number} is damaged"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let wrong = |error| format!("its first answers make no sense ({error})");
        let active = ActiveState::parse(&answers[0]).map_err(wrong)?;
        let slots = SlotTable::parse(&answers[1]).map_err(wrong)?;
        let snapshot = Snapshot::new(active, slots, answers);
        let contradictions = snapshot.contradictions();
        if !contradictions.is_empty() {
            return Err(format!(
                "its answers contradict each other ({})",
                contradictions.join(", ")
            ));
        }
        Ok(Self {
            vendor_id,
            product_id,
            firmware: number("firmware"),
            snapshot,
        })
    }

    /// The settings as they are once everything is written back.
    pub fn remember(&self, settings: &mut Settings, layout: Layout) {
        remember(settings, &self.snapshot, layout);
    }
}

/// Back from the form of [`raw`]. `None` unless it answers this query.
fn answer(query: Query, entry: &Value) -> Option<Answer> {
    if let Query::KeyLights(_, page) = query
        && entry["page"] != page as u8
    {
        return None;
    }
    let hex = entry["answer"].as_str()?.as_bytes();
    let digit = |byte: u8| char::from(byte).to_digit(16);
    let bytes = hex
        .chunks(2)
        .map(|pair| match pair {
            [high, low] => u8::try_from(digit(*high)? << 4 | digit(*low)?).ok(),
            _ => None,
        })
        .collect::<Option<Vec<u8>>>()?;
    if bytes.len() != REPORT_LEN {
        return None;
    }
    match ReadRequest::new(query).check(&bytes) {
        Reply::Complete(answer) => Some(answer),
        Reply::NotReady | Reply::Short => None,
    }
}

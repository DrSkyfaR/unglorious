//! One profile as a file of our own, for sharing and for safekeeping.
//!
//! Keys have names in it, so a profile fits both ANSI and ISO boards. The file
//! comes from strangers: everything in it is checked before anything changes.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    io::{self, Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

use gmmk_proto::{
    Action, Effect, Invalid, KeyLight, Keymap, Latency, Layout, Level, Macro, Rgb, Slot, Zones,
    layout::side_lights,
};
use serde::{Deserialize, Serialize};

use crate::{
    draft::Wanted,
    editor::{Editor, check_name},
    value::{Part, Target, Value},
};

const FORMAT: &str = "unglorious-profile";
/// Raise this when the meaning of a field changes.
pub const FORMAT_VERSION: u32 = 1;
/// A full profile has about 60 KiB.
const MAX_SIZE: u64 = 1 << 20;
/// Name of a side light in the file, with a number from 1.
const SIDE: &str = "Side";

#[derive(Debug)]
pub enum ExchangeError {
    File(io::Error),
    /// Some other file, or a damaged one.
    NotAProfile(String),
    /// Made by a newer version of this program.
    TooNew(u32),
    Invalid(Invalid),
}

impl fmt::Display for ExchangeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::NotAProfile(reason) => write!(f, "This is not a profile file: {reason}."),
            Self::TooNew(version) => write!(
                f,
                "This file has format {version}. This version of the program reads up to \
                 format {FORMAT_VERSION}."
            ),
            Self::Invalid(error) => write!(f, "The profile cannot be used: {error}."),
        }
    }
}

impl std::error::Error for ExchangeError {}

impl From<Invalid> for ExchangeError {
    fn from(error: Invalid) -> Self {
        Self::Invalid(error)
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: String,
    version: u32,
    /// Version of the program that wrote the file.
    #[serde(default)]
    program: String,
    #[serde(default)]
    name: String,
    layers: BTreeMap<u8, Layer>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    macros: Vec<Macro>,
}

/// A missing value was unknown and changes nothing.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Layer {
    #[serde(skip_serializing_if = "Option::is_none")]
    effect: Option<Effect>,
    /// Percent.
    #[serde(skip_serializing_if = "Option::is_none")]
    brightness: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    speed: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    colour: Option<Rgb>,
    #[serde(skip_serializing_if = "Option::is_none")]
    multicolour: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    win_lock: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    key_colours_shown: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    key_brightness: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    zones: Option<Zones>,
    #[serde(skip_serializing_if = "Option::is_none")]
    latency: Option<Latency>,
    /// All lights with a colour; the others have none.
    #[serde(skip_serializing_if = "Option::is_none")]
    key_colours: Option<BTreeMap<String, KeyLight>>,
    /// All keys with another function; the others keep the factory one.
    #[serde(skip_serializing_if = "Option::is_none")]
    keys: Option<BTreeMap<String, Action>>,
}

/// What an import left out, because this keyboard does not have it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Imported {
    /// Names of keys and lights.
    pub missing_keys: Vec<String>,
    /// The firmware does not let us set the input latency.
    pub latency: bool,
    /// The firmware always lights all zones.
    pub zones: bool,
}

pub(crate) fn export(editor: &Editor, profile: u8) -> Result<String, Invalid> {
    let wanted = editor.wanted();
    let mut layers = BTreeMap::new();
    let mut used = BTreeSet::new();
    for layer in 1..=Slot::COUNT {
        let content = export_layer(&wanted, Slot::new(profile, layer)?);
        for action in content.keys.iter().flat_map(BTreeMap::values) {
            if let Action::Macro(id) = action {
                used.insert(*id);
            }
        }
        layers.insert(layer, content);
    }
    let document = Document {
        format: FORMAT.into(),
        version: FORMAT_VERSION,
        program: env!("CARGO_PKG_VERSION").into(),
        name: editor.profile_name(profile),
        layers,
        macros: used
            .into_iter()
            .filter_map(|id| editor.find_macro(id))
            .collect(),
    };
    let text = serde_json::to_string_pretty(&document);
    Ok(text.expect("a profile can always be written as JSON") + "\n")
}

fn export_layer(wanted: &Wanted<'_>, slot: Slot) -> Layer {
    let get = |part| wanted.get(Target::Slot(slot, part));
    let percent = |part| get(part).and_then(Value::level).map(Level::percent);
    let switch = |part| get(part).and_then(Value::switch);
    let mut key_colours = Some(BTreeMap::new());
    for led in wanted.board.leds() {
        match (wanted.light(slot, led), &mut key_colours) {
            (Some(Some(light)), Some(lights)) => {
                lights.insert(light_name(wanted.board.layout(), led), light);
            }
            (Some(None), _) => {}
            // Half a map would erase the rest on import.
            _ => key_colours = None,
        }
    }
    let mut keys = Some(BTreeMap::new());
    for index in wanted.board.assignable() {
        match (get(Part::Key(index)).and_then(Value::action), &mut keys) {
            (Some(Some(action)), Some(keys)) => {
                let key = wanted.board.layout().key_at(index);
                keys.extend(key.map(|key| (key.name.clone(), action)));
            }
            (Some(None), _) => {}
            _ => keys = None,
        }
    }
    Layer {
        effect: wanted.effect(slot),
        brightness: percent(Part::Brightness),
        speed: wanted.speed(slot),
        colour: get(Part::Colour).and_then(Value::colour),
        multicolour: switch(Part::Multicolour),
        win_lock: switch(Part::WinLock),
        key_colours_shown: switch(Part::KeyColoursShown),
        key_brightness: percent(Part::KeyBrightness),
        zones: get(Part::Zones).and_then(Value::zones),
        latency: get(Part::Latency).and_then(Value::latency),
        key_colours,
        keys,
    }
}

fn light_name(layout: Layout, led: u8) -> String {
    if let Some(position) = side_lights().iter().position(|side| *side == led) {
        return format!("{SIDE}{}", position + 1);
    }
    let key = layout.keys().iter().find(|key| key.led_index == Some(led));
    key.map_or_else(|| led.to_string(), |key| key.name.clone())
}

/// Position names only: short names could mean two keys at once.
fn find_key(layout: Layout, name: &str) -> Option<&'static gmmk_proto::Key> {
    layout.keys().iter().find(|key| key.name == name)
}

fn find_light(layout: Layout, name: &str) -> Option<u8> {
    let number = name
        .strip_prefix(SIDE)
        .and_then(|n| n.parse::<usize>().ok());
    match number {
        Some(number) => side_lights().get(number.checked_sub(1)?).copied(),
        None => find_key(layout, name)?.led_index,
    }
}

/// Checks everything first, then changes the profile in one undo step.
pub(crate) fn import(
    editor: &mut Editor,
    profile: u8,
    text: &str,
) -> Result<Imported, ExchangeError> {
    let document = parse(text)?;
    Slot::new(profile, 1)?;
    let mut changes = vec![(
        Target::ProfileName(profile),
        Value::Name(check_name(&document.name)?),
    )];
    let mut result = Imported::default();
    let (macros, created) = import_macros(editor, &document, &mut changes)?;
    for (number, layer) in document.layers {
        let slot = Slot::new(profile, number)?;
        import_layer(editor, slot, layer, &macros, &mut changes, &mut result)?;
    }
    result.missing_keys.sort_unstable();
    result.missing_keys.dedup();
    editor.change_all(changes);
    for id in created {
        editor.created_macro(id);
    }
    Ok(result)
}

fn parse(text: &str) -> Result<Document, ExchangeError> {
    #[derive(Deserialize)]
    struct Head {
        format: String,
        version: u32,
    }
    // The message can repeat any part of the file.
    let wrong = |error: serde_json::Error| {
        ExchangeError::NotAProfile(hidraw_io::clean(&error.to_string(), 200))
    };
    // A newer format can have fields we do not know, so its number comes first.
    let head: Head = serde_json::from_str(text).map_err(wrong)?;
    if head.format != FORMAT {
        let reason = format!("it is of the kind '{}'", hidraw_io::clean(&head.format, 40));
        return Err(ExchangeError::NotAProfile(reason));
    }
    match head.version {
        FORMAT_VERSION => serde_json::from_str(text).map_err(wrong),
        0 => Err(ExchangeError::NotAProfile("it has no version".into())),
        newer => Err(ExchangeError::TooNew(newer)),
    }
}

/// Finds a number for each macro, and lists the new ones. The numbers in the file may stand for other
/// macros here, which other profiles still use.
fn import_macros(
    editor: &Editor,
    document: &Document,
    changes: &mut Vec<(Target, Value)>,
) -> Result<(BTreeMap<u8, u8>, Vec<u8>), ExchangeError> {
    let mut numbers = BTreeMap::new();
    let mut taken = BTreeSet::new();
    let mut created = Vec::new();
    for new in &document.macros {
        // First, because the other check puts the name into its message.
        check_name(&new.name)?;
        new.check()?;
        let mut new = new.clone();
        // The keyboard has no shorter wait and would return this one.
        new.events
            .iter_mut()
            .for_each(|e| e.delay_ms = e.delay_ms.max(1));
        let old = new.id;
        let id = editor.macro_number(Some(old), |id, present| {
            let is_same = |m: &Macro| (m.repeat, &m.events) == (new.repeat, &new.events);
            !taken.contains(&id) && present.is_none_or(is_same)
        })?;
        taken.insert(id);
        if numbers.insert(old, id).is_some() {
            return Err(Invalid(format!("macro {old} is there twice")).into());
        }
        if editor.find_macro(id).is_none() {
            new.id = id;
            created.push(id);
            changes.push((Target::Macro(id), Value::Macro(Some(new))));
        }
    }
    Ok((numbers, created))
}

fn import_layer(
    editor: &Editor,
    slot: Slot,
    layer: Layer,
    macros: &BTreeMap<u8, u8>,
    changes: &mut Vec<(Target, Value)>,
    result: &mut Imported,
) -> Result<(), ExchangeError> {
    let board = editor.board();
    let layout = board.layout();
    let mut set = |part, value: Option<Value>| {
        changes.extend(value.map(|value| (Target::Slot(slot, part), value)));
    };
    let percent = |value: Option<u8>| match value {
        Some(value) if value > 100 => Err(Invalid(format!("{value} % is too much"))),
        value => Ok(value),
    };
    let level = |value| {
        let value = percent(value)?;
        Ok::<_, Invalid>(value.map(|value| Value::Level(Level::from_percent(value))))
    };
    set(Part::Effect, layer.effect.map(Value::Effect));
    set(Part::Brightness, level(layer.brightness)?);
    set(Part::Speed, percent(layer.speed)?.map(Value::Speed));
    set(Part::Colour, layer.colour.map(Value::Colour));
    set(Part::Multicolour, layer.multicolour.map(Value::Switch));
    set(Part::WinLock, layer.win_lock.map(Value::Switch));
    set(
        Part::KeyColoursShown,
        layer.key_colours_shown.map(Value::Switch),
    );
    set(Part::KeyBrightness, level(layer.key_brightness)?);
    // Only a value that differs is worth telling.
    if board.takes_zones() {
        set(Part::Zones, layer.zones.map(Value::Zones));
    } else {
        result.zones |= layer.zones.is_some_and(|zones| zones != Zones::All);
    }
    if board.takes_latency() {
        set(Part::Latency, layer.latency.map(Value::Latency));
    } else {
        result.latency |= layer.latency.is_some();
    }

    let other = match layout {
        Layout::Ansi => Layout::Iso,
        Layout::Iso => Layout::Ansi,
    };
    let unknown = |name: &str| {
        let name = hidraw_io::clean(name, 40);
        Invalid(format!("there is no key named '{name}'"))
    };
    if let Some(colours) = layer.key_colours {
        let mut lights = BTreeMap::new();
        for (name, light) in colours {
            percent(Some(light.brightness))?;
            match find_light(layout, &name) {
                Some(led) => drop(lights.insert(led, light)),
                None if find_light(other, &name).is_some() => result.missing_keys.push(name),
                None => return Err(unknown(&name).into()),
            }
        }
        for led in board.leds() {
            set(
                Part::Light(led),
                Some(Value::Light(lights.get(&led).copied())),
            );
        }
    }
    if let Some(keys) = layer.keys {
        let mut actions = BTreeMap::new();
        for (name, action) in keys {
            let action = match action {
                Action::Macro(id) => {
                    macros.get(&id).copied().map(Action::Macro).ok_or_else(|| {
                        Invalid(format!("macro {id} is used, but it is not in the file"))
                    })?
                }
                other => other,
            };
            let Some(key) = find_key(layout, &name) else {
                if find_key(other, &name).is_none() {
                    return Err(unknown(&name).into());
                }
                result.missing_keys.push(name);
                continue;
            };
            Keymap::factory(layout).assign(key, action, board.firmware())?;
            if key.factory_action() != Some(action) {
                actions.insert(key.index, action);
            }
        }
        for index in board.assignable() {
            let action = actions.get(&index).copied();
            set(Part::Key(index), Some(Value::Action(action)));
        }
    }
    Ok(())
}

/// Replaces an existing file in one step: the user has chosen the name in a
/// dialog that asks. Private, because macros can hold passwords.
pub(crate) fn save(text: &str, path: &Path) -> io::Result<()> {
    let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
    if fs::symlink_metadata(path).is_ok_and(|found| !found.is_file()) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "this is not a regular file",
        ));
    }
    let mut temporary = name.to_owned();
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = path.with_file_name(temporary);
    let write = || {
        let mut options = fs::OpenOptions::new();
        let mut file = options
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    };
    let result = write();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub(crate) fn load(path: &Path) -> Result<String, ExchangeError> {
    let too_large = || ExchangeError::NotAProfile("it is too large".into());
    let read = || {
        // A pipe or a device could block or never end.
        if !fs::metadata(path)?.is_file() {
            return Err(io::Error::other("this is not a regular file"));
        }
        let mut bytes = Vec::new();
        fs::File::open(path)?
            .take(MAX_SIZE + 1)
            .read_to_end(&mut bytes)?;
        Ok(bytes)
    };
    let bytes = read().map_err(ExchangeError::File)?;
    if bytes.len() as u64 > MAX_SIZE {
        return Err(too_large());
    }
    String::from_utf8(bytes).map_err(|_| ExchangeError::NotAProfile("it is not a text".into()))
}

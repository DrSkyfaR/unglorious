//! The state of the app as plain values for QML. Texts are for people and stay
//! English here; QML translates them.

use gmmk_proto::{
    Action, Firmware, Key, Layout, MacroEvent, RepeatMode, Slot, Zones, layout::side_lights,
    lighting::ColourChoice, macros::MAX_EVENTS, usage,
};
use unglorious_app::{
    App, Assumed, Change, Connected, Editor, Failure, Need, Part, Phase, ReadBack, Source, State,
    Target,
    catalog::{self, Letters},
    device::UnsupportedReason,
    preferences::Preferences,
};

use crate::{
    args::{Args, Page},
    variant::{List, Map, ToVariant, list, map},
};

pub fn options(args: &Args) -> Map {
    let page = match args.page {
        Page::Lighting => "lighting",
        Page::SingleKeys => "single-keys",
        Page::Keys => "keys",
        Page::Macros => "macros",
        Page::Device => "device",
        Page::Report => "report",
        Page::Settings => "settings",
    };
    let file = args.screenshot.as_ref();
    map! {
        "demo" => args.demo.is_some(),
        "page" => page,
        "screenshot" => file.map(|file| file.to_string_lossy().into_owned()),
        "width" => args.size.map(|size| size.0),
        "height" => args.size.map(|size| size.1),
        "version" => env!("CARGO_PKG_VERSION"),
        "reports" => unglorious_core::report::ADDRESS,
    }
}

/// The names of the file are good names for QML too.
pub fn preferences(chosen: &Preferences) -> Map {
    let mut map = Map::default();
    let value = serde_json::to_value(chosen).unwrap_or_default();
    for (name, value) in value.as_object().into_iter().flatten() {
        let value = value.as_str().to_variant();
        map.insert(cxx_qt_lib::QString::from(name), value);
    }
    map
}

pub fn failed_start(reason: &str) -> Map {
    let failure = map! { "kind" => "other", "reason" => reason };
    let state = if reason.is_empty() {
        "searching"
    } else {
        "failed"
    };
    map! {
        "state" => state,
        "failure" => (!reason.is_empty()).then_some(failure),
        "progress" => 0.0,
        "choices" => List::default(),
        "canWrite" => false,
        "writing" => false,
        "unsaved" => false,
    }
}

pub fn status(app: &App) -> Map {
    let status = app.status();
    let (mut progress, mut phase) = (0.0, "");
    let mut unsupported = None;
    let state = match &status.state {
        State::Searching => "searching",
        State::NoDevice => "no-device",
        State::Unsupported(device) => {
            unsupported = Some(device);
            match device.reason {
                UnsupportedReason::UnknownModel => "unknown-model",
                UnsupportedReason::OtherFirmware => "other-firmware",
            }
        }
        State::NoPermission => "no-permission",
        State::Bootloader => "bootloader",
        State::Twins => "twins",
        State::Ready => "ready",
        State::Failed(_) => "failed",
        State::Reading(now) | State::Writing(now) => {
            progress = now.fraction();
            phase = match now.phase {
                Phase::Reading => "reading",
                Phase::Checking => "checking",
                Phase::Writing => "writing",
                Phase::Verifying => "verifying",
            };
            if now.phase == Phase::Reading {
                "reading"
            } else {
                "writing"
            }
        }
    };
    let keyboard = match (&status.keyboard, unsupported) {
        (Some(keyboard), _) => Some(connected(keyboard)),
        (None, Some(device)) => Some(map! {
            "name" => device.name.as_str(),
            "id" => format!("{:04X}:{:04X}", device.vendor_id, device.product_id),
            "firmware" => device.version.map(|v| format!("{v:04x}")),
            "port" => "",
        }),
        (None, None) => None,
    };
    let read_back = match &status.read_back {
        ReadBack::NotTried => "not-tried",
        ReadBack::Works => "works",
        ReadBack::Missing(_) => "missing",
        ReadBack::Contradictory(_) => "contradictory",
    };
    map! {
        "state" => state,
        "phase" => phase,
        "progress" => progress,
        "keyboard" => keyboard,
        "choices" => list(status.choices.iter().map(connected)),
        "readBack" => read_back,
        "failure" => app.failure().map(failure),
        "canWrite" => app.can_write(),
        "writing" => app.is_writing(),
        "unsaved" => app.has_unsaved(),
    }
}

fn connected(keyboard: &Connected) -> Map {
    map! {
        "name" => keyboard.name.as_str(),
        "id" => format!("{:04X}:{:04X}", keyboard.vendor_id, keyboard.product_id),
        "firmware" => keyboard.version.map(|v| format!("{v:04x}")),
        "port" => keyboard.port.as_str(),
    }
}

pub fn failure(failure: &Failure) -> Map {
    let (kind, reason) = match failure {
        Failure::Busy => ("busy", String::new()),
        Failure::Blocked(_) => ("blocked", String::new()),
        Failure::Read(reason) => ("read", reason.clone()),
        Failure::Interrupted { reason, .. } => ("interrupted", reason.clone()),
        Failure::Exchanged => ("exchanged", String::new()),
        Failure::NotStored(targets) => ("not-stored", targets.len().to_string()),
        Failure::File { path, reason } => ("file", format!("{}: {reason}", path.display())),
        Failure::NotSaved { path, reason } => {
            ("not-saved", format!("{}: {reason}", path.display()))
        }
        Failure::Other(reason) => ("other", reason.clone()),
    };
    map! { "kind" => kind, "reason" => reason }
}

/// Which keys there are. Without a keyboard QML decides by the chosen legends.
pub fn board(editor: Option<&Editor>) -> Map {
    let layout = editor.map(|editor| editor.board().layout());
    let keys = |layout: Layout| {
        list(layout.keys().iter().map(|key| {
            map! {
                "index" => key.index,
                "id" => key_id(key),
                "led" => key.led_index,
                "assignable" => !key.is_fn(),
                "factory" => key.factory_action().map(describe_action),
            }
        }))
    };
    let name = |layout| match layout {
        Layout::Ansi => "ansi",
        Layout::Iso => "iso",
    };
    map! {
        "layout" => layout.map_or("", name),
        "iso" => keys(Layout::Iso),
        "ansi" => keys(Layout::Ansi),
        "sides" => list(side_lights().iter().copied()),
        "groups" => list(catalog::KeyGroup::ALL.iter().map(|group| group.name())),
    }
}

/// The same names as in actions, so that one table of legends is enough.
fn key_id(key: &Key) -> String {
    let id = key.hid_usage.and_then(|usage| {
        let modifier = usage::modifier_name(usage).map(str::to_owned);
        modifier.or_else(|| usage::key_name(usage))
    });
    // The knob and Fn have no usage.
    id.unwrap_or_else(|| key.name.to_ascii_lowercase())
}

fn source(source: Source) -> &'static str {
    match source {
        Source::Keyboard => "keyboard",
        Source::File => "file",
        Source::Unknown => "unknown",
        Source::Edited => "edited",
    }
}

pub fn slot(editor: &Editor) -> Map {
    let effect = editor.effect();
    let zones = editor.zones().value.map(|zones| match zones {
        Zones::All => "all",
        Zones::KeysOnly => "keys-only",
        Zones::SidesOnly => "sides-only",
    });
    let names = (1..=Slot::COUNT).map(|profile| editor.profile_name(profile));
    let lights = editor.lights().into_iter().map(|(led, light)| {
        let percent = |c: u8| u32::from(c) * u32::from(light.brightness.min(100)) / 100;
        let c = light.colour;
        let (r, g, b) = (percent(c.0), percent(c.1), percent(c.2));
        map! {
            "led" => led,
            "colour" => format!("#{r:02X}{g:02X}{b:02X}"),
            "breathing" => light.breathing,
        }
    });
    let actions = editor.actions().into_iter().map(|(index, action)| {
        let mut entry = describe_action(action);
        entry.insert("index".into(), index.to_variant());
        entry
    });
    let active = editor.active();
    map! {
        "profile" => editor.view().profile(),
        "layer" => editor.view().layer(),
        "activeProfile" => active.map(Slot::profile),
        "activeLayer" => active.map(Slot::layer),
        "names" => list(names),
        "effect" => effect.value.map(|effect| effect.slug()),
        "effectSource" => source(effect.source),
        "colours" => editor.colour_choice().map(colours),
        "colour" => editor.colour().value.map(|colour| colour.to_string()),
        "multicolour" => editor.multicolour().value,
        "brightness" => editor.brightness().value,
        "speed" => editor.speed().value,
        "hasSpeed" => editor.has_speed(),
        "winLock" => editor.win_lock().value,
        "keyColoursShown" => editor.key_colours_shown().value,
        "capsIndicator" => editor.caps_indicator().value,
        "zones" => zones,
        "latency" => editor.latency().value.map(|latency| latency.millis()),
        "takesZones" => editor.board().takes_zones(),
        "takesLatency" => editor.board().takes_latency(),
        "keyBrightness" => editor.key_brightness().value,
        "knowsLights" => editor.knows_lights(),
        "lights" => list(lights),
        "knowsKeys" => editor.action(0).value.is_some(),
        "actions" => list(actions),
        "changes" => changes(editor),
        "dirty" => editor.has_changes(),
        "wouldSwitch" => editor.would_switch() && active.is_some(),
        "canUndo" => editor.can_undo(),
        "canRedo" => editor.can_redo(),
        "nameLength" => unglorious_app::NAME_LENGTH,
    }
}

fn colours(choice: ColourChoice) -> &'static str {
    match choice {
        ColourChoice::None => "none",
        ColourChoice::SingleOnly => "single",
        ColourChoice::SingleOrMulti => "both",
    }
}

/// One entry for each slot, and one without a slot for the whole keyboard.
fn changes(editor: &Editor) -> List {
    let changes = editor.changes();
    let item = |(id, count): (&str, usize)| map! { "id" => id, "count" => count };
    let mut entries: Vec<Map> = Vec::new();
    for slot in &changes.slots {
        let items = slot.changes.iter().map(change);
        entries.push(map! {
            "profile" => slot.slot.profile(),
            "layer" => slot.slot.layer(),
            "items" => list(items.map(item)),
        });
    }
    let mut common = Vec::new();
    if changes.caps_indicator {
        common.push(("caps-indicator", 1));
    }
    if changes.macros > 0 {
        common.push(("macros", changes.macros));
    }
    if !common.is_empty() {
        entries.push(map! { "profile" => 0, "items" => list(common.into_iter().map(item)) });
    }
    list(entries)
}

fn change(change: &Change) -> (&'static str, usize) {
    match change {
        Change::Effect => ("effect", 1),
        Change::Colour => ("colour", 1),
        Change::Brightness => ("brightness", 1),
        Change::Speed => ("speed", 1),
        Change::KeyColours(count) => ("key-colours", *count),
        Change::SideLights => ("side-lights", 1),
        Change::KeyBrightness => ("key-brightness", 1),
        Change::KeyColoursShown => ("key-colours-shown", 1),
        Change::Keys(count) => ("keys", *count),
        Change::WinLock => ("win-lock", 1),
        Change::Zones => ("zones", 1),
        Change::Latency => ("latency", 1),
        Change::CapsIndicator => ("caps-indicator", 1),
        Change::Incomplete => ("incomplete", 1),
    }
}

/// Values that were sent along although nobody knew the present ones.
pub fn assumed(assumed: &[Assumed]) -> List {
    let mut names: Vec<&str> = assumed
        .iter()
        .filter_map(|value| match value.target {
            Target::CapsIndicator => Some("caps-indicator"),
            Target::Slot(_, part) => match part {
                Part::Brightness => Some("brightness"),
                Part::Speed => Some("speed"),
                Part::WinLock => Some("win-lock"),
                Part::KeyColoursShown => Some("key-colours-shown"),
                Part::Zones => Some("zones"),
                Part::Latency => Some("latency"),
                _ => None,
            },
            _ => None,
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    list(names)
}

pub fn needs(editor: Option<&Editor>, needs: &[Need]) -> List {
    list(needs.iter().map(|need| {
        let kind = match need {
            Need::ReplaceKeys(_) => "replace-keys",
            Need::ReplaceKeyColours(_) => "replace-key-colours",
            Need::ChooseEffect(_) => "choose-effect",
            Need::ChooseColour(_) => "choose-colour",
        };
        map! {
            "kind" => kind,
            "canConfirm" => need.can_confirm(),
            "saved" => editor.is_some_and(|editor| editor.has_saved(*need)),
            "profile" => need.slot().profile(),
            "layer" => need.slot().layer(),
        }
    }))
}

/// Name parts of an action. `key` is the position name of an ordinary key, for
/// which QML shows the legend.
pub fn describe_action(action: Action) -> Map {
    let (held, base) = match action {
        Action::Combo { mask, usage } => (mask, Action::Key(usage)),
        other => (0, other),
    };
    let key = match base {
        Action::Key(usage) => usage::key_name(usage),
        Action::Modifier(usage) => usage::modifier_name(usage).map(str::to_owned),
        _ => None,
    };
    map! {
        "id" => action.to_string(),
        "held" => held,
        "name" => catalog::action_name(base, Letters::Qwerty),
        "key" => key.unwrap_or_default(),
        "macro" => match action { Action::Macro(id) => i32::from(id), _ => 0 },
    }
}

pub fn effects(editor: Option<&Editor>) -> List {
    let firmware = editor.map(|editor| editor.board().firmware());
    let firmware = firmware.unwrap_or_else(|| Firmware::new(0, None));
    list(catalog::effects(firmware).into_iter().map(|entry| {
        map! {
            "id" => entry.effect.slug(),
            "number" => entry.effect as u8,
            "name" => entry.name,
            "colours" => colours(entry.colours),
            "hasSpeed" => entry.has_speed,
        }
    }))
}

pub fn actions(letters: Letters) -> List {
    list(catalog::actions(letters).into_iter().map(|entry| {
        let mut map = describe_action(entry.action);
        // A shortcut has a name of its own.
        if entry.group == catalog::ActionGroup::Shortcuts {
            map.insert("title".into(), entry.name.to_variant());
        }
        map.insert("group".into(), entry.group.name().to_variant());
        map
    }))
}

pub fn macros(editor: &Editor) -> List {
    list(editor.macros().into_iter().map(|m| {
        let swaps = Editor::macro_swaps(&m);
        let events = m.events.iter().zip(swaps).map(|(event, swap)| {
            let mut entry = describe_action(played(event));
            entry.insert("pressed".into(), event.pressed.to_variant());
            entry.insert("delay".into(), event.delay_ms.to_variant());
            entry.insert("canSwap".into(), swap.to_variant());
            entry
        });
        let keys = editor.macro_keys(m.id).into_iter().map(|(slot, index)| {
            map! { "profile" => slot.profile(), "layer" => slot.layer(), "index" => index }
        });
        let repeat = match m.repeat {
            RepeatMode::Once => "once",
            RepeatMode::WhileHeld => "while-held",
            RepeatMode::Toggle => "toggle",
        };
        map! {
            "id" => m.id,
            "name" => m.name.as_str(),
            "repeat" => repeat,
            "length" => m.events.iter().map(|e| i32::from(e.delay_ms)).sum::<i32>(),
            "limit" => MAX_EVENTS,
            "keys" => list(keys),
            "events" => list(events),
        }
    }))
}

/// Macros number mouse buttons in their own way.
fn played(event: &MacroEvent) -> Action {
    match event.usage {
        0xB0..=0xB2 => Action::Mouse(event.usage - 0xB0 + 1),
        0xE0..=0xE7 => Action::Modifier(event.usage),
        usage => Action::Key(usage),
    }
}

/// Inverse of [`played`]. `None` for what a macro cannot play.
pub fn playable(action: Action) -> Option<u8> {
    match action {
        Action::Mouse(button @ 1..=3) => Some(0xB0 + button - 1),
        Action::Modifier(usage) => Some(usage),
        Action::Key(usage) if usage <= 0x67 => Some(usage),
        _ => None,
    }
}

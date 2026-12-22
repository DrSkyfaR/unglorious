//! Lists to choose from: effects, key functions and groups of keys. All texts are
//! English and meant to be translated by the interface.

use gmmk_proto::{
    Action, Effect, Firmware, Key, Layout, layout::side_lights, lighting::ColourChoice, usage,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectEntry {
    pub effect: Effect,
    pub name: &'static str,
    pub colours: ColourChoice,
    /// False if there is no speed, or none that this firmware lets you change.
    pub has_speed: bool,
}

/// Quiet effects first, off last.
const EFFECTS: [(Effect, &str); 19] = [
    (Effect::Static, "Solid colour"),
    (Effect::Breathing, "Breathing"),
    (Effect::Glorious, "Glorious"),
    (Effect::Rainbow, "Rainbow"),
    (Effect::Wave1, "Wave 1"),
    (Effect::Wave2, "Wave 2"),
    (Effect::Spiral, "Spiral"),
    (Effect::Ripple, "Ripple"),
    (Effect::Trace, "Trace"),
    (Effect::FastTrace, "Fast trace"),
    (Effect::Matrix2, "Matrix 2"),
    (Effect::Matrix3, "Matrix 3"),
    (Effect::Acid, "Acid"),
    (Effect::Heartbeat, "Heartbeat"),
    (Effect::Digital, "Digital"),
    (Effect::Kamehameha, "Kamehameha"),
    (Effect::Pingpong, "Pingpong"),
    (Effect::Surmount, "Surmount"),
    (Effect::Off, "Off"),
];

pub fn effects(firmware: Firmware) -> Vec<EffectEntry> {
    let entry = |(effect, name): (Effect, _)| EffectEntry {
        effect,
        name,
        colours: effect.colour_choice(),
        has_speed: effect != Effect::Static && !firmware.has_fixed_speed(effect),
    };
    EFFECTS.into_iter().map(entry).collect()
}

/// Keys that are painted together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyGroup {
    Wasd,
    Arrows,
    Letters,
    Digits,
    FunctionKeys,
    Modifiers,
    SideLights,
    Everything,
}

impl KeyGroup {
    pub const ALL: [Self; 8] = [
        Self::Wasd,
        Self::Arrows,
        Self::Letters,
        Self::Digits,
        Self::FunctionKeys,
        Self::Modifiers,
        Self::SideLights,
        Self::Everything,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Wasd => "WASD",
            Self::Arrows => "Arrows",
            Self::Letters => "Letters",
            Self::Digits => "Digits",
            Self::FunctionKeys => "Function keys",
            Self::Modifiers => "Modifiers",
            Self::SideLights => "Side lights",
            Self::Everything => "Everything",
        }
    }

    fn contains(self, key: &Key) -> bool {
        let name = key.name.as_str();
        match self {
            Self::Wasd => matches!(name, "KeyW" | "KeyA" | "KeyS" | "KeyD"),
            Self::Arrows => name.starts_with("Arrow"),
            Self::Letters => name.starts_with("Key"),
            Self::Digits => name.starts_with("Digit"),
            Self::FunctionKeys => {
                let number = name.strip_prefix('F').unwrap_or_default();
                number.parse::<u8>().is_ok()
            }
            Self::Modifiers => {
                let is_modifier = key.hid_usage.is_some_and(|usage| usage >= 0xE0);
                is_modifier || matches!(name, "CapsLock" | "Fn")
            }
            Self::SideLights => false,
            Self::Everything => true,
        }
    }

    /// LED indices for [`crate::Editor::paint`].
    pub fn leds(self, layout: Layout) -> Vec<u8> {
        let keys = layout.keys().iter().filter(|key| self.contains(key));
        let mut leds: Vec<u8> = keys.filter_map(|key| key.led_index).collect();
        if matches!(self, Self::SideLights | Self::Everything) {
            leds.extend(side_lights());
        }
        leds
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionGroup {
    Shortcuts,
    Media,
    Mouse,
    Board,
    Keys,
    Modifiers,
}

impl ActionGroup {
    pub fn name(self) -> &'static str {
        match self {
            Self::Shortcuts => "Shortcuts",
            Self::Media => "Media",
            Self::Mouse => "Mouse",
            Self::Board => "Keyboard",
            Self::Keys => "Keys",
            Self::Modifiers => "Modifiers",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionEntry {
    pub group: ActionGroup,
    pub action: Action,
    pub name: String,
}

/// Where letters are on the user's keyboard layout. A shortcut names a position,
/// so "undo" is another key where Y and Z are swapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Letters {
    #[default]
    Qwerty,
    Qwertz,
    Azerty,
}

impl Letters {
    fn position(self, letter: char) -> char {
        match (self, letter) {
            (Self::Qwertz, 'y') | (Self::Azerty, 'w') => 'z',
            (Self::Qwertz, 'z') => 'y',
            (Self::Azerty, 'z') => 'w',
            (Self::Azerty, 'a') => 'q',
            (Self::Azerty, 'q') => 'a',
            (_, other) => other,
        }
    }
}

const SHORTCUTS: &[(&str, &str, char)] = &[
    ("Copy", "ctrl", 'c'),
    ("Paste", "ctrl", 'v'),
    ("Cut", "ctrl", 'x'),
    ("Undo", "ctrl", 'z'),
    ("Redo", "ctrl+shift", 'z'),
    ("Select all", "ctrl", 'a'),
    ("Save", "ctrl", 's'),
    ("Find", "ctrl", 'f'),
    ("New tab", "ctrl", 't'),
    ("Close tab", "ctrl", 'w'),
    ("Lock screen", "meta", 'l'),
];

const FUNCTIONS: &[(ActionGroup, &str, &str)] = &[
    (ActionGroup::Media, "Mute", "media:mute"),
    (ActionGroup::Media, "Volume up", "media:volume-up"),
    (ActionGroup::Media, "Volume down", "media:volume-down"),
    (ActionGroup::Media, "Play or pause", "media:play-pause"),
    (ActionGroup::Media, "Stop", "media:stop"),
    (ActionGroup::Media, "Next track", "media:next"),
    (ActionGroup::Media, "Previous track", "media:previous"),
    (ActionGroup::Media, "Media player", "media:player"),
    (ActionGroup::Media, "Calculator", "media:calculator"),
    (ActionGroup::Media, "Mail", "media:mail"),
    (ActionGroup::Media, "File manager", "media:computer"),
    (ActionGroup::Media, "Browser: home", "media:browser-home"),
    (ActionGroup::Media, "Browser: back", "media:browser-back"),
    (
        ActionGroup::Media,
        "Browser: forward",
        "media:browser-forward",
    ),
    (
        ActionGroup::Media,
        "Browser: reload",
        "media:browser-refresh",
    ),
    (ActionGroup::Media, "Browser: stop", "media:browser-stop"),
    (
        ActionGroup::Media,
        "Browser: search",
        "media:browser-search",
    ),
    (ActionGroup::Media, "Bookmarks", "media:bookmarks"),
    (ActionGroup::Mouse, "Left click", "mouse:left"),
    (ActionGroup::Mouse, "Right click", "mouse:right"),
    (ActionGroup::Mouse, "Middle click", "mouse:middle"),
    (ActionGroup::Mouse, "Mouse back", "mouse:back"),
    (ActionGroup::Mouse, "Mouse forward", "mouse:forward"),
    (ActionGroup::Mouse, "Scroll up", "mouse:scroll-up"),
    (ActionGroup::Mouse, "Scroll down", "mouse:scroll-down"),
    (ActionGroup::Board, "Disabled", "disabled"),
    (ActionGroup::Board, "Next profile", "board:profile-next"),
    (
        ActionGroup::Board,
        "Previous profile",
        "board:profile-previous",
    ),
    (ActionGroup::Board, "Next layer", "board:layer-next"),
    (ActionGroup::Board, "Previous layer", "board:layer-previous"),
];

const KEY_NAMES: &[(&str, &str)] = &[
    ("enter", "Enter"),
    ("escape", "Escape"),
    ("backspace", "Backspace"),
    ("tab", "Tab"),
    ("space", "Space"),
    ("minus", "Minus"),
    ("equal", "Equals"),
    ("bracketleft", "Left bracket"),
    ("bracketright", "Right bracket"),
    ("backslash", "Backslash"),
    ("isohash", "Key left of Enter"),
    ("semicolon", "Semicolon"),
    ("quote", "Quote"),
    ("backquote", "Key left of 1"),
    ("comma", "Comma"),
    ("period", "Period"),
    ("slash", "Slash"),
    ("capslock", "Caps Lock"),
    ("printscreen", "Print Screen"),
    ("scrolllock", "Scroll Lock"),
    ("pause", "Pause"),
    ("insert", "Insert"),
    ("home", "Home"),
    ("pageup", "Page Up"),
    ("delete", "Delete"),
    ("end", "End"),
    ("pagedown", "Page Down"),
    ("arrowright", "Right arrow"),
    ("arrowleft", "Left arrow"),
    ("arrowdown", "Down arrow"),
    ("arrowup", "Up arrow"),
    ("numlock", "Num Lock"),
    ("numpaddivide", "Numpad divide"),
    ("numpadmultiply", "Numpad multiply"),
    ("numpadsubtract", "Numpad minus"),
    ("numpadadd", "Numpad plus"),
    ("numpadenter", "Numpad Enter"),
    ("numpaddecimal", "Numpad point"),
    ("isobackslash", "Key right of left Shift"),
    ("contextmenu", "Menu"),
    ("controlleft", "Left Ctrl"),
    ("shiftleft", "Left Shift"),
    ("altleft", "Left Alt"),
    ("metaleft", "Left Super"),
    ("controlright", "Right Ctrl"),
    ("shiftright", "Right Shift"),
    ("altright", "AltGr"),
    ("metaright", "Right Super"),
];

/// English name of a key usage.
fn key_name(usage: u8) -> String {
    let short = usage::key_name(usage).or_else(|| usage::modifier_name(usage).map(str::to_owned));
    let Some(short) = short else {
        return match usage {
            0x68..=0x73 => format!("F{}", usage - 0x68 + 13),
            _ => format!("Key code {usage:02X}"),
        };
    };
    if let Some((_, name)) = KEY_NAMES.iter().find(|(id, _)| *id == short) {
        return (*name).to_owned();
    }
    match short.strip_prefix("numpad") {
        Some(digit) => format!("Numpad {digit}"),
        None => short.to_ascii_uppercase(),
    }
}

/// English name of any action, also of one that is in no list.
pub fn action_name(action: Action, letters: Letters) -> String {
    let id = action.to_string();
    if let Some((_, name, _)) = FUNCTIONS.iter().find(|(_, _, text)| *text == id) {
        return (*name).to_owned();
    }
    match action {
        Action::Key(usage) | Action::Modifier(usage) => {
            // The names of letters follow the layout of the user, like its legends.
            let name = key_name(usage).to_ascii_lowercase();
            let mut letter = name.chars();
            match (letter.next(), letter.next()) {
                (Some(c), None) => letters.position(c).to_ascii_uppercase().to_string(),
                _ => key_name(usage),
            }
        }
        Action::Combo { mask, usage } => {
            let names = [(1, "Ctrl"), (2, "Shift"), (4, "Alt"), (8, "Super")];
            let held = names.into_iter().filter(|(bit, _)| mask & bit != 0);
            let held: Vec<&str> = held.map(|(_, name)| name).collect();
            let key = action_name(Action::Key(usage), letters);
            format!("{}+{key}", held.join("+"))
        }
        Action::Macro(id) => format!("Macro {id}"),
        Action::Launch => "Launch key".into(),
        _ => id,
    }
}

/// All functions a key can get, by group. `launch` is missing: nothing on the
/// computer reacts to it yet.
pub fn actions(letters: Letters) -> Vec<ActionEntry> {
    let shortcut = |(name, held, letter): &(&str, &str, char)| {
        let text = format!("{held}+{}", letters.position(*letter));
        entry(ActionGroup::Shortcuts, name, &text)
    };
    let mut entries: Vec<ActionEntry> = SHORTCUTS.iter().map(shortcut).collect();
    entries.extend(
        FUNCTIONS
            .iter()
            .map(|(group, name, id)| entry(*group, name, id)),
    );
    let named = |usage| ActionEntry {
        group: ActionGroup::Keys,
        action: Action::Key(usage),
        name: action_name(Action::Key(usage), letters),
    };
    let known = (0x04..=0x67).filter(|usage| usage::key_name(*usage).is_some());
    entries.extend(known.chain(0x68..=0x73).map(named));
    entries.extend((0xE0..=0xE7).map(|usage| ActionEntry {
        group: ActionGroup::Modifiers,
        action: Action::Modifier(usage),
        name: key_name(usage),
    }));
    entries
}

fn entry(group: ActionGroup, name: &str, id: &str) -> ActionEntry {
    ActionEntry {
        group,
        action: id.parse().expect("the list has valid actions only"),
        name: name.to_owned(),
    }
}

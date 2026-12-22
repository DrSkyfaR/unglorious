//! What QML asks for. Every argument is checked here or in `unglorious_app`:
//! wrong ones change nothing.

use core::pin::Pin;
use std::path::PathBuf;

use cxx_qt::CxxQtType;
use cxx_qt_lib::{QList, QString, QUrl};
use gmmk_proto::{Action, Invalid, KeyLight, RepeatMode, Rgb, Slot, Zones, usage};
use unglorious_app::{
    App, Editor, ExchangeError, Recorder, Refused,
    catalog::{KeyGroup, Letters},
    keycodes,
};
use unglorious_core::report::Request;

use crate::{
    describe,
    session::qobject::Session,
    variant::{List, Map, list, map},
};

fn small(value: i32) -> u8 {
    u8::try_from(value.max(0)).unwrap_or(u8::MAX)
}

fn millis(value: i32) -> u16 {
    u16::try_from(value.max(0)).unwrap_or(u16::MAX)
}

/// Local files only.
fn path(file: &QUrl) -> Option<PathBuf> {
    file.to_local_file()
        .map(|path| PathBuf::from(path.to_string()))
}

/// QML has the words for `error`; `reason` is technical.
fn problem(kind: &str, reason: String) -> Map {
    map! { "error" => kind, "reason" => reason }
}

fn exchange_problem(error: &ExchangeError) -> Map {
    let kind = match error {
        ExchangeError::File(_) => "file",
        ExchangeError::NotAProfile(_) => "not-a-profile",
        ExchangeError::TooNew(_) => "too-new",
        ExchangeError::Invalid(_) => "invalid",
    };
    let reason = match error {
        ExchangeError::File(error) => error.to_string(),
        ExchangeError::NotAProfile(reason) => reason.clone(),
        ExchangeError::TooNew(version) => version.to_string(),
        ExchangeError::Invalid(error) => error.to_string(),
    };
    problem(kind, reason)
}

fn no_file() -> Map {
    problem("not-local", String::new())
}

impl Session {
    /// Changes something and shows the result.
    fn edit<R: Default>(mut self: Pin<&mut Self>, work: impl FnOnce(&mut Editor) -> R) -> R {
        let mut rust = self.as_mut().rust_mut();
        let editor = rust.app.as_mut().and_then(App::editor_mut);
        let result = editor.map(work).unwrap_or_default();
        self.refresh();
        result
    }

    /// The same for what can be refused.
    fn try_edit<R>(
        self: Pin<&mut Self>,
        work: impl FnOnce(&mut Editor) -> Result<R, Invalid>,
    ) -> bool {
        self.edit(|editor| work(editor).is_ok())
    }

    fn editor(&self) -> Option<&Editor> {
        self.app.as_ref()?.editor()
    }

    // ----- keyboard

    fn start(mut self: Pin<&mut Self>, work: impl FnOnce(&mut App) -> Result<(), Refused>) -> List {
        let mut rust = self.as_mut().rust_mut();
        let result = rust.app.as_mut().map(work);
        self.as_mut().refresh();
        match result {
            Some(Err(Refused::Needs(needs))) => describe::needs(self.editor(), &needs),
            _ => List::default(),
        }
    }

    pub fn write(self: Pin<&mut Self>) -> List {
        self.start(App::write)
    }

    pub fn confirm_and_write(self: Pin<&mut Self>) -> List {
        self.start(|app| {
            if let Some(editor) = app.editor_mut() {
                for need in editor.needs() {
                    if need.can_confirm() {
                        editor.confirm(need);
                    }
                }
            }
            app.write()
        })
    }

    pub fn retry(self: Pin<&mut Self>) -> List {
        self.start(App::retry)
    }

    pub fn read_again(self: Pin<&mut Self>) {
        self.start(|app| {
            app.read_again();
            Ok(())
        });
    }

    pub fn select_keyboard(self: Pin<&mut Self>, port: &QString) {
        self.start(|app| {
            app.select_keyboard(&port.to_string());
            Ok(())
        });
    }

    // ----- shown profile and layer

    pub fn show(self: Pin<&mut Self>, profile: i32, layer: i32) {
        self.try_edit(|editor| {
            Slot::new(small(profile), small(layer)).map(|slot| editor.show(slot))
        });
    }

    pub fn begin_gesture(self: Pin<&mut Self>) {
        self.edit(Editor::begin_gesture);
    }

    pub fn end_gesture(self: Pin<&mut Self>) {
        self.edit(Editor::end_gesture);
    }

    pub fn undo(self: Pin<&mut Self>) {
        self.edit(Editor::undo);
    }

    pub fn redo(self: Pin<&mut Self>) {
        self.edit(Editor::redo);
    }

    pub fn discard(self: Pin<&mut Self>) {
        self.edit(Editor::discard_all);
    }

    pub fn set_effect(self: Pin<&mut Self>, id: &QString) {
        self.try_edit(|editor| {
            id.to_string()
                .parse()
                .map(|effect| editor.set_effect(effect))
        });
    }

    pub fn set_colour(self: Pin<&mut Self>, colour: &QString) {
        self.try_edit(|editor| match colour.to_string().as_str() {
            "" => editor.set_multicolour(true),
            text => editor.set_colour(text.parse()?),
        });
    }

    pub fn set_number(self: Pin<&mut Self>, name: &QString, value: i32) {
        let value = small(value);
        self.try_edit(|editor| {
            match name.to_string().as_str() {
                "brightness" => editor.set_brightness(value),
                "speed" => editor.set_speed(value)?,
                "keyBrightness" => editor.set_key_brightness(value),
                "latency" => editor.set_latency(value)?,
                other => return Err(Invalid(format!("there is no number {other}"))),
            }
            Ok(())
        });
    }

    pub fn set_switch(self: Pin<&mut Self>, name: &QString, on: bool) {
        self.edit(|editor| match name.to_string().as_str() {
            "winLock" => editor.set_win_lock(on),
            "keyColoursShown" => editor.set_key_colours_shown(on),
            "capsIndicator" => editor.set_caps_indicator(on),
            _ => (),
        });
    }

    pub fn set_zones(self: Pin<&mut Self>, zones: &QString) {
        let zones = match zones.to_string().as_str() {
            "keys-only" => Zones::KeysOnly,
            "sides-only" => Zones::SidesOnly,
            _ => Zones::All,
        };
        self.try_edit(|editor| editor.set_zones(zones));
    }

    pub fn paint(self: Pin<&mut Self>, leds: &QList<i32>, colour: &QString, breathing: bool) {
        let leds: Vec<u8> = leds.iter().map(|led| small(*led)).collect();
        let colour = colour.to_string();
        self.try_edit(|editor| {
            let light = |colour: Rgb| KeyLight {
                colour,
                brightness: 100,
                breathing,
            };
            let light = (!colour.is_empty()).then(|| colour.parse().map(light));
            editor.paint(&leds, light.transpose()?)
        });
    }

    pub fn erase_colours(self: Pin<&mut Self>) {
        self.edit(Editor::erase_colours);
    }

    pub fn group_leds(&self, name: &QString) -> QList<i32> {
        let name = name.to_string();
        let group = KeyGroup::ALL.into_iter().find(|group| group.name() == name);
        let mut leds = QList::default();
        if let (Some(group), Some(editor)) = (group, self.editor()) {
            for led in group.leds(editor.board().layout()) {
                leds.append(i32::from(led));
            }
        }
        leds
    }

    pub fn bind(self: Pin<&mut Self>, index: i32, action: &QString) -> bool {
        let action = action.to_string();
        self.try_edit(|editor| {
            let action = (!action.is_empty()).then(|| action.parse()).transpose()?;
            editor.bind(small(index), action)
        })
    }

    pub fn reset_keys(self: Pin<&mut Self>) {
        self.edit(Editor::reset_keys);
    }

    pub fn rename_profile(self: Pin<&mut Self>, profile: i32, name: &QString) -> bool {
        self.try_edit(|editor| editor.rename_profile(small(profile), &name.to_string()))
    }

    // ----- lists

    pub fn effects(&self) -> List {
        describe::effects(self.editor())
    }

    pub fn actions(&self, letters: &QString) -> List {
        describe::actions(match letters.to_string().as_str() {
            "qwertz" => Letters::Qwertz,
            _ => Letters::Qwerty,
        })
    }

    pub fn action_of(&self, scan_code: i32, held: i32) -> QString {
        let code = u32::try_from(scan_code).unwrap_or_default();
        let action = keycodes::usage_of(code).and_then(|usage| {
            if usage::modifier_name(usage).is_some() {
                return Some(Action::Modifier(usage));
            }
            combine(Action::Key(usage), small(held))
        });
        QString::from(action.map(|a| a.to_string()).unwrap_or_default())
    }

    pub fn action_with(&self, action: &QString, held: i32) -> QString {
        let action = action.to_string().parse().ok();
        let action = action.and_then(|action| combine(action, small(held)));
        QString::from(action.map(|a| a.to_string()).unwrap_or_default())
    }

    // ----- macros

    pub fn add_macro(self: Pin<&mut Self>, name: &QString) -> i32 {
        self.edit(|editor| editor.add_macro(&name.to_string()).map_or(0, i32::from))
    }

    pub fn delete_macro(self: Pin<&mut Self>, id: i32) {
        self.edit(|editor| editor.delete_macro(small(id)));
    }

    pub fn rename_macro(self: Pin<&mut Self>, id: i32, name: &QString) -> bool {
        self.try_edit(|editor| editor.rename_macro(small(id), &name.to_string()))
    }

    pub fn set_macro_repeat(self: Pin<&mut Self>, id: i32, mode: &QString) {
        let mode = match mode.to_string().as_str() {
            "while-held" => RepeatMode::WhileHeld,
            "toggle" => RepeatMode::Toggle,
            _ => RepeatMode::Once,
        };
        self.try_edit(|editor| editor.set_macro_repeat(small(id), mode));
    }

    pub fn insert_macro_key(self: Pin<&mut Self>, id: i32, position: i32, key: &QString) -> bool {
        let action = key.to_string().parse().ok();
        let Some(usage) = action.and_then(describe::playable) else {
            return false;
        };
        let position = usize::try_from(position).unwrap_or_default();
        self.try_edit(|editor| editor.insert_macro_key(small(id), position, usage))
    }

    pub fn remove_macro_event(self: Pin<&mut Self>, id: i32, position: i32) -> bool {
        let position = usize::try_from(position).unwrap_or(usize::MAX);
        self.try_edit(|editor| editor.remove_macro_event(small(id), position))
    }

    pub fn swap_macro_events(self: Pin<&mut Self>, id: i32, position: i32) -> bool {
        let position = usize::try_from(position).unwrap_or(usize::MAX);
        self.try_edit(|editor| editor.swap_macro_events(small(id), position))
    }

    pub fn set_macro_delay(self: Pin<&mut Self>, id: i32, position: i32, delay: i32) {
        let position = usize::try_from(position).unwrap_or(usize::MAX);
        self.try_edit(|editor| editor.set_macro_delay(small(id), position, millis(delay)));
    }

    pub fn set_all_macro_delays(self: Pin<&mut Self>, id: i32, delay: i32) {
        self.try_edit(|editor| editor.set_all_macro_delays(small(id), millis(delay)));
    }

    pub fn start_recording(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().recorder = Recorder::default();
    }

    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "QML has no other numbers, and a cast from f64 never overflows"
    )]
    pub fn record(mut self: Pin<&mut Self>, scan_code: i32, pressed: bool, time: f64) -> i32 {
        let code = u32::try_from(scan_code).unwrap_or_default();
        let mut rust = self.as_mut().rust_mut();
        if let Some(usage) = keycodes::usage_of(code) {
            // Keys a macro cannot play are left out.
            if describe::playable(Action::Key(usage)).is_some() || usage >= 0xE0 {
                rust.recorder.key(usage, pressed, time as u64);
            }
        }
        i32::try_from(rust.recorder.len()).unwrap_or(i32::MAX)
    }

    pub fn finish_recording(mut self: Pin<&mut Self>, id: i32, delay: i32) -> bool {
        let recorder = core::mem::take(&mut self.as_mut().rust_mut().recorder);
        if recorder.is_empty() {
            return false;
        }
        let events = recorder.finish((delay > 0).then(|| millis(delay)));
        self.try_edit(|editor| editor.set_macro_events(small(id), events))
    }

    // ----- files and choices about the app

    pub fn save_profile(&self, profile: i32, file: &QUrl) -> Map {
        let (Some(app), Some(path)) = (&self.app, path(file)) else {
            return no_file();
        };
        match app.save_profile(small(profile), &path) {
            Ok(()) => Map::default(),
            Err(error) => exchange_problem(&error),
        }
    }

    pub fn open_profile(mut self: Pin<&mut Self>, profile: i32, file: &QUrl) -> Map {
        let mut rust = self.as_mut().rust_mut();
        let (Some(app), Some(path)) = (&mut rust.app, path(file)) else {
            return no_file();
        };
        let result = app.open_profile(small(profile), &path);
        self.refresh();
        match result {
            Ok(left_out) => map! {
                "missingKeys" => list(left_out.missing_keys),
                "latency" => left_out.latency,
                "zones" => left_out.zones,
            },
            Err(error) => exchange_problem(&error),
        }
    }

    pub fn report(&self, note: &QString) -> QString {
        let note = note.to_string();
        let request = Request {
            note: (!note.trim().is_empty()).then_some(note),
            ..Request::default()
        };
        let report = self.app.as_ref().map(|app| app.report(&request));
        QString::from(match report {
            Some(Ok(report)) => report.text,
            Some(Err(error)) => error.to_string(),
            None => String::new(),
        })
    }

    pub fn save_report(&self, text: &QString, file: &QUrl) -> Map {
        let (Some(app), Some(path)) = (&self.app, path(file)) else {
            return no_file();
        };
        match app.save_report(&text.to_string(), &path) {
            Ok(()) => Map::default(),
            Err(error) => problem("file", error.to_string()),
        }
    }

    pub fn access_help(&self) -> Map {
        let help = self.app.as_ref().map(App::access_help);
        help.map_or_else(Map::default, |help| {
            map! { "installed" => help.rule_installed, "command" => help.command }
        })
    }

    pub fn set_preference(mut self: Pin<&mut Self>, name: &QString, value: &QString) {
        let mut rust = self.as_mut().rust_mut();
        if !rust.chosen.set(&name.to_string(), &value.to_string()) {
            return;
        }
        if let Some(file) = &rust.preferences_file
            && let Err(error) = rust.chosen.save(file)
        {
            eprintln!("unglorious-gui: {}: {error}", file.display());
        }
        rust.preferences = describe::preferences(&rust.chosen);
        self.preferences_changed();
    }
}

/// The key together with modifiers. `None` if the keyboard has no such function.
fn combine(action: Action, held: u8) -> Option<Action> {
    match action {
        Action::Key(usage) | Action::Combo { usage, .. } if held > 0 => Some(Action::Combo {
            mask: held & 0x0F,
            usage,
        }),
        Action::Combo { usage, .. } => Some(Action::Key(usage)),
        other => (held == 0).then_some(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_and_keys() {
        let combo = Action::Combo { mask: 3, usage: 4 };
        assert_eq!(combine(Action::Key(4), 3), Some(combo));
        assert_eq!(combine(combo, 0), Some(Action::Key(4)));
        assert_eq!(combine(Action::Mouse(1), 0), Some(Action::Mouse(1)));
        assert_eq!(combine(Action::Mouse(1), 1), None);
    }
}

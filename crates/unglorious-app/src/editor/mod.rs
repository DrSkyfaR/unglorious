//! What the user sees and changes. Knows nothing about devices: it outlives an
//! unplugged cable and is never emptied by a page change.

mod macros;
mod undo;
mod values;

use std::collections::BTreeSet;

use gmmk_proto::{
    Action, Effect, Invalid, Key, KeyLight, Keymap, Latency, Level, Macro, Rgb, Slot, Zones,
    layout::side_lights, lighting::ColourChoice,
};

use crate::{
    changes::Changes,
    draft::{Draft, Need, Unfinished, WHITE, Wanted},
    history::{History, Step},
    known::{Board, Known},
    plan::{Plan, Refusal, plan},
    value::{Group, Part, Target, Value},
};

pub(crate) use macros::plays;
pub use macros::{DEFAULT_DELAY, Recorder};

/// Longest name of a profile or macro in characters.
pub const NAME_LENGTH: usize = 32;

type Done = Result<(), Invalid>;

#[derive(Debug, Clone)]
pub struct Editor {
    pub(crate) board: Board,
    pub(crate) known: Known,
    pub(crate) draft: Draft,
    history: History,
    view: Slot,
    /// The user or the keyboard has decided which slot is shown.
    view_is_set: bool,
}

impl Editor {
    pub fn new(board: Board, known: Known) -> Self {
        let mut editor = Self {
            board,
            known: Known::default(),
            draft: Draft::default(),
            history: History::default(),
            view: Slot::default(),
            view_is_set: false,
        };
        editor.learn(known);
        editor
    }

    pub fn board(&self) -> Board {
        self.board
    }

    pub fn known(&self) -> &Known {
        &self.known
    }

    pub(crate) fn wanted(&self) -> Wanted<'_> {
        self.draft.on(&self.known.settings, self.board)
    }

    // ----- profile and layer

    /// The slot all changes go to.
    pub fn view(&self) -> Slot {
        self.view
    }

    pub fn show(&mut self, slot: Slot) {
        self.end_gesture();
        self.view = slot;
        self.view_is_set = true;
    }

    /// The slot the keyboard uses now.
    pub fn active(&self) -> Option<Slot> {
        self.known.settings.active
    }

    // ----- changes

    fn change(&mut self, changes: impl IntoIterator<Item = (Target, Option<Value>)>) {
        self.view_is_set = true;
        let mut step = Step::new();
        for (target, after) in changes {
            let before = self.wanted().get(target);
            self.draft.set(&self.known.settings, target, after.clone());
            step.entry(target).or_insert((before, None)).1 = after;
        }
        self.history.record(step);
    }

    fn set(&mut self, values: impl IntoIterator<Item = (Part, Value)>) {
        let view = self.view;
        let target = |(part, value)| (Target::Slot(view, part), Some(value));
        self.change(values.into_iter().map(target));
    }

    /// Everything up to [`Self::end_gesture`] is one undo step.
    pub fn begin_gesture(&mut self) {
        self.history.begin();
    }

    pub fn end_gesture(&mut self) {
        self.history.end();
    }

    /// Colour and speed stay, if they are known.
    pub fn set_effect(&mut self, effect: Effect) {
        self.set([(Part::Effect, Value::Effect(effect))]);
    }

    pub fn set_brightness(&mut self, percent: u8) {
        let level = Level::from_percent(percent);
        self.set([(Part::Brightness, Value::Level(level))]);
    }

    pub fn set_speed(&mut self, percent: u8) -> Done {
        if !self.has_speed() {
            return Err(Invalid("this effect has no adjustable speed".into()));
        }
        self.set([(Part::Speed, Value::Speed(percent.min(100)))]);
        Ok(())
    }

    /// Also switches multicolour off.
    pub fn set_colour(&mut self, colour: Rgb) -> Done {
        if matches!(self.colour_choice(), None | Some(ColourChoice::None)) {
            return Err(Invalid("this effect has no adjustable colour".into()));
        }
        self.set([
            (Part::Colour, Value::Colour(colour)),
            (Part::Multicolour, Value::Switch(false)),
        ]);
        Ok(())
    }

    pub fn set_multicolour(&mut self, on: bool) -> Done {
        if self.colour_choice() != Some(ColourChoice::SingleOrMulti) {
            return Err(Invalid("this effect has no choice of colours".into()));
        }
        // Switched off, there has to be a colour to show.
        let colour = self.wanted().colour(self.view).unwrap_or(WHITE);
        let colour = (!on).then_some((Part::Colour, Value::Colour(colour)));
        let switch = (Part::Multicolour, Value::Switch(on));
        self.set([switch].into_iter().chain(colour));
        Ok(())
    }

    pub fn set_win_lock(&mut self, on: bool) {
        self.set([(Part::WinLock, Value::Switch(on))]);
    }

    pub fn set_key_colours_shown(&mut self, on: bool) {
        self.set([(Part::KeyColoursShown, Value::Switch(on))]);
    }

    pub fn set_caps_indicator(&mut self, on: bool) {
        self.change([(Target::CapsIndicator, Some(Value::Switch(on)))]);
    }

    /// Fails on firmware that ignores it.
    pub fn set_zones(&mut self, zones: Zones) -> Done {
        if !self.board.takes_zones() {
            return Err(Invalid("this firmware always lights all zones".into()));
        }
        self.set([(Part::Zones, Value::Zones(zones))]);
        Ok(())
    }

    /// Fails on firmware that ignores it. There, Fn+D changes the latency.
    pub fn set_latency(&mut self, millis: u8) -> Done {
        if !self.board.takes_latency() {
            return Err(Invalid(
                "this firmware changes the latency only with Fn+D".into(),
            ));
        }
        if !Latency::OFFERED.contains(&millis) {
            return Err(Invalid(format!("{millis} ms: use 2, 8 or 16")));
        }
        self.set([(Part::Latency, Value::Latency(Latency::try_from(millis)?))]);
        Ok(())
    }

    pub fn set_key_brightness(&mut self, percent: u8) {
        let level = Level::from_percent(percent);
        self.set([(Part::KeyBrightness, Value::Level(level))]);
    }

    /// Colours lights by LED index; `None` erases. Colours that are switched off
    /// are switched on again, because painting would show nothing.
    pub fn paint(&mut self, leds: &[u8], light: Option<KeyLight>) -> Done {
        for led in leds {
            if !self.board.leds().any(|known| known == *led) {
                return Err(Invalid(format!("this keyboard has no light {led}")));
            }
        }
        if light.is_some_and(|light| light.brightness > 100) {
            return Err(Invalid("a brightness goes up to 100 %".into()));
        }
        let hidden = self.key_colours_shown().value == Some(false);
        let show = (hidden && light.is_some() && !leds.is_empty())
            .then_some((Part::KeyColoursShown, Value::Switch(true)));
        let lights = leds
            .iter()
            .map(|led| (Part::Light(*led), Value::Light(light)));
        self.set(lights.chain(show).collect::<Vec<_>>());
        Ok(())
    }

    /// Removes all key colours of the shown slot.
    pub fn erase_colours(&mut self) {
        let lights = self
            .board
            .leds()
            .map(|led| (Part::Light(led), Value::Light(None)));
        self.set(lights.collect::<Vec<_>>());
    }

    fn key(&self, index: u8) -> Result<&'static Key, Invalid> {
        let key = self.board.layout().key_at(index);
        key.ok_or_else(|| Invalid(format!("this keyboard has no key {index}")))
    }

    /// Checks whether the keyboard can do this, without changing anything.
    pub fn check_action(&self, index: u8, action: Action) -> Done {
        let key = self.key(index)?;
        Keymap::factory(self.board.layout()).assign(key, action, self.board.firmware())?;
        if let Action::Macro(id) = action {
            let found = self.find_macro(id);
            let found = found.ok_or_else(|| Invalid(format!("there is no macro {id}")))?;
            found.check()?;
            if self.known.is_foreign(id) {
                let reason = "is played by keys this program does not understand";
                return Err(Invalid(format!("the number of this macro ({id}) {reason}")));
            }
        }
        Ok(())
    }

    /// `None` restores the factory function.
    pub fn bind(&mut self, index: u8, action: Option<Action>) -> Done {
        let key = self.key(index)?;
        Keymap::check_assignable(key)?;
        if let Some(action) = action {
            self.check_action(index, action)?;
        }
        let action = action.filter(|action| key.factory_action() != Some(*action));
        self.set([(Part::Key(index), Value::Action(action))]);
        Ok(())
    }

    /// All keys of the shown slot get their factory function.
    pub fn reset_keys(&mut self) {
        let keys = self.board.assignable();
        let keys = keys.map(|index| (Part::Key(index), Value::Action(None)));
        self.set(keys.collect::<Vec<_>>());
    }

    /// An empty name removes it. Names stay on this computer.
    pub fn rename_profile(&mut self, profile: u8, name: &str) -> Done {
        Slot::new(profile, 1)?;
        let name = check_name(name)?;
        self.change([(Target::ProfileName(profile), Some(Value::Name(name)))]);
        Ok(())
    }

    /// One undo step for changes that were checked before.
    pub(crate) fn change_all(&mut self, changes: Vec<(Target, Value)>) {
        self.end_gesture();
        let changes = changes
            .into_iter()
            .map(|(target, value)| (target, Some(value)));
        self.change(changes.collect::<Vec<_>>());
    }

    // ----- writing

    pub fn changes(&self) -> Changes {
        Changes::new(&self.wanted())
    }

    pub fn has_changes(&self) -> bool {
        !self.wanted().groups(self.view).is_empty()
    }

    /// True if the shown slot is not the active one. A write would switch to it.
    pub fn would_switch(&self) -> bool {
        self.active() != Some(self.view)
    }

    /// What the user has to decide first. Empty after a complete read.
    pub fn needs(&self) -> Vec<Need> {
        self.wanted().open_needs(self.view)
    }

    /// True if this need fills in the values of the settings file, because the
    /// answers of the keyboard contradict each other.
    pub fn has_saved(&self, need: Need) -> bool {
        self.known
            .settings
            .slot(need.slot())
            .is_some_and(|values| match need {
                Need::ReplaceKeys(_) => values.keys.is_some(),
                Need::ReplaceKeyColours(_) => values.key_lights.is_some(),
                _ => false,
            })
    }

    /// The user agrees that unknown data is replaced.
    pub fn confirm(&mut self, need: Need) {
        if need.can_confirm() {
            self.draft.confirmed.insert(need);
        }
    }

    /// Frames for all changes, for a preview. The real write plans again with
    /// fresh data.
    pub fn plan(&self) -> Result<Plan, Refusal> {
        plan(&self.wanted(), self.view, None)
    }

    pub(crate) fn begin_write(&mut self) -> Draft {
        self.end_gesture();
        let draft = self.draft.clone();
        self.draft.writing = true;
        draft
    }

    /// Takes over a new state. Changes stay on top of it.
    pub(crate) fn learn(&mut self, known: Known) {
        self.draft.settle(&known);
        self.known = known;
        if !self.view_is_set
            && let Some(active) = self.known.settings.active
        {
            self.view = active;
            self.view_is_set = self.known.origin.overview;
        }
    }

    /// All frames of these groups were sent.
    pub(crate) fn written(&mut self, known: Known, groups: &BTreeSet<(Slot, Group)>) {
        self.draft.completed(groups);
        let is_new = |id: &u8| known.settings.find_macro(*id).is_err();
        self.draft.created.retain(is_new);
        self.learn(known);
    }

    /// Nothing was sent.
    pub(crate) fn refused(&mut self, known: Option<Known>) {
        match known {
            Some(known) => self.learn(known),
            None => self.draft.tidy(&self.known.settings),
        }
    }

    pub(crate) fn interrupted(&mut self, write: &Unfinished) {
        let known = &self.known.settings;
        self.draft.interrupted(known, write, self.board);
        self.draft.tidy(known);
    }

    /// The same for a write of an earlier start, after the keyboard was read.
    pub(crate) fn resume(&mut self, write: &Unfinished) {
        let writing = self.draft.writing;
        let known = &self.known.settings;
        self.draft.interrupted(known, write, self.board);
        self.draft.settle(&self.known);
        self.draft.writing = writing;
    }

    /// Another window has used the same number for a macro of its own.
    pub(crate) fn renumber(&mut self, old: u8, new: u8) {
        self.draft.renumber(old, new);
        self.history.renumber(old, new);
    }

    pub fn find_macro(&self, id: u8) -> Option<Macro> {
        self.wanted().get(Target::Macro(id))?.into_macro()?
    }

    /// LED indices of the light bars, which are painted like keys.
    pub fn side_lights() -> &'static [u8] {
        side_lights()
    }
}

pub(crate) fn check_name(name: &str) -> Result<String, Invalid> {
    let name = name.trim();
    if name.chars().any(char::is_control) {
        return Err(Invalid("a name cannot contain control characters".into()));
    }
    if name.chars().count() > NAME_LENGTH {
        let message = format!("a name can have {NAME_LENGTH} characters");
        return Err(Invalid(message));
    }
    Ok(name.to_owned())
}

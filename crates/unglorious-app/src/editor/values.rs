//! The values of the shown slot, each with its source.

use gmmk_proto::{Action, Effect, KeyLight, Latency, Level, Rgb, Zones, lighting::ColourChoice};

use super::Editor;
use crate::{
    known::{Field, Source},
    value::{Part, Target, Value},
};

impl Editor {
    fn field<T>(&self, part: Part, value: Option<T>) -> Field<T> {
        self.field_of(Target::Slot(self.view, part), value)
    }

    fn field_of<T>(&self, target: Target, value: Option<T>) -> Field<T> {
        let source = match value {
            None => Source::Unknown,
            Some(_) if self.wanted().pending().contains(&target) => Source::Edited,
            Some(_) => self.known.source(target),
        };
        Field { value, source }
    }

    fn part(&self, part: Part) -> Option<Value> {
        self.wanted().get(Target::Slot(self.view, part))
    }

    pub fn effect(&self) -> Field<Effect> {
        self.field(Part::Effect, self.wanted().effect(self.view))
    }

    /// 0-100 in steps of 5.
    pub fn brightness(&self) -> Field<u8> {
        let level = self.wanted().brightness(self.view);
        self.field(Part::Brightness, level.map(Level::percent))
    }

    /// 0-100, higher is faster.
    pub fn speed(&self) -> Field<u8> {
        self.field(Part::Speed, self.wanted().speed(self.view))
    }

    /// False if the present effect has no speed, or one that cannot be changed.
    pub fn has_speed(&self) -> bool {
        let effect = self.wanted().effect(self.view);
        effect.is_some_and(|effect| self.wanted().has_speed(effect))
    }

    /// Kept while the effect is multicoloured, so that it can be shown again.
    pub fn colour(&self) -> Field<Rgb> {
        let mut field = self.field(Part::Colour, self.wanted().colour(self.view));
        if field.value.is_some() && field.source == Source::Unknown {
            field.source = Source::File;
        }
        field
    }

    pub fn multicolour(&self) -> Field<bool> {
        let value = self.wanted().multicolour(self.view);
        let mut field = self.field(Part::Multicolour, value);
        let choice = self.colour_choice();
        // The effect decides alone.
        if value.is_some() && choice.is_some_and(|c| c != ColourChoice::SingleOrMulti) {
            field.source = self.effect().source;
        }
        field
    }

    /// `None` if the effect is unknown.
    pub fn colour_choice(&self) -> Option<ColourChoice> {
        self.wanted().choice(self.view)
    }

    pub fn win_lock(&self) -> Field<bool> {
        self.field(
            Part::WinLock,
            self.part(Part::WinLock).and_then(Value::switch),
        )
    }

    pub fn key_colours_shown(&self) -> Field<bool> {
        let part = Part::KeyColoursShown;
        self.field(part, self.part(part).and_then(Value::switch))
    }

    pub fn zones(&self) -> Field<Zones> {
        self.field(Part::Zones, self.part(Part::Zones).and_then(Value::zones))
    }

    pub fn latency(&self) -> Field<Latency> {
        let part = Part::Latency;
        self.field(part, self.part(part).and_then(Value::latency))
    }

    pub fn caps_indicator(&self) -> Field<bool> {
        let value = self.wanted().get(Target::CapsIndicator);
        self.field_of(Target::CapsIndicator, value.and_then(Value::switch))
    }

    pub fn key_brightness(&self) -> Field<u8> {
        let part = Part::KeyBrightness;
        let level = self.part(part).and_then(Value::level);
        self.field(part, level.map(Level::percent))
    }

    /// Colour of one light by LED index. `Some(None)` has no colour of its own.
    pub fn light(&self, led: u8) -> Field<Option<KeyLight>> {
        self.field(Part::Light(led), self.wanted().light(self.view, led))
    }

    /// Function of a key by key index. `Some(None)` is the factory function, see
    /// [`Key::factory_action`].
    pub fn action(&self, index: u8) -> Field<Option<Action>> {
        let part = Part::Key(index);
        self.field(part, self.part(part).and_then(Value::action))
    }

    /// Whether the key colours of the shown slot are known.
    pub fn knows_lights(&self) -> bool {
        let mut leds = self.board.leds();
        leds.all(|led| self.wanted().light(self.view, led).is_some())
    }

    /// All lights of the shown slot that have a colour of their own.
    pub fn lights(&self) -> Vec<(u8, KeyLight)> {
        let light = |led| Some((led, self.wanted().light(self.view, led)??));
        self.board.leds().filter_map(light).collect()
    }

    /// All keys of the shown slot with another function than from the factory.
    pub fn actions(&self) -> Vec<(u8, Action)> {
        let action = |index| {
            let action = self.part(Part::Key(index)).and_then(Value::action)?;
            Some((index, action?))
        };
        self.board.assignable().filter_map(action).collect()
    }

    /// Empty if the user gave no name.
    pub fn profile_name(&self, profile: u8) -> String {
        let name = self.wanted().get(Target::ProfileName(profile));
        name.and_then(Value::name).unwrap_or_default()
    }
}

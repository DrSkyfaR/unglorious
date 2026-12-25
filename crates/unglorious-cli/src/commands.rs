use std::{
    io::{ErrorKind, IsTerminal, Write},
    path::Path,
};

use gmmk_proto::{
    Action, Firmware, Frame, Invalid, KeyLight, Keymap, Latency, Layout, Level, Lighting, Slot,
    layout::side_lights, lighting::ColourChoice,
};
use hidraw_io::HidDevice;
use unglorious_core::{
    Access, Error, Found, Keyboard, Scope, Settings, Store,
    backup::Saved,
    find,
    report::{self, Request, System},
    sequence,
};

use crate::{
    args::{Args, Colour, Command, Paint},
    output, read, restore,
};

pub fn run(args: Args) -> Result<(), Error> {
    match args.command {
        Command::List => print(&output::keyboards(&find(
            hidraw_io::scan().map_err(Error::Device)?,
        ))),
        Command::Effects => print(&output::effects()),
        Command::Actions => print(&output::actions()),
        Command::Report {
            output,
            device,
            note,
            force,
        } => {
            let request = Request {
                devices: device,
                note,
            };
            write_report(&output, &request, force, args.dry_run)
        }
        // The requests are always the same, so no keyboard is needed to show them.
        Command::Read { all, .. } if args.dry_run => print(&read::requests(read::scope(all))),
        Command::Backup { .. } if args.dry_run => print(&read::requests(Scope::Backup)),
        Command::Restore { ref file, yes } => {
            if args.profile.is_some() || args.layer.is_some() {
                return Err(Error::Unknown(
                    "A backup is always restored for all profiles and layers. Leave out \
                     --profile and --layer."
                        .into(),
                ));
            }
            // A wrong file is noticed before any keyboard is looked for.
            let saved = Saved::load(file)?;
            restore::run(&Session::open(args)?, &saved, yes)
        }
        _ => Session::open(args)?.run(),
    }
}

fn write_report(path: &Path, request: &Request, force: bool, dry_run: bool) -> Result<(), Error> {
    let report = report::collect(&System::current(), request)?;
    if dry_run || path == Path::new("-") {
        print(&report.text)?;
        // Keeps the report clean when it is piped into a file. Unlike eprint,
        // this does not panic if nobody reads the hints.
        let hints = format!("\n{}", output::report(&report, None));
        let _ = std::io::stderr().write_all(hints.as_bytes());
        return Ok(());
    }
    report::save(&report.text, path, force).map_err(|error| match error {
        Error::Storage { source, .. } if source.kind() == ErrorKind::AlreadyExists => {
            Error::Unknown(format!(
                "{} already exists. Use --force to replace it, or --output for another name.",
                path.display()
            ))
        }
        Error::Storage { path, source } => Error::Unknown(format!(
            "The report could not be written to {}: {source}. Use --output for another place, \
             or --output - to print it.",
            path.display()
        )),
        error => error,
    })?;
    print(&output::report(&report, Some(path)))
}

/// Prints in one go. A closed pipe, as with `| head`, is not an error.
pub fn print(text: &str) -> Result<(), Error> {
    match std::io::stdout().write_all(text.as_bytes()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(Error::Device(error)),
        _ => Ok(()),
    }
}

/// One command for one keyboard. The store stays locked until the end, so two
/// of them never talk to the keyboard at the same time.
pub struct Session {
    pub args: Args,
    pub keyboard: Found,
    pub layout: Layout,
    pub firmware: Firmware,
    pub store: Store,
    pub settings: Settings,
}

impl Session {
    fn open(args: Args) -> Result<Self, Error> {
        let mut found = find(hidraw_io::scan().map_err(Error::Device)?);
        let models: Vec<_> = found.iter().filter_map(|f| f.model).collect();
        let twins = |f: &Found| models.iter().filter(|m| f.model == Some(m)).count() > 1;
        if found.iter().any(twins) {
            return Err(Error::Unknown(
                "Two keyboards of the same model are connected. They have no serial number, so \
                 their settings would get mixed up. Please unplug one."
                    .into(),
            ));
        }
        if let Some(port) = &args.port {
            found.retain(|f| f.node.port == *port);
        }
        found.retain(|f| f.model.is_some());
        let message = match found.len() {
            0 => "No supported keyboard found. See `unglorious list`.",
            1 => "",
            _ => "Several keyboards are connected. Choose one with --port, see `unglorious list`.",
        };
        let (Some(keyboard), true) = (found.pop(), message.is_empty()) else {
            return Err(Error::Unknown(message.into()));
        };
        let model = keyboard.model.expect("only known models are kept");
        let store = Store::open(model.product_id)?;
        let settings = store.load()?;
        Ok(Self {
            args,
            firmware: Firmware::new(model.product_id, keyboard.node.version),
            keyboard,
            layout: model.layout,
            store,
            settings,
        })
    }

    fn slot(&self) -> Result<Slot, Error> {
        let active = self.settings.active.unwrap_or_default();
        let profile = self.args.profile.unwrap_or(active.profile());
        let layer = self.args.layer.unwrap_or(active.layer());
        Ok(Slot::new(profile, layer)?)
    }

    fn run(mut self) -> Result<(), Error> {
        let slot = self.slot()?;
        let frames = match &self.args.command {
            Command::List
            | Command::Effects
            | Command::Actions
            | Command::Report { .. }
            | Command::Restore { .. } => {
                unreachable!("handled in run")
            }
            Command::Status => {
                return print(&output::status(&self.keyboard, &self.settings, self.layout));
            }
            Command::Read { all, remember } => {
                let (scope, remember) = (read::scope(*all), *remember);
                return read::show(self, scope, remember);
            }
            Command::Backup { file } => {
                let file = file.clone();
                return read::backup(&self, &file);
            }
            Command::Keys => {
                return print(&output::keys(self.layout));
            }
            Command::Light { .. } => self.light(slot)?,
            Command::Paint { .. } => self.paint(slot)?,
            Command::Bind { .. } | Command::Unbind { .. } => self.rebind(slot)?,
            Command::Profile { number } => {
                let slot = Slot::new(*number, self.args.layer.unwrap_or(1))?;
                self.settings.active = Some(slot);
                sequence::select(slot)
            }
            Command::Latency { millis } => self.latency(slot, *millis)?,
        };
        let slot = self.settings.active.unwrap_or(slot);
        self.write(slot, &frames)
    }

    fn latency(&mut self, slot: Slot, millis: u8) -> Result<Vec<Frame>, Error> {
        if !Latency::OFFERED.contains(&millis) {
            return Err(Invalid(format!("{millis} ms: use 2, 8 or 16")).into());
        }
        self.settings.slot_mut(slot).latency = Some(Latency::try_from(millis)?);
        if !self.firmware.takes_latency() {
            eprintln!(
                "note: firmware before 0017 probably ignores this. Fn+D changes the latency on \
                 the keyboard."
            );
        }
        let frames = sequence::options(&self.settings, slot)?;
        self.assume_options(slot);
        Ok(frames)
    }

    /// The options share a frame with the effect, so some values have to be sent.
    fn assume_options(&mut self, slot: Slot) {
        let assumed = self.settings.assume_options(slot);
        if !assumed.is_empty() {
            eprintln!(
                "note: this also sets values that are not known: {}",
                assumed.join(", ")
            );
        }
    }

    fn light(&mut self, slot: Slot) -> Result<Vec<Frame>, Error> {
        let Command::Light {
            effect,
            colour,
            brightness,
            speed,
        } = &self.args.command
        else {
            unreachable!()
        };
        let known = self.settings.slot(slot).and_then(|s| s.lighting.clone());
        let shown = self.settings.slot(slot).and_then(|s| s.shown());
        if known.is_none() && effect.is_none() {
            let present = match shown {
                None => format!("The present effect of {} is not known.", describe(slot)),
                Some(shown) => format!(
                    "Colour and speed of the present effect, {}, are not known.",
                    shown.effect.slug()
                ),
            };
            return Err(Error::Unknown(format!(
                "{present} Name an effect, for example `light static`."
            )));
        }
        let mut lighting = known.unwrap_or_else(|| Lighting {
            brightness: shown.map_or(100, |shown| shown.brightness.percent()),
            ..Default::default()
        });
        lighting.effect = effect.unwrap_or(lighting.effect);
        lighting.brightness = brightness.unwrap_or(lighting.brightness);
        lighting.speed = speed.unwrap_or(lighting.speed);
        if let Some(colour) = colour {
            let slug = lighting.effect.slug();
            match (colour, lighting.effect.colour_choice()) {
                (_, ColourChoice::None) => {
                    return Err(Invalid(format!("effect '{slug}' has no colour option")).into());
                }
                (Colour::Multi, ColourChoice::SingleOnly) => {
                    return Err(Invalid(format!("effect '{slug}' needs a single colour")).into());
                }
                (Colour::Multi, _) => lighting.colour = None,
                (Colour::Single(rgb), _) => lighting.colour = Some(*rgb),
            }
        }
        if speed.is_some() && self.firmware.has_fixed_speed(lighting.effect) {
            eprintln!(
                "note: the speed of '{}' is probably fixed in this firmware",
                lighting.effect.slug()
            );
        }
        let settings = self.settings.slot_mut(slot);
        settings.lighting = Some(lighting);
        settings.shown = None;
        self.assume_options(slot);
        self.settings.active = Some(slot);
        sequence::lighting(&self.settings, slot)
    }

    fn paint(&mut self, slot: Slot) -> Result<Vec<Frame>, Error> {
        let Command::Paint {
            colour,
            keys,
            brightness,
            overall,
            breathing,
            replace_colours,
        } = &self.args.command
        else {
            unreachable!()
        };
        let light = match colour {
            Paint::Off => None,
            Paint::Colour(colour) => Some(KeyLight {
                colour: *colour,
                brightness: *brightness,
                breathing: *breathing,
            }),
        };
        let mut leds = Vec::new();
        for name in keys {
            let all_keys = self.layout.keys().iter().filter_map(|key| key.led_index);
            match name.as_str() {
                "sides" => leds.extend(side_lights()),
                "all" => leds.extend(all_keys.chain(side_lights().iter().copied())),
                name => leds.push(
                    self.layout
                        .key(name)?
                        .led_index
                        .ok_or_else(|| Invalid(format!("'{name}' has no light")))?,
                ),
            }
        }
        let known = self
            .settings
            .slot(slot)
            .is_some_and(|s| s.key_lights.is_some());
        if !known && !replace_colours && !keys.iter().any(|name| name == "all") {
            return Err(Error::Unknown(format!(
                "Painting always writes all keys, and the present key colours of {} are not \
                 known. If they may be removed, use --replace-colours.",
                describe(slot)
            )));
        }
        let settings = self.settings.slot_mut(slot);
        let lights = settings.key_lights.get_or_insert_default();
        for led in leds {
            lights.set(self.layout, led, light)?;
        }
        let present = settings.key_brightness.unwrap_or(Level::MAX);
        settings.key_brightness = Some(overall.map_or(present, Level::from_percent));
        let hidden = settings.key_colours == Some(false);
        if hidden {
            settings.key_colours = Some(true);
            eprintln!("note: key colours were switched off, this switches them on");
            self.assume_options(slot);
        }
        self.settings.active = Some(slot);
        sequence::key_lights(&self.settings, self.layout, slot, hidden)
    }

    fn rebind(&mut self, slot: Slot) -> Result<Vec<Frame>, Error> {
        let (keys, action, replace): (Vec<&str>, Option<Action>, bool) = match &self.args.command {
            Command::Bind {
                key,
                action,
                replace_layer,
            } => (vec![key], Some(*action), *replace_layer),
            Command::Unbind { keys } => (keys.iter().map(String::as_str).collect(), None, false),
            _ => unreachable!(),
        };
        let known = self.settings.slot(slot).is_some_and(|s| s.keys.is_some());
        if !known && !replace {
            return Err(Error::Unknown(format!(
                "A key change always writes all keys, and the present ones of {} are not known. \
                 If the other keys may go back to their factory function, use `bind` with \
                 --replace-layer.",
                describe(slot)
            )));
        }
        let changed = self.settings.slot_mut(slot).keys.get_or_insert_default();
        for name in keys {
            let key = self.layout.key(name)?;
            Keymap::check_assignable(key)?;
            match action {
                Some(action) => changed.insert(key.index, action),
                None => changed.remove(&key.index),
            };
        }
        self.settings.active = Some(slot);
        sequence::keys(&self.settings, self.layout, self.firmware, slot)
    }

    pub fn connect(&self) -> Result<Keyboard<HidDevice>, Error> {
        if self.keyboard.access == Access::Denied {
            return Err(Error::Unknown(output::denied_hint()));
        }
        Keyboard::open(&self.keyboard)
    }

    fn write(self, slot: Slot, frames: &[Frame]) -> Result<(), Error> {
        if self.args.dry_run {
            return print(&output::frames(frames));
        }
        let mut keyboard = self.connect()?;
        let pending = self.store.prepare(&self.settings)?;
        with_progress("writing", |progress| keyboard.write(frames, progress))?;
        pending.commit()?;
        let effect = match &self.args.command {
            Command::Light { .. } => self.settings.slot(slot).and_then(|s| s.lighting.as_ref()),
            _ => None,
        };
        let effect = effect.map(|l| format!(": {}", output::lighting(l)));
        print(&format!(
            "done ({}){}\n",
            describe(slot),
            effect.unwrap_or_default()
        ))
    }
}

/// Shows steps on a terminal and cleans up the line afterwards.
pub fn with_progress<R>(name: &str, work: impl FnOnce(&mut dyn FnMut(usize, usize)) -> R) -> R {
    let terminal = std::io::stderr().is_terminal();
    let result = work(&mut |done, total| {
        if terminal {
            eprint!("\r{name} {done}/{total}");
            let _ = std::io::stderr().flush();
        }
    });
    if terminal {
        eprint!("\r\x1b[K");
    }
    result
}

pub fn describe(slot: Slot) -> String {
    format!("profile {}, layer {}", slot.profile(), slot.layer())
}

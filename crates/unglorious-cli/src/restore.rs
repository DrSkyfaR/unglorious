//! `restore`: writes back what is different from a backup, and checks it.

use std::io::{IsTerminal, Write};

use gmmk_proto::{Firmware, Layout};
use unglorious_core::{
    Error, Keyboard, Readable, Scope, Settings, Snapshot, Store,
    backup::Saved,
    remember,
    restore::{Plan, keep_own_macros, plan},
};

use crate::{
    commands::{Session, print, with_progress},
    output,
};

pub fn run(session: &Session, saved: &Saved, yes: bool) -> Result<(), Error> {
    let node = &session.keyboard.node;
    if (saved.vendor_id, saved.product_id) != (node.vendor_id, node.product_id) {
        return Err(Error::Unknown(format!(
            "The backup is from another model ({:04x}:{:04x}), not from this {} ({:04x}:{:04x}).",
            saved.vendor_id,
            saved.product_id,
            session.keyboard.name,
            node.vendor_id,
            node.product_id
        )));
    }
    if saved.firmware != node.version {
        eprintln!(
            "note: the backup was made with another firmware version, so check the result well"
        );
    }
    if session.args.dry_run {
        let plan = plan(saved, None, session.layout, session.firmware);
        return print(&format!(
            "{}{}\nThe keyboard was not read. A real run sends only what is different.\n",
            output::frames(&plan.frames),
            left_out(&plan)
        ));
    }
    let job = Job {
        saved,
        layout: session.layout,
        firmware: session.firmware,
        store: &session.store,
        settings: &session.settings,
    };
    job.run(&mut session.connect()?, |plan| {
        print(&describe(plan))?;
        if plan.frames.is_empty() || yes {
            return Ok(true);
        }
        ask()
    })
    .and_then(print)
}

struct Job<'a> {
    saved: &'a Saved,
    layout: Layout,
    firmware: Firmware,
    store: &'a Store,
    settings: &'a Settings,
}

impl Job<'_> {
    /// `confirm` sees the plan before anything is written.
    fn run<T: Readable>(
        &self,
        keyboard: &mut Keyboard<T>,
        confirm: impl FnOnce(&Plan) -> Result<bool, Error>,
    ) -> Result<&'static str, Error> {
        let live = read(keyboard).map_err(|error| match error {
            // Lost settings look like this too, see section 3 of the firmware document.
            Error::CannotRead(reason) => Error::Unknown(format!(
                "The keyboard does not answer as expected: {reason}. Nothing was written. If \
                 reading worked before, its settings may be damaged: run `unglorious light \
                 static`, then try again."
            )),
            error => error,
        })?;
        let work = self.plan(&live);
        if !confirm(&work)? {
            return Ok("Nothing was written.\n");
        }
        let real =
            |read: &Snapshot| self.updated(|settings| drop(remember(settings, read, self.layout)));
        if work.frames.is_empty() {
            // An earlier run may have stopped before it could store them.
            let settings = real(&live);
            if settings == *self.settings {
                return Ok("");
            }
            let stored = self.store.prepare(&settings)?.commit();
            stored.map_err(|error| match error {
                Error::NotRemembered { path, source } => Error::Storage { path, source },
                error => error,
            })?;
            return Ok("The settings stored on this computer were updated to match it.\n");
        }
        // Used if the keyboard cannot be read afterwards.
        let expected = self.updated(|settings| self.saved.remember(settings, self.layout));
        let mut pending = self.store.prepare(&expected)?;
        with_progress("writing", |progress| keyboard.write(&work.frames, progress))?;
        let now = match read(keyboard) {
            Ok(now) => now,
            Err(error) => {
                pending.commit()?;
                // The text of these two says that nothing was changed.
                let reason = match error {
                    Error::CannotRead(reason) | Error::ReadStopped(reason) => reason,
                    error => error.to_string(),
                };
                return Err(Error::Unknown(format!(
                    "Everything was sent, but it could not be checked: {reason}. \
                     Run the command again to compare."
                )));
            }
        };
        // If this does not work, the one with the expected values is ready.
        if let Ok(real) = self.store.prepare(&real(&now)) {
            pending = real;
        }
        let stored = pending.commit();
        let missing = self.plan(&now);
        if !missing.frames.is_empty() {
            return Err(Error::Unknown(format!(
                "The keyboard did not store everything:\n{}Run the command again.",
                list(&missing.changes)
            )));
        }
        stored?;
        Ok("Restored, and read back to check it.\n")
    }

    fn updated(&self, take_over: impl FnOnce(&mut Settings)) -> Settings {
        let mut settings = self.settings.clone();
        take_over(&mut settings);
        keep_own_macros(self.settings, &mut settings);
        settings
    }

    fn plan(&self, live: &Snapshot) -> Plan {
        plan(self.saved, Some(live), self.layout, self.firmware)
    }
}

fn read<T: Readable>(keyboard: &mut Keyboard<T>) -> Result<Snapshot, Error> {
    let snapshot = with_progress("reading", |progress| {
        keyboard.read(Scope::Everything, progress)
    })?;
    let contradictions = snapshot.contradictions();
    if contradictions.is_empty() {
        return Ok(snapshot);
    }
    Err(Error::ReadStopped(format!(
        "the answers of the keyboard contradict each other ({}). Switch the profile on the \
         keyboard and back",
        contradictions.join(", ")
    )))
}

fn list(lines: &[String]) -> String {
    lines.iter().map(|line| format!("  {line}\n")).collect()
}

fn left_out(plan: &Plan) -> String {
    if plan.left_out.is_empty() {
        return String::new();
    }
    format!("\nNot restored:\n{}", list(&plan.left_out))
}

fn describe(plan: &Plan) -> String {
    let mut out = if plan.frames.is_empty() {
        "The keyboard already has everything that can be restored.\n".into()
    } else {
        format!(
            "Different from the backup, will be written:\n{}",
            list(&plan.changes)
        )
    };
    out += &left_out(plan);
    if !plan.frames.is_empty() {
        out += "\nColour and speed of the effects are not in a backup and stay as they are.\n";
    }
    out
}

fn ask() -> Result<bool, Error> {
    if !std::io::stdin().is_terminal() {
        return Err(Error::Unknown(
            "Nothing was written. Use --yes to write without a question.".into(),
        ));
    }
    eprint!("\nWrite this now? Do not unplug the keyboard meanwhile. [y/N] ");
    let _ = std::io::stderr().flush();
    let mut answer = String::new();
    std::io::stdin()
        .read_line(&mut answer)
        .map_err(Error::Device)?;
    Ok(matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use gmmk_proto::{Lighting, Slot};
    use hidraw_io::Node;
    use unglorious_core::{backup, simulator::Simulator};

    use super::*;

    fn directory(name: &str) -> PathBuf {
        let name = format!("unglorious-restore-{name}-{}", std::process::id());
        std::env::temp_dir().join(name)
    }

    /// A backup of a keyboard where Caps Lock is Ctrl+Shift+T.
    fn saved() -> (Simulator, Saved) {
        let mut keyboard = Simulator::new();
        let stored = keyboard.slot(Slot::default());
        (stored.keymap[60], stored.keymap[180]) = (0xE3, 0x17);
        let node = Node {
            path: "/nonexistent/hidraw".into(),
            vendor_id: 0x320F,
            product_id: 0x5046,
            name: "test".into(),
            version: Some(7),
            port: "1".into(),
            collections: Vec::new(),
        };
        let snapshot = Keyboard::new(keyboard.clone())
            .read(Scope::Backup, |_, _| {})
            .unwrap();
        let document = backup::document(&snapshot, &node, Layout::Iso);
        (keyboard, Saved::parse(&document).unwrap())
    }

    /// Runs with the given answer to the question. Returns the stored settings too.
    fn run(
        name: &str,
        keyboard: Simulator,
        answer: bool,
    ) -> (Result<&'static str, Error>, Simulator, Settings) {
        let directory = directory(name);
        let store = Store::open_in(directory.clone(), 0x5046).unwrap();
        let mut settings = Settings::default();
        settings.slot_mut(Slot::default()).lighting = Some(Lighting {
            effect: gmmk_proto::Effect::Wave1,
            ..Default::default()
        });
        store.prepare(&settings).unwrap().commit().unwrap();
        let (_, saved) = saved();
        let mut keyboard = Keyboard::new(keyboard);
        let job = Job {
            saved: &saved,
            layout: Layout::Iso,
            firmware: Firmware::new(0x5046, Some(7)),
            store: &store,
            settings: &settings,
        };
        let result = job.run(&mut keyboard, |_| Ok(answer));
        let stored = store.load().unwrap();
        std::fs::remove_dir_all(directory).unwrap();
        (result, keyboard.into_transport(), stored)
    }

    #[test]
    fn nothing_is_written_without_a_yes() {
        let (result, keyboard, stored) = run("no", Simulator::new(), false);
        assert_eq!(result.unwrap(), "Nothing was written.\n");
        assert!(keyboard.writes().is_empty());
        assert!(stored.slot(Slot::default()).unwrap().keys.is_none());
    }

    #[test]
    fn a_yes_restores_and_remembers() {
        let (result, keyboard, stored) = run("yes", Simulator::new(), true);
        assert!(result.unwrap().starts_with("Restored"));
        assert!(keyboard.slots == saved().0.slots);
        let values = stored.slot(Slot::default()).unwrap();
        assert_eq!(values.keys.as_ref().unwrap().len(), 1);
        // The backup knows nothing about it, so what was known stays.
        assert!(values.lighting.is_some());
    }

    /// As after a run that stopped too early to store the settings.
    #[test]
    fn an_equal_keyboard_is_left_alone_but_remembered() {
        let (result, keyboard, stored) = run("equal", saved().0, true);
        assert!(result.unwrap().contains("were updated"));
        assert!(keyboard.writes().is_empty());
        let values = stored.slot(Slot::default()).unwrap();
        assert_eq!(values.keys.as_ref().unwrap().len(), 1);
        assert!(values.lighting.is_some());
    }

    #[test]
    fn a_full_disk_after_writing_does_not_lose_the_settings() {
        // The third file is the one with the values that were read back.
        std::fs::create_dir_all(directory("full").join("320f-5046.2.tmp")).unwrap();
        let (result, _, stored) = run("full", Simulator::new(), true);
        assert!(result.unwrap().starts_with("Restored"));
        assert!(stored.slot(Slot::default()).unwrap().keys.is_some());
    }

    #[test]
    fn a_missing_check_is_reported() {
        let mut keyboard = Simulator::new();
        // 49 requests of the first read and two frames.
        keyboard.silent_after = 51;
        let (result, _, stored) = run("silent", keyboard, true);
        let message = result.unwrap_err().to_string();
        assert!(message.contains("could not be checked"), "{message}");
        assert!(!message.contains("No setting was changed"), "{message}");
        assert!(stored.slot(Slot::default()).unwrap().keys.is_some());
    }

    #[test]
    fn damaged_settings_come_with_advice() {
        let mut keyboard = Simulator::new();
        keyboard
            .slots
            .iter_mut()
            .for_each(|slot| slot.record.fill(0xFF));
        let (result, keyboard, _) = run("damaged", keyboard, true);
        let message = result.unwrap_err().to_string();
        assert!(message.contains("light static"), "{message}");
        assert!(keyboard.writes().is_empty());
    }
}

//! An app with a simulated keyboard that does not wait, in a directory of its own.
#![allow(dead_code, reason = "each test file uses a part of this")]

use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::{Duration, Instant},
};

use gmmk_proto::{Effect, KeyLight, Lighting, Model, Rgb, Slot};
use unglorious_app::{
    App, Board, Editor, Known, Notice, State,
    demo::{DemoKeyboard, Scenario},
    device::{Host, Setup, Timing},
};
use unglorious_core::{LayerKeys, Settings, SlotSettings, Store, report::System};

pub const ORANGE: Rgb = Rgb(0xFF, 0x80, 0);
pub const BLUE: Rgb = Rgb(0, 0, 0xFF);

pub fn slot(profile: u8, layer: u8) -> Slot {
    Slot::new(profile, layer).unwrap()
}

pub fn light(colour: Rgb) -> Option<KeyLight> {
    Some(KeyLight {
        colour,
        brightness: 100,
        breathing: false,
    })
}

pub fn board(version: u16) -> Board {
    Board {
        model: Model::find(0x320F, 0x5046).unwrap(),
        version: Some(version),
    }
}

/// Everything about slot 1/1 is known: static orange.
pub fn known_settings() -> Settings {
    let mut settings = Settings::default();
    settings.active = Some(Slot::default());
    settings.caps_indicator = Some(true);
    *settings.slot_mut(Slot::default()) = SlotSettings {
        lighting: Some(Lighting {
            effect: Effect::Static,
            brightness: 100,
            speed: 50,
            colour: Some(ORANGE),
        }),
        win_lock: Some(false),
        key_colours: Some(true),
        key_lights: Some(gmmk_proto::KeyLights::default()),
        keys: Some(LayerKeys::new()),
        ..SlotSettings::default()
    };
    settings
}

/// Without a device, firmware 0007.
pub fn editor(settings: Settings) -> Editor {
    Editor::new(board(7), Known::from_file(settings))
}

pub struct Bench {
    pub app: App,
    pub keyboard: DemoKeyboard,
    pub directory: Directory,
}

pub struct Directory(pub PathBuf);

impl Directory {
    pub fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("unglorious-app-test-{}-{count}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn store(&self) -> Store {
        Store::open_in(self.0.clone(), 0x5046).unwrap()
    }

    pub fn settings(&self) -> Settings {
        self.store().load().unwrap()
    }

    pub fn save(&self, settings: &Settings) {
        self.store().prepare(settings).unwrap().commit().unwrap();
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn timing() -> Timing {
    Timing {
        poll: Duration::from_millis(5),
        lock: Duration::from_millis(300),
        settle: Duration::from_millis(60),
    }
}

pub fn start(host: Box<dyn Host>, directory: &Directory, timing: Timing) -> App {
    let setup = Setup {
        host,
        directory: directory.0.clone(),
        timing,
    };
    let system = System {
        root: directory.0.join("root"),
        settings: Some(directory.0.clone()),
        desktop: None,
        session: None,
    };
    App::with(setup, system, || {}).unwrap()
}

impl Bench {
    /// Slot 1/1 is static orange, as the file says.
    pub fn new(scenario: Scenario) -> Self {
        let directory = Directory::new();
        let mut settings = Settings::default();
        settings.slot_mut(Slot::default()).lighting = known_settings()
            .slot(Slot::default())
            .and_then(|s| s.lighting.clone());
        directory.save(&settings);
        Self::with(DemoKeyboard::new(scenario, 0.0), directory)
    }

    pub fn with(keyboard: DemoKeyboard, directory: Directory) -> Self {
        let host = Box::new(keyboard.host());
        let app = start(host, &directory, timing());
        Self {
            app,
            keyboard,
            directory,
        }
    }

    pub fn ready(scenario: Scenario) -> Self {
        let mut bench = Self::new(scenario);
        bench.until("ready", |app| app.status().state == State::Ready);
        bench
    }

    pub fn editor(&mut self) -> &mut Editor {
        self.app.editor_mut().unwrap()
    }

    /// All notices until the condition holds.
    #[track_caller]
    pub fn until(&mut self, what: &str, done: impl Fn(&App) -> bool) -> Vec<Notice> {
        let end = Instant::now() + Duration::from_secs(10);
        let mut notices = self.app.poll();
        while !done(&self.app) {
            assert!(
                Instant::now() < end,
                "not {what}: {:?} {notices:?}",
                self.app.status()
            );
            thread::sleep(Duration::from_millis(1));
            notices.extend(self.app.poll());
        }
        notices
    }

    /// Unplugs the cable, puts it back and waits until everything was read.
    #[track_caller]
    pub fn reconnect(&mut self) {
        self.keyboard.unplug();
        self.until("gone", |app| app.status().state == State::NoDevice);
        self.keyboard.plug_in();
        self.until("back", |app| app.status().state == State::Ready);
    }

    /// Lets the thread work on whatever is in the queue.
    pub fn idle(&mut self) -> Vec<Notice> {
        let mut notices = Vec::new();
        for _ in 0..60 {
            notices.extend(self.app.poll());
            thread::sleep(Duration::from_millis(2));
        }
        notices
    }

    /// Writes and waits for the end.
    #[track_caller]
    pub fn write(&mut self) -> Notice {
        self.app.write().unwrap();
        self.finish()
    }

    #[track_caller]
    pub fn finish(&mut self) -> Notice {
        // The state follows right after the result.
        let mut notices = self.until("written", |app| !app.is_writing());
        notices.extend(self.until("settled", |app| {
            !matches!(app.status().state, State::Writing(_))
        }));
        let is_result = |n: &Notice| matches!(n, Notice::Written { .. } | Notice::Failed(_));
        let mut results = notices.into_iter().filter(is_result);
        let result = results.next().unwrap();
        assert_eq!(results.next(), None);
        result
    }

    /// Commands that reached the keyboard since the last call, without reads.
    pub fn writes(&self) -> Vec<u8> {
        self.keyboard.with(|simulator| {
            let writes = simulator.writes();
            simulator.log.clear();
            assert_eq!(simulator.lost, [0u8; 0], "a frame came too early");
            writes
        })
    }
}

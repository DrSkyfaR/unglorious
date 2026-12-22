//! Plugs the simulator of the core in where a real keyboard would be.

use std::{
    io,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use gmmk_proto::{Effect, Frame, Model, ReadRequest, Slot, model::VENDOR_ID};
use hidraw_io::Node;
use unglorious_core::{
    Access, Error, Found, Readable, Transport,
    simulator::{Kind, Simulator},
};

use super::Scenario;
use crate::device::{Host, Link, Scan, Unsupported, UnsupportedReason};

const ISO: u16 = 0x5046;
const PORT: &str = "3-1.2";
/// Frames that still arrive before a simulated failure.
const FRAMES_BEFORE_FAILURE: usize = 2;
const PLUGGED_IN_AGAIN: Duration = Duration::from_secs(6);

struct World {
    simulator: Simulator,
    scenario: Scenario,
    version: u16,
    plugged: bool,
    /// Counts connections, like the numbers in sysfs.
    connection: u32,
    /// Frames until the failure of the scenario, `None` after it has happened.
    fuse: Option<usize>,
    /// Time of the unplugging that ends by itself.
    unplugged: Option<Instant>,
    /// How long a simulated millisecond takes. 0 in tests.
    pace: f64,
}

impl World {
    fn plug_in(&mut self) {
        self.plugged = true;
        self.unplugged = None;
        self.connection += 1;
        // It starts with what it has stored.
        self.simulator.in_use = None;
    }
}

/// Handle to the simulated keyboard, also while the app uses it.
#[derive(Clone)]
pub struct DemoKeyboard(Arc<Mutex<World>>);

impl DemoKeyboard {
    /// `pace` 1 takes as long as a real keyboard, 0 does not wait at all.
    pub fn new(scenario: Scenario, pace: f64) -> Self {
        let breaks = matches!(scenario, Scenario::UnplugDuringWrite | Scenario::WriteError);
        Self(Arc::new(Mutex::new(World {
            simulator: simulator(scenario),
            scenario,
            version: 0x0007,
            plugged: scenario != Scenario::NoDevice,
            connection: 1,
            fuse: breaks.then_some(FRAMES_BEFORE_FAILURE),
            unplugged: None,
            pace,
        })))
    }

    /// Behaves like firmware 0017, which takes latency and zones.
    pub fn with_new_firmware(self) -> Self {
        let mut world = self.world();
        world.version = 0x0017;
        world.simulator.keeps_zones_and_latency = false;
        for slot in Slot::all() {
            world.simulator.slot(slot).record[9] = 16;
        }
        drop(world);
        self
    }

    pub fn host(&self) -> DemoHost {
        DemoHost(self.clone())
    }

    fn world(&self) -> MutexGuard<'_, World> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Looks at the stored data or changes it, as keys on the keyboard would.
    pub fn with<R>(&self, work: impl FnOnce(&mut Simulator) -> R) -> R {
        work(&mut self.world().simulator)
    }

    pub fn unplug(&self) {
        self.world().plugged = false;
    }

    pub fn plug_in(&self) {
        self.world().plug_in();
    }

    /// The access rule was installed.
    pub fn allow_access(&self) {
        let mut world = self.world();
        if world.scenario == Scenario::NoPermission {
            world.scenario = Scenario::Normal;
        }
    }

    /// Lets a write fail after this many frames, with or without the cable.
    pub fn fail_after(&self, frames: usize, unplug: bool) {
        let mut world = self.world();
        world.fuse = Some(frames);
        world.scenario = if unplug {
            Scenario::UnplugDuringWrite
        } else {
            Scenario::WriteError
        };
    }
}

pub struct DemoHost(DemoKeyboard);

fn node(product_id: u16, version: u16, port: &str) -> Node {
    Node {
        // No such file: if a mistake ever led here, nothing could be opened.
        path: format!("/nonexistent/unglorious-demo-{port}").into(),
        vendor_id: VENDOR_ID,
        product_id,
        name: "Simulated keyboard".into(),
        version: Some(version),
        port: port.into(),
        collections: Vec::new(),
    }
}

fn found(node: Node, access: Access) -> Found {
    let model = Model::find(node.vendor_id, node.product_id);
    Found {
        name: model
            .map_or(node.name.as_str(), |model| model.name)
            .to_owned(),
        model,
        node,
        access,
    }
}

impl Host for DemoHost {
    fn fingerprint(&mut self) -> Vec<String> {
        let mut world = self.0.world();
        let is_over = |since: Instant| world.pace > 0.0 && since.elapsed() > PLUGGED_IN_AGAIN;
        if world.unplugged.is_some_and(is_over) {
            world.plug_in();
        }
        let connected = world.plugged.then(|| world.connection.to_string());
        connected.into_iter().collect()
    }

    fn scan(&mut self) -> io::Result<Scan> {
        let world = self.0.world();
        let mut scan = Scan::default();
        if !world.plugged {
            return Ok(scan);
        }
        let iso = |access, port| found(node(ISO, world.version, port), access);
        match world.scenario {
            Scenario::NoPermission => scan.keyboards.push(iso(Access::Denied, PORT)),
            Scenario::Bootloader => {
                let node = node(0xB046, 0x0100, PORT);
                scan.keyboards.push(found(node, Access::UpdateMode));
            }
            Scenario::Twins => {
                scan.keyboards.push(iso(Access::Ready, PORT));
                scan.keyboards.push(iso(Access::Ready, "3-1.4"));
            }
            Scenario::UnknownModel => {
                let node = node(0x50A1, 0x0102, PORT);
                scan.unsupported.push(Unsupported {
                    name: node.name,
                    vendor_id: node.vendor_id,
                    product_id: node.product_id,
                    version: node.version,
                    reason: UnsupportedReason::UnknownModel,
                });
            }
            _ => scan.keyboards.push(iso(Access::Ready, PORT)),
        }
        Ok(scan)
    }

    fn identity(&mut self, _: &Found) -> String {
        self.0.world().connection.to_string()
    }

    fn open(&mut self, _: &Found) -> Result<Link, Error> {
        let world = self.0.world();
        if !world.plugged {
            return Err(Error::Device(gone()));
        }
        Ok(Box::new(Cable {
            keyboard: self.0.clone(),
            connection: world.connection,
        }))
    }
}

/// `ENODEV`, as the kernel says it.
fn gone() -> io::Error {
    io::Error::from_raw_os_error(19)
}

/// One open connection. It ends when the keyboard is unplugged.
struct Cable {
    keyboard: DemoKeyboard,
    connection: u32,
}

impl Cable {
    fn world(&self) -> io::Result<MutexGuard<'_, World>> {
        let world = self.keyboard.world();
        if !world.plugged || world.connection != self.connection {
            return Err(gone());
        }
        Ok(world)
    }
}

impl Transport for Cable {
    fn send(&mut self, frame: &Frame) -> io::Result<()> {
        let mut world = self.world()?;
        match &mut world.fuse {
            Some(0) => {
                world.fuse = None;
                if world.scenario == Scenario::UnplugDuringWrite {
                    world.plugged = false;
                    world.unplugged = Some(Instant::now());
                    return Err(gone());
                }
                return Err(io::Error::from_raw_os_error(5));
            }
            Some(left) => *left -= 1,
            None => {}
        }
        world.simulator.send(frame)
    }

    fn pause(&mut self, duration: Duration) {
        let mut world = self.keyboard.world();
        world.simulator.pause(duration);
        let pace = world.pace;
        drop(world);
        if pace > 0.0 {
            thread::sleep(duration.mul_f64(pace));
        }
    }
}

impl Readable for Cable {
    fn request(&mut self, request: &ReadRequest) -> io::Result<()> {
        self.world()?.simulator.request(request)
    }

    fn answer(&mut self) -> io::Result<Vec<u8>> {
        self.world()?.simulator.answer()
    }
}

/// Firmware 0007 with some variety, so that there is something to see.
fn simulator(scenario: Scenario) -> Simulator {
    let mut simulator = Simulator::new();
    simulator.keeps_zones_and_latency = true;
    let effects = [
        Effect::Static,
        Effect::Wave1,
        Effect::Wave2,
        Effect::Spiral,
        Effect::Acid,
        Effect::Breathing,
        Effect::Static,
        Effect::Ripple,
        Effect::Trace,
    ];
    for (slot, effect) in Slot::all().zip(effects) {
        let stored = simulator.slot(slot);
        stored.record[2] = effect as u8;
        // Never written there, like on the real keyboard.
        stored.record[9] = 0xFF;
    }
    match scenario {
        Scenario::NoReadBack => simulator.kind = Kind::KeepsRequest,
        Scenario::Empty => {
            for slot in Slot::all().filter(|slot| *slot != Slot::default()) {
                simulator.slot(slot).record = [0xFF; 16];
            }
        }
        _ => {
            let stored = simulator.slot(Slot::default());
            for led in [22, 42, 61, 62, 63] {
                let record = usize::from(led % 40) * 5;
                let page = &mut stored.colours[usize::from(led / 40)];
                page[record..record + 5].copy_from_slice(&[0xFF, led, 0x1E, 0x90, 0xFF]);
            }
            // Caps Lock sends Escape.
            (stored.keymap[60], stored.keymap[180]) = (1, 0x29);
        }
    }
    simulator
}

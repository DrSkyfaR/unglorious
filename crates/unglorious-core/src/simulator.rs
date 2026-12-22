//! A keyboard that behaves as `gmmk-pro-firmware-behaviour.md` describes:
//! one pending command, one shared work buffer and slow erases. For tests and for
//! trying out the program. It has its own clock, so nothing here really waits.

use std::{io, time::Duration};

use crate::{Readable, Transport};
use gmmk_proto::{Frame, Keymap, Layout, REPORT_LEN, ReadRequest, Slot};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Documented,
    /// Acknowledges read commands but does not know them.
    KeepsRequest,
    /// Returns what was last written.
    OldBuffer,
    Zeros,
    /// Clears the marker but has no useful data.
    EmptyAnswer,
    Refuses,
    /// Has another order of values in the answer to 0x87.
    OtherTable,
}

/// Stored data of one slot.
#[derive(Clone, PartialEq, Debug)]
pub struct Stored {
    pub keymap: Vec<u8>,
    pub modes: Vec<u8>,
    pub colours: [Vec<u8>; 3],
    /// As in the answer to 0x87.
    pub record: [u8; 16],
    /// Bytes 8-17 of the effect frame.
    pub effect: Vec<u8>,
}

#[derive(Clone)]
pub struct Simulator {
    pub kind: Kind,
    /// Time of one sector erase in ms.
    pub erase: u64,
    pub active: Slot,
    pub slots: Vec<Stored>,
    pub macros: Vec<Vec<u8>>,
    pub caps: u8,
    /// Firmware before 0017 ignores zones and latency from the host.
    pub keeps_zones_and_latency: bool,
    /// Times at which a Caps Lock report arrives.
    pub led_reports: Vec<u64>,
    /// From this many reports on, nothing is answered any more.
    pub silent_after: usize,
    /// At this number of reports the user switches the slot.
    pub switch_after: usize,
    /// Command bytes in the order of arrival.
    pub log: Vec<u8>,
    /// Commands that were replaced before they were looked at.
    pub lost: Vec<u8>,
    pub now: u64,
    /// Effect, Win lock and overlay in use since `0x07` stored other ones for the
    /// active slot. `None` if the stored ones are in use.
    pub in_use: Option<[u8; 3]>,
    buffer: [u8; REPORT_LEN],
    /// Length of the last report from the host, whatever it was.
    length: usize,
    work: [u8; REPORT_LEN],
    pending: Option<[u8; 8]>,
    running: Option<([u8; 8], u64)>,
    last_slot: [u8; 2],
}

pub fn position(slot: Slot) -> usize {
    usize::from((slot.profile() - 1) * 3 + slot.layer() - 1)
}

impl Default for Simulator {
    fn default() -> Self {
        Self::new()
    }
}

impl Simulator {
    /// Factory settings of an ISO board.
    pub fn new() -> Self {
        let factory = Keymap::factory(Layout::Iso).frame(Slot::default());
        let slot = |slot: Slot| Stored {
            keymap: factory.as_bytes()[8..248].to_vec(),
            modes: vec![0; 240],
            colours: std::array::from_fn(|_| vec![0xFF; 200]),
            record: [
                slot.profile(),
                slot.layer(),
                2,
                0,
                1,
                0,
                20,
                20,
                0,
                16,
                0,
                0,
                0,
                0,
                0,
                0,
            ],
            effect: vec![0; 10],
        };
        Self {
            kind: Kind::Documented,
            erase: 45,
            active: Slot::default(),
            slots: Slot::all().map(slot).collect(),
            macros: vec![vec![0xFF; 248]; 256],
            caps: 0,
            keeps_zones_and_latency: false,
            led_reports: Vec::new(),
            silent_after: usize::MAX,
            switch_after: usize::MAX,
            log: Vec::new(),
            lost: Vec::new(),
            now: 0,
            in_use: None,
            buffer: [0; REPORT_LEN],
            length: 0,
            work: [0; REPORT_LEN],
            pending: None,
            running: None,
            last_slot: [0, 0],
        }
    }

    pub fn slot(&mut self, slot: Slot) -> &mut Stored {
        &mut self.slots[position(slot)]
    }

    /// Commands below 0x80 that arrived.
    pub fn writes(&self) -> Vec<u8> {
        self.log.iter().copied().filter(|c| *c < 0x80).collect()
    }

    /// The USB side: takes a report at once, however busy the rest is.
    fn receive(&mut self, bytes: &[u8; REPORT_LEN]) -> io::Result<()> {
        let command = bytes[1];
        if command >= 0x80 && self.kind == Kind::Refuses {
            self.log.push(command);
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        self.log.push(command);
        if self.log.len() == self.switch_after {
            self.active = Slot::new(3, 3).unwrap();
        }
        if command >= 0x80 && self.kind == Kind::OldBuffer {
            return Ok(());
        }
        self.buffer = *bytes;
        self.buffer[0] = 0;
        self.length = REPORT_LEN;
        if (2..0x80).contains(&command) {
            self.work = *bytes;
        }
        if command >= 0x80 || [3, 4, 6, 7].contains(&command) {
            self.last_slot = [bytes[2], bytes[3]];
        }
        let head = bytes[..8].try_into().unwrap();
        if let Some(replaced) = self.pending.replace(head) {
            self.lost.push(replaced[1]);
        }
        Ok(())
    }

    /// The main loop, one step per ms.
    fn tick(&mut self) {
        self.now += 1;
        if self.led_reports.contains(&self.now) {
            self.buffer[0] = 2;
            self.length = 1;
        }
        if let Some((head, end)) = self.running
            && self.now >= end
        {
            self.running = None;
            self.finish(head);
        }
        if self.running.is_none()
            && let Some(head) = self.pending.take()
        {
            let erases = match head[1] {
                1 => 4,
                3 => 5,
                6 if head[5] == 1 => 0,
                2..0x80 => 1,
                _ => 0,
            };
            // Longer than one poll, so that unfinished answers are seen too.
            let time = if head[1] >= 0x80 { 25 } else { 3 };
            self.running = Some((head, self.now + time + erases * self.erase));
        }
    }

    /// Uses the work buffer only now, after the erase.
    fn finish(&mut self, head: [u8; 8]) {
        let [_, command, a, b, _, page, level, _] = head;
        let slot = Slot::new(a, b);
        let work = self.work;
        match command {
            1 => {
                self.active = slot.unwrap();
                self.in_use = None;
            }
            2 => {
                if let Ok(slot) = Slot::new(self.last_slot[0], self.last_slot[1]) {
                    self.slot(slot).effect = work[8..18].to_vec();
                }
            }
            3 => {
                self.slot(slot.unwrap()).keymap = work[8..248].to_vec();
                self.in_use = None;
            }
            4 => self.slot(slot.unwrap()).modes = work[8..248].to_vec(),
            5 => self.macros[usize::from(a)] = work[8..].to_vec(),
            6 => {
                let stored = self.slot(slot.unwrap());
                if page == 0 {
                    // All pages share the sector that is erased now.
                    stored.colours[1..]
                        .iter_mut()
                        .for_each(|page| page.fill(0xFF));
                }
                stored.colours[usize::from(page)] = work[8..208].to_vec();
                if page == 2 {
                    stored.record[6] = level;
                }
            }
            7 => {
                self.caps = work[7];
                if slot == Ok(self.active) {
                    self.in_use = Some(self.values_in_use());
                }
                let values = if self.keeps_zones_and_latency { 1 } else { 3 };
                let record = &mut self.slot(slot.unwrap()).record;
                record[..2].copy_from_slice(&[a, b]);
                record[2..5].copy_from_slice(&work[4..7]);
                record[7..7 + values].copy_from_slice(&work[8..8 + values]);
            }
            _ => self.reply(head),
        }
    }

    fn values_in_use(&self) -> [u8; 3] {
        let stored = self.slots[position(self.active)].record;
        self.in_use.unwrap_or([stored[2], stored[3], stored[4]])
    }

    fn reply(&mut self, head: [u8; 8]) {
        let [_, command, a, b, _, page, ..] = head;
        if self.kind == Kind::KeepsRequest || self.log.len() >= self.silent_after {
            return;
        }
        let slot = |keyboard: &Self| keyboard.slots[position(Slot::new(a, b).unwrap())].clone();
        let data = match command {
            _ if self.kind == Kind::EmptyAnswer => vec![],
            0x81 => {
                let (profile, layer) = (self.active.profile(), self.active.layer());
                let [effect, win_lock, overlay] = self.values_in_use();
                vec![profile, layer, effect, win_lock, overlay, self.caps]
            }
            0x83 => slot(self).keymap,
            0x84 => slot(self).modes,
            0x85 => self.macros[usize::from(a)].clone(),
            0x86 => slot(self).colours[usize::from(page)].clone(),
            0x87 => {
                let mut data: Vec<u8> = self.slots.iter().flat_map(|s| s.record).collect();
                data.resize(151, 0);
                data[150] = self.caps;
                if self.kind == Kind::OtherTable {
                    let records = data.as_chunks_mut::<16>().0;
                    records.iter_mut().for_each(|record| record.swap(2, 3));
                }
                data
            }
            0x88 => vec![0, 0, 1],
            _ => return,
        };
        self.buffer[8..].fill(0);
        self.buffer[8..8 + data.len()].copy_from_slice(&data);
        self.buffer[4..8].fill(0);
    }
}

impl Transport for Simulator {
    fn send(&mut self, frame: &Frame) -> io::Result<()> {
        self.receive(frame.as_bytes())
    }

    fn pause(&mut self, duration: Duration) {
        for _ in 0..duration.as_millis() {
            self.tick();
        }
    }
}

impl Readable for Simulator {
    fn request(&mut self, request: &ReadRequest) -> io::Result<()> {
        self.receive(request.as_bytes())
    }

    fn answer(&mut self) -> io::Result<Vec<u8>> {
        if self.kind == Kind::Zeros {
            return Ok(vec![0; REPORT_LEN]);
        }
        Ok(self.buffer[..self.length].to_vec())
    }
}

//! Reads the parts of a HID report descriptor needed to pick an interface.

use std::collections::BTreeMap;

/// A top-level collection with its report sizes in data bytes, by report ID.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Collection {
    pub usage_page: u16,
    pub usage: u16,
    pub input: BTreeMap<u8, usize>,
    pub output: BTreeMap<u8, usize>,
    pub feature: BTreeMap<u8, usize>,
}

#[derive(Clone, Copy, Default)]
struct Globals {
    usage_page: u16,
    report_id: u8,
    size: u32,
    count: u32,
}

/// Parses a descriptor. Stops quietly at truncated data: a device with a broken
/// descriptor then simply does not match.
pub fn parse(descriptor: &[u8]) -> Vec<Collection> {
    let mut collections = Vec::new();
    let mut bits: [BTreeMap<u8, u64>; 3] = Default::default();
    let mut globals = Globals::default();
    let mut stack = Vec::new();
    let mut usage: Option<u32> = None;
    let mut depth = 0u32;
    let mut rest = descriptor;

    while let Some((&prefix, tail)) = rest.split_first() {
        if prefix == 0xFE {
            let Some(length) = tail.first().map(|n| usize::from(*n) + 2) else {
                break;
            };
            let Some(next) = tail.get(length..) else {
                break;
            };
            rest = next;
            continue;
        }
        let length = [0, 1, 2, 4][usize::from(prefix & 0x03)];
        let Some((data, next)) = tail.split_at_checked(length) else {
            break;
        };
        rest = next;
        let value = data
            .iter()
            .rev()
            .fold(0u32, |acc, byte| acc << 8 | u32::from(*byte));

        match prefix & 0xFC {
            0x04 => globals.usage_page = value as u16,
            0x74 => globals.size = value,
            0x84 => globals.report_id = value as u8,
            0x94 => globals.count = value,
            0xA4 => stack.push(globals),
            0xB4 => globals = stack.pop().unwrap_or(globals),
            // A four-byte usage carries its own page in the upper half.
            0x08 if usage.is_none() => {
                let page = u32::from(globals.usage_page) << 16;
                usage = Some(if length == 4 { value } else { page | value });
            }
            0xA0 => {
                if depth == 0 {
                    let full = usage.unwrap_or(0);
                    collections.push(Collection {
                        usage_page: (full >> 16) as u16,
                        usage: full as u16,
                        ..Default::default()
                    });
                }
                depth += 1;
                usage = None;
            }
            0xC0 => {
                depth = depth.saturating_sub(1);
                if depth == 0
                    && let Some(collection) = collections.last_mut()
                {
                    let [input, output, feature] = std::mem::take(&mut bits).map(to_bytes);
                    (collection.input, collection.output, collection.feature) =
                        (input, output, feature);
                }
                usage = None;
            }
            kind @ (0x80 | 0x90 | 0xB0) => {
                let table = &mut bits[match kind {
                    0x80 => 0,
                    0x90 => 1,
                    _ => 2,
                }];
                let bits = table.entry(globals.report_id).or_default();
                let more = u64::from(globals.size) * u64::from(globals.count);
                *bits = bits.saturating_add(more);
                usage = None;
            }
            _ => {}
        }
    }
    collections
}

fn to_bytes(bits: BTreeMap<u8, u64>) -> BTreeMap<u8, usize> {
    bits.into_iter()
        .map(|(id, n)| (id, n.div_ceil(8) as usize))
        .collect()
}

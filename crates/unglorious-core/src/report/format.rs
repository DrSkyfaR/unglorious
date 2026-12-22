//! The text of a report.

use std::{collections::BTreeMap, path::Path};

use gmmk_proto::{
    Model, Slot,
    model::{RECOVERY_VERSION, is_bootloader},
};
use hidraw_io::{Interface, NodeAccess, UsbDevice, clean, descriptor};

use super::{FORMAT_VERSION, NOTE_LENGTH, Request, System, known, plain};
use crate::{APP_NAME, keyboard::is_configuration, store};

macro_rules! line {
    ($out:ident, $($arg:tt)*) => {
        $out.push_str(&(format!($($arg)*) + "\n"))
    };
}

pub fn report(
    system: &System,
    request: &Request,
    devices: &[UsbDevice],
    missing: &[(u16, u16)],
) -> String {
    let mut out = String::new();
    line!(out, "{APP_NAME} report, format {FORMAT_VERSION}");
    line!(out, "tool version  {}", env!("CARGO_PKG_VERSION"));
    line!(out, "distribution  {}", plain(system.distribution()));
    let kernel = system.line("proc/sys/kernel/osrelease");
    line!(out, "kernel        {}", plain(kernel));
    line!(out, "desktop       {}", plain(system.desktop.clone()));
    line!(out, "session       {}", plain(system.session.clone()));
    let rule = match system.rule_directories() {
        found if found.is_empty() => "not installed".into(),
        found => format!("installed in {}", found.join(" and ")),
    };
    line!(out, "udev rule     {rule}");
    if let Some(note) = &request.note {
        line!(out, "\nnote");
        let note: String = note.chars().take(NOTE_LENGTH).collect();
        for text in note.lines() {
            line!(out, "  {}", clean(text, NOTE_LENGTH));
        }
    }
    if devices.is_empty() {
        line!(out, "\nNo Glorious device was found.");
    }
    for (vendor, product) in missing {
        line!(
            out,
            "\n{vendor:04X}:{product:04X} was asked for, but is not connected."
        );
    }
    for device in devices {
        describe(&mut out, system, device);
    }
    out
}

fn describe(out: &mut String, system: &System, device: &UsbDevice) {
    let (vendor, product) = (device.vendor_id, device.product_id);
    let name = match device.name.as_str() {
        "" => "(no name)",
        name => name,
    };
    let version = device
        .version
        .map_or_else(|| "unknown".into(), |v| format!("{v:04X}"));
    line!(out, "\n{vendor:04X}:{product:04X} {name}");
    line!(out, "  bcdDevice   {version}");
    line!(out, "  support     {}", support(device));
    line!(out, "  bootloader  {}", bootloader(device));
    if let Some(model) = Model::find(vendor, product) {
        stored(out, system.settings.as_deref(), model);
    }
    if device.interfaces.is_empty() {
        line!(out, "  no interfaces");
    }
    for interface in &device.interfaces {
        describe_interface(out, interface);
    }
}

fn support(device: &UsbDevice) -> String {
    let (vendor, product) = (device.vendor_id, device.product_id);
    if let Some(model) = Model::find(vendor, product) {
        let mut interfaces = device.interfaces.iter();
        let original = interfaces.any(|i| is_configuration(&descriptor::parse(&i.descriptor)));
        let note = if original {
            ""
        } else {
            ", but the settings interface of the original firmware is missing"
        };
        return format!("supported model {}{note}", model.name);
    }
    let known = known::find(vendor, product);
    let names: Vec<String> = known
        .iter()
        .map(|known| format!("{} ({})", known.name, known.kind))
        .collect();
    if names.is_empty() {
        "unknown device".into()
    } else if known.iter().all(|known| known.kind == "bootloader") {
        // The keyboard itself may well be supported.
        format!("firmware update mode of {}", names.join(" or "))
    } else {
        format!("known, not supported yet: {}", names.join(" or "))
    }
}

fn bootloader(device: &UsbDevice) -> &'static str {
    let (vendor, product) = (device.vendor_id, device.product_id);
    let model = Model::find(vendor, product);
    let known = known::find(vendor, product);
    let boot = known.iter().filter(|k| k.kind == "bootloader").count();
    if model.is_some() && device.version == Some(RECOVERY_VERSION) {
        "yes, waiting for a repair"
    } else if is_bootloader(vendor, product) || boot > 0 && boot == known.len() {
        "yes"
    } else if boot > 0 || known.is_empty() {
        "unknown"
    } else {
        "no"
    }
}

/// Names of effects, but never keys or macros: these can hold passwords.
fn stored(out: &mut String, directory: Option<&Path>, model: &Model) {
    let settings = match directory.map(|d| store::peek(d, model.product_id)) {
        Some(Ok(Some(settings))) => settings,
        Some(Ok(None)) => return line!(out, "  stored      nothing"),
        // The error text could quote the file.
        Some(Err(_)) => return line!(out, "  stored      the file cannot be read"),
        None => return line!(out, "  stored      unknown, no settings directory"),
    };
    let known = |known: bool| if known { "known" } else { "unknown" };
    line!(
        out,
        "  stored      active profile {}",
        known(settings.active.is_some())
    );
    for slot in Slot::all() {
        let Some(values) = settings.slot(slot) else {
            continue;
        };
        let effect = values.shown().map(|shown| shown.effect.slug());
        line!(
            out,
            "    profile {}, layer {}: effect {}, latency {}, key colours {}, keys {}",
            slot.profile(),
            slot.layer(),
            effect.unwrap_or("unknown"),
            known(values.latency.is_some()),
            known(values.key_lights.is_some()),
            known(values.keys.is_some())
        );
    }
}

fn describe_interface(out: &mut String, interface: &Interface) {
    let drivers = match interface.drivers.join(", ") {
        none if none.is_empty() => "none".into(),
        drivers => drivers,
    };
    line!(
        out,
        "  interface {:02X}, class {:02X}/{:02X}/{:02X}, driver {drivers}",
        interface.number,
        interface.class,
        interface.subclass,
        interface.protocol
    );
    match &interface.hidraw {
        None => line!(out, "    no hidraw node"),
        Some(node) => {
            let access = match node.access {
                NodeAccess::Ok => "ok".into(),
                NodeAccess::Denied => "denied".into(),
                NodeAccess::Failed(error) => format!("failed, {error}"),
            };
            line!(out, "    {}, access {access}", node.name);
        }
    }
    if interface.descriptor.is_empty() {
        return line!(out, "    no report descriptor");
    }
    for collection in descriptor::parse(&interface.descriptor) {
        let reports: String = [
            ("input", &collection.input),
            ("output", &collection.output),
            ("feature", &collection.feature),
        ]
        .into_iter()
        .map(|(kind, sizes)| report_sizes(kind, sizes))
        .collect();
        line!(
            out,
            "    collection {:04X}:{:04X}{reports}",
            collection.usage_page,
            collection.usage
        );
    }
    line!(out, "    descriptor, {} bytes", interface.descriptor.len());
    for bytes in interface.descriptor.chunks(16) {
        let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
        line!(out, "      {}", hex.join(" "));
    }
}

fn report_sizes(kind: &str, sizes: &BTreeMap<u8, usize>) -> String {
    let sizes = sizes.iter().map(|(id, bytes)| match id {
        0 => format!(", {kind} {bytes} bytes"),
        id => format!(", {kind} {id:02X} {bytes} bytes"),
    });
    sizes.collect()
}

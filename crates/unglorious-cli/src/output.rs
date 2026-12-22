use std::path::Path;

use gmmk_proto::{
    Action, Effect, Firmware, Frame, Keymap, Layout, Lighting, Slot, Zones, lighting::ColourChoice,
};
use unglorious_core::{APP_NAME, Access, Found, Settings, access, report};

macro_rules! line {
    ($out:ident, $($arg:tt)*) => {
        $out.push_str(&(format!($($arg)*) + "\n"))
    };
}

pub fn denied_hint() -> String {
    denied_hint_in(Path::new("/"))
}

fn denied_hint_in(root: &Path) -> String {
    let help = access::help(root);
    let what = if help.rule_installed {
        "The udev rule is installed, but not in use yet. Unplug the keyboard and plug it in \
         again, or run:"
    } else {
        "Install the udev rule once:"
    };
    format!(
        "No permission to configure the keyboard. {what}\n\n{}",
        help.command
    )
}

pub fn keyboards(found: &[Found]) -> String {
    let mut out = String::new();
    if found.is_empty() {
        line!(out, "No supported keyboard found.");
        line!(
            out,
            "Is yours connected? `unglorious report` collects what we need to add it."
        );
    }
    for keyboard in found {
        let node = &keyboard.node;
        let version = node
            .version
            .map_or("unknown".into(), |v| format!("{v:04x}"));
        let revision = keyboard.model.map_or(String::new(), |m| {
            format!(", hardware revision {}", m.hardware_revision)
        });
        line!(
            out,
            "{} ({:04x}:{:04x})",
            keyboard.name,
            node.vendor_id,
            node.product_id
        );
        line!(out, "  port      {}", node.port);
        line!(out, "  firmware  {version}{revision}");
        let access = match keyboard.access {
            Access::Ready => format!("ready ({})", node.path.display()),
            Access::Denied => "no permission".into(),
            Access::UpdateMode => "firmware update mode, will not be touched".into(),
            Access::OtherFirmware => "not the original firmware, not supported".into(),
        };
        line!(out, "  access    {access}");
    }
    if found.iter().any(|f| f.access == Access::Denied) {
        line!(out, "\n{}", denied_hint());
    }
    out
}

/// What to tell the user about a report. `path` is `None` if it was printed.
pub fn report(report: &report::Report, path: Option<&Path>) -> String {
    let mut out = String::new();
    match path {
        Some(path) => line!(out, "Report written to {}.", path.display()),
        None => line!(out, "This is the report."),
    }
    line!(out, "{}\n", report::CONTENTS);
    for (vendor, product) in &report.missing {
        line!(out, "{vendor:04X}:{product:04X} is not connected.\n");
    }
    if report.devices > 0 {
        line!(
            out,
            "Devices in the report: {}. Is yours missing? Find its id with `lsusb` and add it \
             with --device VID:PID.\n",
            report.devices
        );
    } else {
        line!(out, "No Glorious device was found.");
        if !report.others.is_empty() {
            line!(
                out,
                "These devices are connected, but not in the report. If yours is one of them, \
                 run this again with --device and its id:"
            );
        }
        for other in &report.others {
            let (vendor, product) = (other.vendor_id, other.product_id);
            line!(out, "  {vendor:04X}:{product:04X}  {}", other.name);
        }
        line!(out, "");
    }
    line!(out, "{}", report::next_step());
    out
}

pub fn effects() -> String {
    let mut out = String::new();
    for effect in Effect::ALL {
        let colours = match effect.colour_choice() {
            ColourChoice::None => "",
            ColourChoice::SingleOnly => "single colour",
            ColourChoice::SingleOrMulti => "single colour or multi",
        };
        line!(out, "{:<12} {colours}", effect.slug());
    }
    out
}

pub fn actions() -> String {
    let mut out = String::new();
    line!(out, "a, 1, f5, enter, arrowup, numpad7   a key");
    line!(out, "ctrl, shift, alt, altgr, meta       a modifier");
    line!(
        out,
        "ctrl+c, alt+f4, ctrl+shift+t        left modifiers and a key"
    );
    line!(out, "disabled                            nothing");
    line!(
        out,
        "usage:68                            HID usage in hex, 04-73"
    );
    for action in Action::named() {
        line!(out, "{action}");
    }
    out
}

pub fn keys(layout: Layout) -> String {
    let mut out = String::new();
    for key in layout.keys() {
        let note = if Keymap::check_assignable(key).is_err() {
            "  (fixed)"
        } else {
            ""
        };
        line!(out, "{}{note}", key.name);
    }
    out
}

pub fn lighting(light: &Lighting) -> String {
    let colour = match (light.effect.colour_choice(), light.colour) {
        (ColourChoice::None, _) => String::new(),
        (_, Some(colour)) => format!(", {colour}"),
        (ColourChoice::SingleOnly, None) => ", #FFFFFF".into(),
        (ColourChoice::SingleOrMulti, None) => ", multicolour".into(),
    };
    let slug = light.effect.slug();
    format!(
        "{slug}{colour}, brightness {} %, speed {} %",
        light.brightness, light.speed
    )
}

pub fn status(keyboard: &Found, settings: &Settings, layout: Layout) -> String {
    let mut out = String::new();
    let unknown = || String::from("unknown");
    let firmware = Firmware::new(keyboard.node.product_id, keyboard.node.version);
    // Sent with every effect, but older firmware keeps its own values.
    let doubt = if firmware.takes_latency() {
        ""
    } else {
        " (firmware before 0017 may use its own value)"
    };
    line!(out, "{}: settings stored by {APP_NAME}.", keyboard.name);
    line!(
        out,
        "Changes made elsewhere do not show up here. `unglorious read` asks the keyboard.\n"
    );
    let active = settings
        .active
        .map(|s| format!("profile {}, layer {}", s.profile(), s.layer()));
    line!(
        out,
        "active               {}",
        active.unwrap_or_else(unknown)
    );
    line!(
        out,
        "Caps Lock indicator  {}",
        settings.caps_indicator.map_or("unknown", on_off)
    );
    for slot in Slot::all() {
        let Some(known) = settings.slot(slot) else {
            continue;
        };
        line!(out, "\nprofile {}, layer {}", slot.profile(), slot.layer());
        let effect = known.lighting.as_ref().map(lighting).or_else(|| {
            let shown = known.shown?;
            let (slug, percent) = (shown.effect.slug(), shown.brightness.percent());
            Some(format!(
                "{slug}, brightness {percent} %, colour and speed unknown"
            ))
        });
        line!(out, "  effect      {}", effect.unwrap_or_else(unknown));
        let latency = known.latency.map(|l| format!("{} ms{doubt}", l.millis()));
        line!(out, "  latency     {}", latency.unwrap_or_else(unknown));
        if let Some(lock) = known.win_lock {
            line!(out, "  Win lock    {}", on_off(lock));
        }
        if let Some(zones) = known.zones {
            line!(out, "  lights      {}{doubt}", zones_text(zones));
        }
        if let Some(level) = known.key_brightness {
            line!(out, "  key colours at {} %", level.percent());
        }
        if known.key_colours == Some(false) {
            line!(out, "  key colours are not shown");
        }
        match &known.key_lights {
            None => line!(out, "  key colours unknown"),
            Some(lights) => {
                line!(out, "  key colours {}", lights.iter().count());
                for (led, light) in lights.iter() {
                    let breathing = if light.breathing { ", breathing" } else { "" };
                    let (name, colour) = (light_name(layout, led), light.colour);
                    line!(
                        out,
                        "    {name}: {colour} at {} %{breathing}",
                        light.brightness
                    );
                }
            }
        }
        match &known.keys {
            None => line!(out, "  keys        unknown"),
            Some(keys) => {
                line!(out, "  keys        {} changed", keys.len());
                for (index, action) in keys {
                    let name = layout.key_at(*index).map_or("?", |key| key.name.as_str());
                    line!(out, "    {name}: {action}");
                }
            }
        }
    }
    out
}

pub fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

pub fn zones_text(zones: Zones) -> &'static str {
    match zones {
        Zones::All => "all on",
        Zones::KeysOnly => "side lights off",
        Zones::SidesOnly => "side lights only",
    }
}

pub fn light_name(layout: Layout, led: u8) -> String {
    let key = layout.keys().iter().find(|k| k.led_index == Some(led));
    key.map_or_else(|| format!("side light {led}"), |key| key.name.clone())
}

pub fn frames(frames: &[Frame]) -> String {
    let mut out = String::new();
    for frame in frames {
        line!(
            out,
            "{:?}, then wait {} ms",
            frame.command(),
            frame.wait().as_millis()
        );
        out.push_str(&dump(frame.as_bytes()));
    }
    out
}

/// Rows of 16 bytes. Rows of zeros are left out, except the first.
pub fn dump(report: &[u8]) -> String {
    let mut out = String::new();
    for (row, bytes) in report.chunks(16).enumerate() {
        if row == 0 || bytes.iter().any(|b| *b != 0) {
            let hex: Vec<String> = bytes.iter().map(|b| format!("{b:02X}")).collect();
            line!(out, "  {:3}: {}", row * 16, hex.join(" "));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_access_is_explained_without_the_source_code() {
        let root = std::env::temp_dir().join(format!("unglorious-hint-{}", std::process::id()));
        let missing = denied_hint_in(&root);
        assert!(missing.contains("tee /etc/udev/rules.d/"));
        assert!(!missing.contains("packaging/"));

        let rules = root.join("usr/lib/udev/rules.d");
        std::fs::create_dir_all(&rules).unwrap();
        std::fs::write(rules.join(unglorious_core::UDEV_RULE), "").unwrap();
        let installed = denied_hint_in(&root);
        std::fs::remove_dir_all(&root).unwrap();
        assert!(installed.contains("plug it in again"));
        assert!(!installed.contains("tee"));
    }

    #[test]
    fn other_devices_are_offered_if_none_was_found() {
        let mut result = report::Report {
            text: String::new(),
            devices: 0,
            missing: Vec::new(),
            others: vec![report::Other {
                vendor_id: 0x093A,
                product_id: 0x2510,
                name: "Mouse".into(),
            }],
        };
        assert!(report(&result, None).contains("\n  093A:2510  Mouse\n"));
        result.devices = 1;
        assert!(!report(&result, None).contains("Mouse"));
    }
}

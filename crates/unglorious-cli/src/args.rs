use std::path::PathBuf;

use clap::{Parser, Subcommand, value_parser};
use gmmk_proto::{Action, Effect, Rgb};
use unglorious_core::report::DEFAULT_FILE;

const AFTER_HELP: &str = "Unofficial project, not affiliated with Glorious, LLC.";

#[derive(Parser)]
#[command(name = "unglorious", version, about = "Configure Glorious keyboards on Linux", after_help = AFTER_HELP)]
pub struct Args {
    /// Show the packets instead of sending them; nothing is read or saved
    #[arg(long, global = true)]
    pub dry_run: bool,
    /// Profile to change (default: the last one used)
    #[arg(long, short, global = true, value_parser = value_parser!(u8).range(1..=3))]
    pub profile: Option<u8>,
    /// Layer to change (default: the last one used)
    #[arg(long, short, global = true, value_parser = value_parser!(u8).range(1..=3))]
    pub layer: Option<u8>,
    /// USB port of the keyboard, if several are connected (see `list`)
    #[arg(long, global = true)]
    pub port: Option<String>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// List connected keyboards and check access
    List,
    /// Show the stored settings, without asking the keyboard
    Status,
    /// Read the settings from the keyboard and show them
    ///
    /// Needs a firmware that answers. This is tested with one harmless request first.
    /// Colour and speed of an effect cannot be read. With --profile or --layer only
    /// these are shown.
    Read {
        /// Also read key functions, key colours and macros
        #[arg(long)]
        all: bool,
        /// Store what was read, as if this program had written it
        #[arg(long)]
        remember: bool,
    },
    /// Save everything the keyboard tells about itself to a new file
    ///
    /// The file also holds all macros, so keep it private if you type passwords with
    /// them. `restore` writes it back.
    Backup { file: PathBuf },
    /// Write a backup back to the keyboard
    ///
    /// Reads the keyboard first, shows what is different and asks before it writes only
    /// that. Always covers all profiles and layers. Colour and speed of the effects are
    /// not part of a backup and stay as they are. With --dry-run the keyboard is not read,
    /// so all packets are shown.
    Restore {
        file: PathBuf,
        /// Write without asking
        #[arg(long, short)]
        yes: bool,
    },
    /// List all lighting effects
    Effects,
    /// List the key names of the keyboard
    Keys,
    /// List all actions a key can have
    Actions,
    /// Set the lighting effect; omitted options keep their value
    ///
    /// The first time, name an effect. Brightness then starts at 100, speed at 50.
    Light {
        effect: Option<Effect>,
        /// Colour like FF8000, or `multi`
        #[arg(long, short, value_parser = parse_colour)]
        colour: Option<Colour>,
        /// Percent
        #[arg(long, short, value_parser = value_parser!(u8).range(0..=100))]
        brightness: Option<u8>,
        /// Percent, higher is faster; the keyboard has 20 steps
        #[arg(long, short, value_parser = value_parser!(u8).range(0..=100))]
        speed: Option<u8>,
    },
    /// Colour single keys, `sides` or `all`
    Paint {
        /// Colour like FF8000, or `off`
        #[arg(value_parser = parse_paint)]
        colour: Paint,
        #[arg(required = true)]
        keys: Vec<String>,
        /// Percent
        #[arg(long, short, default_value_t = 100, value_parser = value_parser!(u8).range(0..=100))]
        brightness: u8,
        /// Common brightness of all key colours of the layer in percent
        #[arg(long, value_name = "PERCENT", value_parser = value_parser!(u8).range(0..=100))]
        overall: Option<u8>,
        #[arg(long)]
        breathing: bool,
        /// Allow removing key colours that are not known
        #[arg(long)]
        replace_colours: bool,
    },
    /// Change what a key does
    Bind {
        key: String,
        /// For example a, ctrl+shift+c, media:mute, disabled (see `actions`)
        action: Action,
        /// Allow replacing a layer whose present content is not known
        #[arg(long)]
        replace_layer: bool,
    },
    /// Give keys their factory function back
    Unbind {
        #[arg(required = true)]
        keys: Vec<String>,
    },
    /// Switch the keyboard to a profile, and to layer 1 unless --layer is given
    Profile {
        #[arg(value_parser = value_parser!(u8).range(1..=3))]
        number: u8,
    },
    /// Set the input latency of a profile and layer in ms: 2, 8 or 16
    Latency { millis: u8 },
    /// Write a report about a device that is unknown or does not work
    ///
    /// The report is a text file for you to read and pass on. Nothing is sent.
    Report {
        /// File to write, or - to print the report
        #[arg(long, short, value_name = "FILE", default_value = DEFAULT_FILE)]
        output: PathBuf,
        /// Also describe this device (see `lsusb`); can be repeated
        #[arg(long, value_name = "VID:PID", value_parser = parse_ids)]
        device: Vec<(u16, u16)>,
        /// What does not work, in your own words
        #[arg(long, value_name = "TEXT")]
        note: Option<String>,
        /// Replace the file if it exists
        #[arg(long)]
        force: bool,
    },
}

#[derive(Clone, Copy)]
pub enum Colour {
    Multi,
    Single(Rgb),
}

#[derive(Clone, Copy)]
pub enum Paint {
    Off,
    Colour(Rgb),
}

fn parse_colour(text: &str) -> Result<Colour, gmmk_proto::Invalid> {
    match text {
        "multi" => Ok(Colour::Multi),
        colour => colour.parse().map(Colour::Single),
    }
}

fn parse_paint(text: &str) -> Result<Paint, gmmk_proto::Invalid> {
    match text {
        "off" => Ok(Paint::Off),
        colour => colour.parse().map(Paint::Colour),
    }
}

fn parse_ids(text: &str) -> Result<(u16, u16), String> {
    let id = |digits: &str| {
        // from_str_radix would also accept a sign.
        let valid = digits.len() == 4 && digits.bytes().all(|b| b.is_ascii_hexdigit());
        valid.then(|| u16::from_str_radix(digits, 16).ok())?
    };
    text.split_once(':')
        .and_then(|(vendor, product)| Some((id(vendor)?, id(product)?)))
        .ok_or_else(|| "expected two hex numbers like 320F:5046".into())
}

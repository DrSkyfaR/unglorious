//! Command line. Everything but `--demo` is for tests and for pictures.

use std::{path::PathBuf, sync::OnceLock};

use clap::{Parser, ValueEnum};
use unglorious_app::{demo::Scenario, preferences::Preferences};

#[derive(Debug, Clone, Default, Parser)]
#[command(name = "unglorious-gui", version, about)]
pub struct Args {
    /// Use a simulated keyboard. Scenarios: normal, empty, no-device, unknown-model,
    /// no-permission, bootloader, twins, unplug, write-error, no-read-back
    #[arg(long, value_name = "SCENARIO", num_args = 0..=1, default_missing_value = "normal")]
    pub demo: Option<Scenario>,

    /// Save a picture of the window and quit. Only with the simulated keyboard
    #[arg(long, value_name = "FILE", requires = "demo")]
    pub screenshot: Option<PathBuf>,

    /// Page to show at the start
    #[arg(long, value_enum, default_value_t)]
    pub page: Page,

    /// Size of the window in logical pixels
    #[arg(long, value_name = "WIDTHxHEIGHT", value_parser = size)]
    pub size: Option<(u16, u16)>,

    /// Instead of the saved choice: desktop, light, dark
    #[arg(long, value_parser = ["desktop", "light", "dark"])]
    pub theme: Option<String>,

    /// Instead of the saved choice: desktop, en, de
    #[arg(long, value_parser = ["desktop", "en", "de"])]
    pub language: Option<String>,

    /// What is printed on the keys, instead of the saved choice: desktop, de, gb, us
    #[arg(long, value_parser = ["desktop", "de", "gb", "us"])]
    pub legends: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, ValueEnum)]
pub enum Page {
    #[default]
    Lighting,
    SingleKeys,
    Keys,
    Macros,
    Device,
    Report,
    Settings,
}

impl Args {
    /// Choices given here win over the saved ones.
    pub fn apply(&self, mut chosen: Preferences) -> Preferences {
        for (name, value) in [
            ("theme", &self.theme),
            ("language", &self.language),
            ("legends", &self.legends),
        ] {
            if let Some(value) = value {
                chosen.set(name, value);
            }
        }
        chosen
    }
}

fn size(text: &str) -> Result<(u16, u16), String> {
    let parts = text.split_once('x');
    let parts = parts.and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
    parts.ok_or_else(|| "use for example 1280x800".into())
}

static ARGS: OnceLock<Args> = OnceLock::new();

/// Qt makes the objects that need this, so it cannot be handed over.
pub fn args() -> &'static Args {
    ARGS.get_or_init(Args::parse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_lines() {
        let parse = |text: &str| Args::try_parse_from(text.split(' '));
        assert!(parse("x").unwrap().demo.is_none());
        assert_eq!(parse("x --demo").unwrap().demo, Some(Scenario::Normal));
        assert_eq!(parse("x --demo twins").unwrap().demo, Some(Scenario::Twins));
        assert!(parse("x --demo other").is_err());
        assert!(parse("x --screenshot a.png").is_err(), "a real keyboard");
        let args = parse("x --demo --size 900x600 --page single-keys --theme light").unwrap();
        assert_eq!((args.size, args.page), (Some((900, 600)), Page::SingleKeys));
    }
}

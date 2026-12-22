//! Choices about the app itself. They are not part of the keyboard settings.

use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

/// Follows the desktop, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Theme {
    #[default]
    Desktop,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Motion {
    #[default]
    Desktop,
    Full,
    Reduced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "desktop")]
    Desktop,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "de")]
    German,
}

/// What is printed on the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Legends {
    /// After the language of the desktop.
    #[default]
    #[serde(rename = "desktop")]
    Desktop,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "gb")]
    British,
    #[serde(rename = "us")]
    American,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub theme: Theme,
    pub language: Language,
    pub motion: Motion,
    pub legends: Legends,
}

impl Preferences {
    /// Changes one choice by the names of the file. False if there is no such one.
    pub fn set(&mut self, name: &str, value: &str) -> bool {
        let Ok(mut all) = serde_json::to_value(&*self) else {
            return false;
        };
        let Some(entry) = all.get_mut(name) else {
            return false;
        };
        *entry = value.into();
        let changed = serde_json::from_value(all).map(|new| *self = new);
        changed.is_ok()
    }

    /// `$XDG_CONFIG_HOME/unglorious/app.json` or the same below `~/.config`.
    pub fn file() -> Option<PathBuf> {
        let absolute = |name| {
            let path = env::var_os(name).map(PathBuf::from);
            path.filter(|path| path.is_absolute())
        };
        let base = absolute("XDG_CONFIG_HOME")
            .or_else(|| absolute("HOME").map(|home| home.join(".config")));
        base.map(|base| base.join("unglorious/app.json"))
    }

    /// Nothing in here is worth an error: a damaged file means the defaults.
    pub fn load(path: &Path) -> Self {
        let text = fs::read(path).unwrap_or_default();
        serde_json::from_slice(&text).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(self)?)?;
        fs::rename(temporary, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_and_loaded() {
        let directory = env::temp_dir().join(format!("unglorious-prefs-{}", std::process::id()));
        let path = directory.join("deep/app.json");
        assert_eq!(Preferences::load(&path), Preferences::default());
        let chosen = Preferences {
            theme: Theme::Light,
            language: Language::German,
            motion: Motion::Reduced,
            legends: Legends::British,
        };
        chosen.save(&path).unwrap();
        assert_eq!(Preferences::load(&path), chosen);
        let mut other = chosen.clone();
        assert!(other.set("theme", "dark"));
        assert_eq!(other.theme, Theme::Dark);
        assert!(!other.set("theme", "pink") && !other.set("size", "1"));
        fs::write(&path, r#"{ "theme": "dark", "new": 1 }"#).unwrap();
        assert_eq!(Preferences::load(&path).theme, Theme::Dark);
        fs::write(&path, "{").unwrap();
        assert_eq!(Preferences::load(&path), Preferences::default());
        fs::remove_dir_all(directory).unwrap();
    }
}

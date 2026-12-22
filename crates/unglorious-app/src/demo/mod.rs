//! A simulated keyboard, for `--demo` and for tests. Nothing here can reach a
//! real device or the files of the user.

mod host;
mod tree;

pub use host::{DemoHost, DemoKeyboard};
pub(crate) use tree::Directory;

/// Which situation is simulated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scenario {
    #[default]
    Normal,
    /// Settings, keys and colours were never written.
    Empty,
    NoDevice,
    UnknownModel,
    NoPermission,
    Bootloader,
    Twins,
    /// The cable is pulled during the first write and comes back later.
    UnplugDuringWrite,
    /// The first write fails, the next one works.
    WriteError,
    NoReadBack,
}

impl Scenario {
    pub const ALL: [(&'static str, Self); 10] = [
        ("normal", Self::Normal),
        ("empty", Self::Empty),
        ("no-device", Self::NoDevice),
        ("unknown-model", Self::UnknownModel),
        ("no-permission", Self::NoPermission),
        ("bootloader", Self::Bootloader),
        ("twins", Self::Twins),
        ("unplug", Self::UnplugDuringWrite),
        ("write-error", Self::WriteError),
        ("no-read-back", Self::NoReadBack),
    ];

    pub fn name(self) -> &'static str {
        let mut all = Self::ALL.into_iter();
        all.find(|(_, other)| *other == self)
            .map_or("", |(name, _)| name)
    }
}

impl std::str::FromStr for Scenario {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let found = Self::ALL.into_iter().find(|(name, _)| *name == text);
        found.map(|(_, scenario)| scenario).ok_or_else(|| {
            let names: Vec<&str> = Self::ALL.iter().map(|(name, _)| *name).collect();
            format!(
                "unknown scenario '{text}', use one of: {}",
                names.join(", ")
            )
        })
    }
}

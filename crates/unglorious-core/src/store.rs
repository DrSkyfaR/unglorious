//! Keeps the settings of each keyboard as a JSON file. Only the user can read it:
//! macros can hold passwords.

use std::{
    env,
    fs::{self, File, Permissions, TryLockError},
    io::{self, Write},
    os::unix::fs::{OpenOptionsExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::{Duration, Instant},
};

use serde::{Serialize, de::DeserializeOwned};

use crate::{Error, Settings};

/// A write of all nine slots with its checks takes less.
const LOCK_WAIT: Duration = Duration::from_secs(90);
const LOCK_POLL: Duration = Duration::from_millis(50);
/// Mode of all files with settings.
const ONLY_USER: u32 = 0o600;

/// Where settings are kept: `$XDG_DATA_HOME/unglorious` or
/// `~/.local/share/unglorious`.
pub fn directory() -> Option<PathBuf> {
    let absolute = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    absolute("XDG_DATA_HOME")
        .or_else(|| absolute("HOME").map(|home| home.join(".local/share")))
        .map(|base| base.join("unglorious"))
}

fn file(directory: &Path, product_id: u16) -> PathBuf {
    directory.join(format!("320f-{product_id:04x}.json"))
}

fn read(path: &Path) -> io::Result<Option<Settings>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Reads without a lock and without creating anything. `None` if nothing is
/// stored. Files are replaced in one step, so this never sees half of one.
pub fn peek(directory: &Path, product_id: u16) -> io::Result<Option<Settings>> {
    read(&file(directory, product_id))
}

/// Settings file of one keyboard model, locked while this value lives.
#[derive(Debug)]
pub struct Store {
    path: PathBuf,
    _lock: File,
    prepared: AtomicU32,
}

impl Store {
    /// Uses [`directory`].
    pub fn open(product_id: u16) -> Result<Self, Error> {
        let directory = directory().ok_or_else(|| Error::Storage {
            path: "HOME".into(),
            source: io::Error::new(io::ErrorKind::NotFound, "is not set"),
        })?;
        Self::open_in(directory, product_id)
    }

    pub fn open_in(directory: PathBuf, product_id: u16) -> Result<Self, Error> {
        let end = Instant::now() + LOCK_WAIT;
        Self::open_while(directory, product_id, || Instant::now() < end)
    }

    /// Waits for the lock as long as `wait` says so, then gives [`Error::Busy`].
    pub fn open_while(
        directory: PathBuf,
        product_id: u16,
        mut wait: impl FnMut() -> bool,
    ) -> Result<Self, Error> {
        let path = file(&directory, product_id);
        let failed = |source| Error::Storage {
            path: path.clone(),
            source,
        };
        fs::create_dir_all(&directory).map_err(failed)?;
        let lock = File::create(path.with_extension("lock")).map_err(failed)?;
        loop {
            match lock.try_lock() {
                Ok(()) => {
                    let store = Self {
                        path,
                        _lock: lock,
                        prepared: AtomicU32::new(0),
                    };
                    // Versions up to 0.1 let everybody read them. A file that is
                    // missing, or that cannot be changed, is no reason to stop.
                    for path in [&store.path, &store.note()] {
                        let _ = fs::set_permissions(path, Permissions::from_mode(ONLY_USER));
                    }
                    return Ok(store);
                }
                Err(TryLockError::Error(source)) => return Err(failed(source)),
                Err(TryLockError::WouldBlock) if !wait() => return Err(Error::Busy),
                Err(TryLockError::WouldBlock) => thread::sleep(LOCK_POLL),
            }
        }
    }

    /// A missing file means that nothing is known yet. A damaged file is an
    /// error, so that it is not replaced by accident.
    pub fn load(&self) -> Result<Settings, Error> {
        let settings = read(&self.path).map_err(|error| self.error(error))?;
        Ok(settings.unwrap_or_default())
    }

    /// Writes the new settings next to the old ones. Do this before changing
    /// the keyboard, so that a full disk is noticed in time.
    pub fn prepare(&self, settings: &Settings) -> Result<Pending, Error> {
        self.prepare_at(self.path.clone(), settings)
    }

    /// Each one has a file of its own, so a failure never damages another one.
    fn prepare_at(&self, path: PathBuf, content: &impl Serialize) -> Result<Pending, Error> {
        let number = self.prepared.fetch_add(1, Ordering::Relaxed);
        let pending = Pending {
            temporary: self.path.with_extension(format!("{number}.tmp")),
            path,
        };
        let write = || {
            let mut options = File::options();
            let options = options.write(true).create(true).truncate(true);
            let mut file = options.mode(ONLY_USER).open(&pending.temporary)?;
            // One that a crash left behind keeps its old mode.
            file.set_permissions(Permissions::from_mode(ONLY_USER))?;
            file.write_all(&serde_json::to_vec_pretty(content)?)?;
            file.sync_all()
        };
        write().map_err(|error| self.error(error))?;
        Ok(pending)
    }

    fn note(&self) -> PathBuf {
        self.path.with_extension("unfinished.json")
    }

    /// Notes what is about to be sent, so that the next start knows about a write
    /// that never ended.
    pub fn begin(&self, write: &impl Serialize) -> Result<(), Error> {
        let pending = self.prepare_at(self.note(), write)?;
        pending.commit().map_err(|error| match error {
            // Nothing was sent yet.
            Error::NotRemembered { path, source } => Error::Storage { path, source },
            other => other,
        })
    }

    /// The note of an unfinished write. A damaged one is worth nothing.
    pub fn unfinished<T: DeserializeOwned>(&self) -> Option<T> {
        serde_json::from_slice(&fs::read(self.note()).ok()?).ok()
    }

    /// Everything of the last write has arrived, or nobody wants it any more.
    pub fn finish(&self) {
        // One that stays only offers the same changes again.
        let _ = fs::remove_file(self.note());
    }

    fn error(&self, source: io::Error) -> Error {
        Error::Storage {
            path: self.path.clone(),
            source,
        }
    }
}

/// Settings that are written but not yet valid. Dropping them removes them.
#[must_use]
#[derive(Debug)]
pub struct Pending {
    temporary: PathBuf,
    path: PathBuf,
}

impl Pending {
    /// Call this after the keyboard was changed.
    pub fn commit(self) -> Result<(), Error> {
        fs::rename(&self.temporary, &self.path).map_err(|source| Error::NotRemembered {
            path: self.path.clone(),
            source,
        })
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        // Already gone after a commit.
        let _ = fs::remove_file(&self.temporary);
    }
}

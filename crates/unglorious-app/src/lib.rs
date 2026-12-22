//! Everything the graphical app does, without a toolkit.
//!
//! - [`App`] belongs to the thread of the interface. Call [`App::poll`] whenever
//!   the `notify` function was called, then show [`App::status`] and
//!   [`App::editor`] again.
//! - [`Editor`] holds what the keyboard has, as far as known, and the changes on
//!   top. Nothing it does reaches the keyboard before [`App::write`].
//! - [`device`] works with the keyboard on a thread of its own.
//! - [`demo`] is a simulated keyboard.
//!
//! Texts are English. The interface translates them, or matches on the types.

mod app;
pub mod catalog;
mod changes;
pub mod demo;
pub mod device;
mod draft;
mod editor;
mod exchange;
mod failure;
mod history;
pub mod keycodes;
mod known;
mod local;
mod plan;
pub mod preferences;
mod value;

pub use app::{App, Notice, Refused};
pub use changes::{Change, Changes, SlotChanges};
pub use device::{Connected, Phase, Progress, ReadBack, State, Status};
pub use draft::{Draft, Need, Unfinished};
pub use editor::{DEFAULT_DELAY, Editor, NAME_LENGTH, Recorder};
pub use exchange::{ExchangeError, FORMAT_VERSION, Imported};
pub use failure::Failure;
pub use known::{Board, Field, Known, Origin, Source};
pub use local::Local;
pub use plan::{Assumed, Plan, Refusal};
pub use unglorious_core::access::AccessHelp;
pub use value::{Group, Part, Target, Value};

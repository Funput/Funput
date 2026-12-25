//! The settings a desktop shell persists, and where it keeps them.

mod combo;
mod english;
mod hotkeys;
mod io;
mod method;
mod model;
mod onsets;
pub mod path;

pub use combo::{KeyCombo, NO_KEY};
pub use english::EnglishLevel;
pub use hotkeys::{FlipHotkey, Hotkey};
pub use method::{Method, ToneStyle};
pub use model::{ExcludedApp, Settings, Shortcut};
pub use onsets::{ExtraOnsetLetters, OnsetLetter};

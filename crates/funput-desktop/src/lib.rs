//! Platform-agnostic logic for desktop "hook + inject" input shells.
//!
//! A global-hook shell (Windows `WH_KEYBOARD_LL`, or any host that intercepts raw
//! key events and types text back) only differs from the others in *how* it reads
//! keys and *how* it injects text. The decisions in between — what a key means and
//! what to emit for a [`funput_engine::ImeResult`] — are pure and live here so they
//! can be unit tested without any OS APIs. This mirrors the model in `funput-term`'s
//! `result_bytes`, but produces a host-neutral plan instead of terminal bytes.
//!
//! Two pure concerns: `key` (what a keystroke means — [`classify`] over a
//! [`KeyEvent`]) and `inject` (what to emit — [`plan_inject`] into an [`InjectPlan`]).
//!
//! `layout` is a third: whether the keyboard layout under the caret is one
//! Vietnamese can be typed on at all, decided from the handle the host hands it.
//!
//! `caret` says what a shell knows about where the caret landed after it moved
//! without typing — see [`Caret`].
//!
//! `retone` adds the one piece of state such a shell needs: a [`CommittedTail`]
//! shadow of the text it has typed, which stands in for the document it cannot read
//! when Backspace should re-open a finished word, and [`undo_shortcut`] reads it
//! to take back a gõ tắt expansion.

//! `shell` then holds the state those decisions are made against — the engine,
//! the shadow, the settings, and which app is focused — as a plain struct the
//! platform owns and can unit-test.
//!
//! `shortcut_book` is the gõ tắt table as a window lists, searches and edits it, and
//! `trial` types into a piece of text the way the hook types into an app.
//!
//! `field` composes Vietnamese inside one of Funput's own text fields, which the
//! hook cannot reach — see [`FieldComposer`].
//!
//! `access_keys` decides which keys skip composition altogether because a bare
//! Alt tap handed them to the app's menus — see [`AccessKeys`].

mod access_keys;
mod caret;
mod field;
mod inject;
mod key;
mod layout;
mod retone;
mod shell;
mod shortcut_book;
mod shortcut_undo;
mod trial;

pub use access_keys::AccessKeys;
pub use caret::Caret;
pub use field::{Change, FieldComposer, FieldEdit, FieldUndo, FieldView};
pub use funput_engine::{ImeResult, KeySource};
pub use inject::{InjectPlan, plan_inject};
pub use key::{KeyEvent, KeyKind, Mods, TriggerKey, classify};
pub use layout::is_foreign_layout;
pub use retone::{CommittedTail, Removed};
pub use shell::ShellState;
pub use shell::shortcuts::{ShortcutNote, shortcut_notes};
pub use shortcut_book::{History, Line, Shelf, ShortcutBook, Step, fold, locate};
pub use shortcut_undo::{track_expansion, undo_shortcut};
pub use trial::Trial;

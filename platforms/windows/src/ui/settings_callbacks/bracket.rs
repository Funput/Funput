//! Settings → Cách gõ → `[`/`]` as vowels in Advanced Telex.
//!
//! Rust is the source of truth. A click writes the switch, then [`show`] pushes
//! the saved value back so the caption and the toggle cannot drift.

use slint::ComponentHandle;

use crate::shared::commands;
use crate::{BracketVowelsState, SettingsWindow};

pub(super) fn wire(window: &SettingsWindow) {
    let state = window.global::<BracketVowelsState>();
    let weak = window.as_weak();
    state.on_set_enabled(move |on| {
        commands::set_bracket_vowels(on);
        if let Some(window) = weak.upgrade() {
            show(&window, on);
        }
    });
}

/// Show whether `[` and `]` are still Advanced Telex vowels.
pub(in crate::ui) fn show(window: &SettingsWindow, on: bool) {
    window.global::<BracketVowelsState>().set_enabled(on);
}

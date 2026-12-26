//! The persisted settings document. Field names and defaults are the on-disk
//! contract: every `rename_all`/`default`/`skip_serializing_if` below is what an
//! existing `settings.json` was written with, so none of them may change casually.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{ExtraOnsetLetters, FlipHotkey, Hotkey, KeyCombo, Method, ToneStyle};

/// One entry of the removed "always English" list. Kept only so a `settings.json`
/// or an exported config written before the per-app memory existed still decodes —
/// each `id` is migrated into [`Settings::app_language_memory`] as English.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExcludedApp {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Shortcut {
    pub trigger: String,
    pub expansion: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub method: Method,
    #[serde(default = "legacy_tone_style_default")]
    pub tone_style: ToneStyle,
    pub enabled: bool,
    pub smart_restore: bool,
    pub eager_restore: bool,
    #[serde(default)]
    pub spell_check: bool,
    #[serde(default)]
    pub auto_capitalize: bool,
    /// Letters admitted as initial consonants beyond Vietnamese spelling (`zô`, `fải`,
    /// `wá`, `jờ`), chosen one by one. Defaults to **none**, including for a file
    /// written before this field existed — that is how Funput spelled then, and
    /// admitting one also lets English with a Vietnamese rhyme compose (`fast` → `fát`).
    #[serde(default)]
    pub extra_onsets: ExtraOnsetLetters,
    pub toggle_hotkey: Hotkey,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub toggle_combo: Option<KeyCombo>,
    #[serde(default)]
    pub flip_hotkey: FlipHotkey,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flip_combo: Option<KeyCombo>,
    /// Whether a lone Ctrl tap seals the word being composed as shown. Defaults to
    /// **on**, including for a file written before this field existed: the tap did
    /// nothing until now, a stray one costs a Backspace to re-open the word, and
    /// the users who expect it from UniKey would never look for a switch.
    #[serde(default = "default_true")]
    pub ctrl_seals_word: bool,
    pub launch_at_login: bool,
    pub has_completed_onboarding: bool,
    /// Per-app VI/EN memory, keyed by the platform's app id (on Windows, the
    /// lowercased exe name). An app is here only because the user toggled inside
    /// it; an absent id means "no opinion" and the auto-switch leaves the global
    /// state alone. A `BTreeMap` so the pretty-printed file has a stable key
    /// order — this is rewritten on every focus change that flips VI/EN.
    #[serde(default)]
    pub app_language_memory: BTreeMap<String, bool>,
    /// Whether the memory above is in play. Off, the map is read-only history:
    /// nothing new is written, nothing remembered is replayed, and every app
    /// follows the global switch. The entries stay, so turning it back on gives
    /// the user their pins back rather than a blank slate. Defaults to **on**,
    /// including for a file written before this field existed — that is how
    /// Funput behaved when it was written.
    #[serde(default = "default_true")]
    pub app_language_memory_enabled: bool,
    /// How many one-time repairs of this document have been applied — see
    /// [`Settings::repair`]. A file written before the field existed reads as `0`,
    /// which is what makes a repair run once; [`Settings::default`] starts at the
    /// current number, because a document nobody has written yet needs none.
    ///
    /// Persisted for one reason only: so a repair cannot keep undoing a choice the
    /// user makes afterwards.
    #[serde(default)]
    pub schema: u32,
    /// **Legacy, read-only.** Drained into `app_language_memory` by
    /// [`Settings::load_from`], so it is always empty afterwards, and never
    /// written back (`skip_serializing`).
    #[serde(default, skip_serializing)]
    pub excluded_apps: Vec<ExcludedApp>,
    #[serde(default)]
    pub shortcuts: Vec<Shortcut>,
    /// Whether the gõ tắt table expands. Defaults to **on**, including for a file
    /// written before this field existed — those users have a working table and
    /// would otherwise find it silently dead after an update.
    #[serde(default = "default_true")]
    pub shortcuts_enabled: bool,
    /// Whether a gõ tắt trigger matches regardless of how it was capitalized, with
    /// the expansion re-cased to match. Defaults to **on**, including for a file
    /// written before this field existed — that is how gõ tắt has always behaved,
    /// and an update must not silently change what a table expands to.
    #[serde(default = "default_true")]
    pub shortcut_smart_case: bool,
    /// Whether the gõ tắt table also expands while Funput is in English mode.
    /// Text expansion is not a Vietnamese feature — an address or a phone number is
    /// worth having in either language — so this defaults to **on**, including for a
    /// file written before it existed. Composition itself stays off: English mode
    /// tracks the raw keys and expands them, and does nothing else.
    #[serde(default = "default_true")]
    pub shortcuts_in_english: bool,
    /// Whether Enter also expands a gõ tắt trigger, before the key goes on to the
    /// app. Off by default: in a chat app Enter sends, and an expansion the user did
    /// not want cannot be taken back once the message is gone.
    #[serde(default)]
    pub shortcut_on_enter: bool,
    /// Whether Tab also expands a gõ tắt trigger. Off by default: Tab is how an IDE
    /// or a search box accepts its own suggestion.
    #[serde(default)]
    pub shortcut_on_tab: bool,
    /// Whether focusing a keyboard layout Vietnamese cannot be typed on — a CJK
    /// IME, or a non-Latin script — suspends Vietnamese for as long as it is
    /// active. Defaults to **on**, including for a file written before this field
    /// existed: composing into a Japanese IME corrupts its text, and the users who
    /// already hit that are exactly the ones who would never find the switch.
    /// The suspension itself is live state, not settings — see `funput_desktop`.
    #[serde(default = "default_true")]
    pub auto_english_on_foreign_layout: bool,
    /// `[` and `]` as ơ/ư in Advanced Telex. Absent in an older file means on.
    #[serde(default = "default_true")]
    pub bracket_vowels: bool,
}

impl Settings {
    /// Fold legacy "always English" app ids into the per-app memory. An id the
    /// user has since toggled keeps its remembered choice — existing wins, the
    /// same rule import uses.
    pub(crate) fn remember_as_english(&mut self, ids: impl IntoIterator<Item = String>) {
        for id in ids {
            if id.is_empty() {
                continue;
            }
            self.app_language_memory.entry(id).or_insert(false);
        }
    }
}

mod defaults;

use defaults::default_true;
pub(super) use defaults::{SCHEMA, legacy_tone_style_default};
#[cfg(test)]
mod tests;

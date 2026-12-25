//! Getting settings into the engine, and onto disk.
//!
//! `settings` is the single source of truth: every write elsewhere mutates a field
//! and then re-syncs through here, so the engine can never drift from what was
//! persisted. Sharing that file with the other processes that write it lives in
//! [`sync`].

mod sync;

use funput_config::{Settings, Shortcut};
use funput_core::SyllableRules;
use funput_engine::{Engine, EngineConfig};

use super::ShellState;
use super::shortcuts::firing;

impl ShellState {
    /// Push everything in `settings` to the engine and start from a clean slate.
    pub(super) fn apply_settings(&mut self) {
        push_shortcuts(&mut self.engine, &self.settings.shortcuts);
        self.apply_options();
    }

    /// [`Self::apply_settings`] without the gõ tắt rows.
    fn apply_options(&mut self) {
        self.sync_engine_config();
        self.engine.set_enabled(self.effective_enabled());
        self.reset_composition();
    }

    /// Push the engine options in one call. `enabled` and the gõ tắt *rows* are
    /// separate (see [`ShellState::set_enabled_state`] and [`push_shortcuts`]); the
    /// switch that decides whether those rows expand is an option and rides here.
    pub(super) fn sync_engine_config(&mut self) {
        self.engine.configure(EngineConfig {
            method: self.settings.method.core(),
            tone_style: self.settings.tone_style.core(),
            smart_restore: self.settings.smart_restore,
            eager_restore: self.settings.eager_restore,
            // No desktop setting yet: follow the engine rather than restating its default.
            restore_doubled_keys: EngineConfig::default().restore_doubled_keys,
            restore_collisions: EngineConfig::default().restore_collisions,
            spell_check: self.settings.spell_check,
            syllable_rules: SyllableRules::STANDARD
                .with_extra_onsets(self.settings.extra_onsets.core()),
            auto_capitalize: self.settings.auto_capitalize,
            shortcuts_enabled: self.settings.shortcuts_enabled,
            shortcut_smart_case: self.settings.shortcut_smart_case,
            shortcuts_in_english: self.settings.shortcuts_in_english,
            // Inject deletes and types exactly what the engine asks, committed text
            // included, so triggers like `;ct` and `ct;` can be honored.
            shortcut_affixes: true,
            typo_correction: false, // no touch positions from a physical keyboard
            bracket_vowels: self.settings.bracket_vowels,
        });
    }

    /// Drop the live composition *and* the committed-text shadow together. The two
    /// model one stretch of text around the caret, so one must never outlive the
    /// other: a shadow left standing after the engine forgot the word would let
    /// Backspace re-open text that is no longer where the shell thinks it is.
    pub(super) fn reset_composition(&mut self) {
        self.engine.clear();
        self.tail.clear();
    }

    /// Whether Vietnamese is actually running: the user asked for it *and* the
    /// focused keyboard layout is one it can be typed on. The suspension is the
    /// only thing that can override the setting, and it never writes to it — so a
    /// layout change costs no disk write, and `reload_settings` below cannot
    /// mistake a suspended session for the user having flipped VI/EN elsewhere.
    pub(super) fn effective_enabled(&self) -> bool {
        self.settings.enabled && !self.layout_suspended
    }

    /// Apply a VI/EN state to both the persisted settings and the live engine.
    /// Callers persist themselves, since some batch this with other field writes.
    pub(super) fn set_enabled_state(&mut self, on: bool) {
        self.settings.enabled = on;
        self.engine.set_enabled(self.effective_enabled());
        // Both directions: English-mode keystrokes never reach the engine, so
        // whatever the shadow held no longer describes the text at the caret.
        self.reset_composition();
    }

    /// Read the settings file (defaults when it is missing, corrupt, or there is
    /// nowhere to keep one).
    pub(super) fn read_settings(&self) -> Settings {
        self.settings_file
            .as_deref()
            .map(Settings::load_from)
            .unwrap_or_default()
    }

    /// Persist the current settings.
    pub(super) fn save(&self) {
        if let Some(path) = &self.settings_file {
            self.settings.save_to(path);
        }
    }

    /// Replace all settings at once (config import). Applies to the live engine and
    /// persists; another process picks the change up via [`Self::reload_settings`].
    pub fn replace_settings(&mut self, new: Settings) {
        self.settings = new;
        self.apply_settings();
        self.save();
    }

    /// [`Self::replace_settings`] with the current ones changed by `edit`. One call, so
    /// under the lock the caller holds nothing written in between can be lost.
    pub fn edit_settings<R>(&mut self, edit: impl FnOnce(&mut Settings) -> R) -> R {
        let mut settings = self.settings.clone();
        let result = edit(&mut settings);
        self.replace_settings(settings);
        result
    }

    /// Re-run the layout rule against the layout already in front of the user,
    /// after the settings changed under it: turning the auto-switch off has to give
    /// Vietnamese back now, not at the next change of keyboard.
    pub(super) fn redecide_layout(&mut self) {
        let layout = std::mem::take(&mut self.last_layout);
        self.apply_for_layout(layout);
    }

    /// Mutate one engine option, then re-sync the whole config and persist. Folding
    /// the three steps here makes it impossible to change a setting without pushing
    /// it to the engine.
    pub(super) fn update_config(&mut self, edit: impl FnOnce(&mut Settings)) {
        edit(&mut self.settings);
        self.sync_engine_config();
        self.save();
    }

    /// [`Self::update_config`] for an option that changes how keys compose (the
    /// method, Advanced Telex's bracket vowels): the word on screen was composed
    /// under the old rules, so the composition goes too. Done here rather than after
    /// the call so the reset happens under the *same* lock the caller holds: the
    /// hook thread must never see the new rules with a buffer composed under the old.
    pub(super) fn change_grammar(&mut self, edit: impl FnOnce(&mut Settings)) {
        edit(&mut self.settings);
        self.sync_engine_config();
        self.reset_composition();
        self.save();
    }
}

/// Replace the engine's gõ tắt table with the rows that can fire: a trigger that
/// can never expand, or one an earlier row already holds, stays saved but out of
/// the engine. The whole table is pushed again after any edit: a removed row may hand its
/// trigger to a repeat of it.
pub(super) fn push_shortcuts(engine: &mut Engine, shortcuts: &[Shortcut]) {
    engine.clear_shortcuts();
    for row in firing(shortcuts) {
        engine.add_shortcut(row.trigger.clone(), row.expansion.clone());
    }
}

//! The individual setting writes the Settings UI drives. Each persists.

use funput_config::{ExtraOnsetLetters, FlipHotkey, Hotkey, KeyCombo, Method, ToneStyle};
use funput_core::{InputMethod, ToneStyle as CoreToneStyle};

use super::ShellState;

impl ShellState {
    pub fn set_method(&mut self, method: InputMethod) {
        // Spelled out rather than routed through `update_config` so the extra
        // composition reset happens under the *same* lock the caller holds: the
        // hook thread must never see the new method with a buffer still composed
        // under the old grammar.
        self.settings.method = Method::from_core(method);
        self.sync_engine_config();
        self.reset_composition();
        self.save();
    }

    pub fn set_tone_style(&mut self, style: CoreToneStyle) {
        self.update_config(|s| s.tone_style = ToneStyle::from_core(style));
    }

    pub fn set_smart_restore(&mut self, on: bool) {
        self.update_config(|s| s.smart_restore = on);
    }

    pub fn set_eager_restore(&mut self, on: bool) {
        self.update_config(|s| s.eager_restore = on);
    }

    pub fn set_spell_check(&mut self, on: bool) {
        self.update_config(|s| s.spell_check = on);
    }

    pub fn set_auto_capitalize(&mut self, on: bool) {
        self.update_config(|s| s.auto_capitalize = on);
    }

    /// Advanced Telex only: `[`/`]` as ơ/ư. Off, those keys are punctuation again.
    pub fn set_bracket_vowels(&mut self, on: bool) {
        self.update_config(|s| s.bracket_vowels = on);
    }

    /// Admit `letters` as initial consonants (`zô`, `fải`, `wá`, `jờ`); `NONE` is
    /// native spelling. The whole set, so a single switch and a per-letter pick are
    /// the same write.
    pub fn set_extra_onsets(&mut self, letters: ExtraOnsetLetters) {
        self.update_config(|s| s.extra_onsets = letters);
    }

    /// Turn gõ tắt expansion on or off. The table itself is left alone, so the rows
    /// are still there — and still editable — while it is off.
    pub fn set_shortcuts_enabled(&mut self, on: bool) {
        self.update_config(|s| s.shortcuts_enabled = on);
    }

    /// Turn smart-case trigger matching on or off. Off, only the trigger as stored
    /// expands and the expansion is emitted verbatim — which is what a table
    /// holding both `vn` and `VN` needs.
    pub fn set_shortcut_smart_case(&mut self, on: bool) {
        self.update_config(|s| s.shortcut_smart_case = on);
    }

    /// Turn gõ tắt in English mode on or off. Off, a trigger only expands while
    /// Vietnamese is on — which is how Funput behaved before this switch existed.
    pub fn set_shortcuts_in_english(&mut self, on: bool) {
        self.update_config(|s| s.shortcuts_in_english = on);
    }

    /// Turn the foreign-layout auto-switch on or off. Re-judges the current layout
    /// straight away, so turning it off lifts a suspension already in place instead
    /// of leaving Vietnamese off until the user next changes keyboards.
    pub fn set_auto_english_on_foreign_layout(&mut self, on: bool) {
        self.update_config(|s| s.auto_english_on_foreign_layout = on);
        self.redecide_layout();
    }

    /// Turn the per-app VI/EN memory on or off. The map itself is left alone, so
    /// the pins are still there — and still honoured — once it is switched back on.
    ///
    /// Nothing is re-applied here, unlike the foreign-layout switch next door:
    /// there is no live suspension to lift, and the background process replays the
    /// focused app's pin on its next foreground change anyway (`reload_settings`
    /// runs there, immediately before `apply_for_app`).
    pub fn set_remember_app_language(&mut self, on: bool) {
        self.settings.app_language_memory_enabled = on;
        self.save();
    }

    /// Picking a preset also clears any recorded custom combo — the two are
    /// alternatives, and the combo (when present) always wins in the hook.
    pub fn set_toggle_hotkey(&mut self, hotkey: Hotkey) {
        self.settings.toggle_hotkey = hotkey;
        self.settings.toggle_combo = None;
        self.save();
    }

    pub fn set_toggle_combo(&mut self, combo: KeyCombo) {
        self.settings.toggle_combo = Some(combo);
        self.save();
    }

    pub fn set_flip_hotkey(&mut self, hotkey: FlipHotkey) {
        self.settings.flip_hotkey = hotkey;
        self.settings.flip_combo = None;
        self.save();
    }

    pub fn set_flip_combo(&mut self, combo: KeyCombo) {
        self.settings.flip_combo = Some(combo);
        self.save();
    }

    /// Whether a lone Ctrl tap seals the word being composed.
    pub fn set_ctrl_seals_word(&mut self, on: bool) {
        self.settings.ctrl_seals_word = on;
        self.save();
    }

    /// Persist the launch-at-login preference. The OS side effect (an autostart
    /// registry entry, a plist) belongs to the platform, which owns that
    /// integration.
    pub fn set_launch_at_login(&mut self, on: bool) {
        self.settings.launch_at_login = on;
        self.save();
    }

    pub fn complete_onboarding(&mut self) {
        self.settings.has_completed_onboarding = true;
        self.save();
    }

    /// Flip VI/EN from a Funput window (the Settings pane or the tray flyout).
    ///
    /// **Global, and it pins nothing.** The surface says the scope: these two are
    /// Funput's own windows, opened from the tray, with no app in sight — so they
    /// move the default every app without an opinion follows. The hotkey is the one
    /// that means "just here", because it is pressed inside the app it means.
    ///
    /// This used to park the choice and bind it to whichever app took focus next,
    /// which wrote a permanent entry into the per-app memory for an app the user
    /// never mentioned — invisible, since nothing on Windows shows that map, and
    /// still overruling them a week later. See [`ShellState::apply_for_app`].
    pub fn set_enabled(&mut self, on: bool) {
        self.set_enabled_state(on);
        self.save();
    }
}

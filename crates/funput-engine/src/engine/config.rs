use std::collections::HashMap;

use funput_core::{InputMethod, ToneStyle};

use crate::compose::boundary::shortcut_undo;
use crate::correction;
use crate::{Engine, EngineConfig};

impl Engine {
    /// Apply a whole [`EngineConfig`] — the entry point platform shells use to push
    /// their settings.
    ///
    /// Switching input method discards a word composed under the old grammar, and
    /// so does turning bracket vowels on or off while Advanced Telex is selected
    /// (`[` and `]` share that switch). Turning auto-capitalize off drops its
    /// pending state. `enabled` and the gõ tắt shortcuts are separate and left
    /// untouched.
    pub fn configure(&mut self, config: EngineConfig) {
        let drop_word = self.session.config.method != config.method
            || self.session.config.composes_bracket('[') != config.composes_bracket('[');
        let auto_capitalize_off = !config.auto_capitalize;
        self.session.config = config;
        correction::sync(&mut self.session);
        if drop_word {
            self.session.clear();
        }
        if auto_capitalize_off {
            self.session.sentence.disarm();
        }
    }

    /// Change part of the configuration, keeping the rest — for callers that flip one
    /// option rather than pushing a whole config (a settings field, a dev tool, a
    /// test). Routes through [`Engine::configure`], so the same side effects apply.
    pub fn update_config(&mut self, edit: impl FnOnce(&mut EngineConfig)) {
        let mut config = self.session.config.clone();
        edit(&mut config);
        self.configure(config);
    }

    /// The current engine configuration (method, tone style, and the feature toggles).
    pub fn config(&self) -> &EngineConfig {
        &self.session.config
    }

    /// Turn Vietnamese composition on or off. Off does not silence the engine
    /// completely: gõ tắt still expands unless `shortcuts_in_english` is off or the
    /// table is empty, and `adopt` still re-opens the start of a trigger for it.
    /// Everything else — diacritics, English restore, auto-capitalize, flip — stops.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.session.enabled = enabled;
        if !enabled {
            // English keys reach the screen but not the sentence trace, so Backspace
            // could no longer tell which of its keys is the one being deleted.
            self.session.sentence.forget_keys();
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.session.enabled
    }

    /// Switch input method on its own, discarding any composition typed under the old
    /// grammar. Kept as a dedicated call because the iOS and Android keyboards flip the
    /// method at runtime from their Telex/VNI key, outside any settings change.
    pub fn set_method(&mut self, method: InputMethod) {
        self.update_config(|config| config.method = method);
    }

    pub fn method(&self) -> InputMethod {
        self.session.config.method
    }

    pub fn tone_style(&self) -> ToneStyle {
        self.session.config.tone_style
    }

    /// Tell the engine the caret sits at the start of a document, so the next letter
    /// opens a sentence. What a shell calls when a field takes focus — the one moment
    /// it knows something about the caret that the keystrokes cannot say.
    pub fn arm_capitalization(&mut self) {
        self.session.lead.forget();
        if self.session.config.auto_capitalize {
            self.session.sentence.arm();
        }
    }

    /// Tell the engine the caret moved somewhere it cannot see — a click, another
    /// app, a caret key — so the keys typed before it no longer say where the
    /// sentence stands. The next letter is left as typed until the keys typed from
    /// here end a sentence. Not gated on the switch: a lost position is lost either
    /// way, and [`Self::configure`] resets to the same state when it turns off.
    /// Either call also forgets the symbols typed before the caret moved, so the
    /// next word is not read as glued to them (`abc.` then a click, then `vn`).
    pub fn disarm_capitalization(&mut self) {
        self.session.lead.forget();
        self.session.sentence.disarm();
    }

    /// Reset per-word state without changing settings.
    ///
    /// Symbols that just passed through are kept, like the sentence scanner: a host
    /// that clears right after committing a word-start digit or a boundary must still
    /// have the next word read as glued to them (`500k`, `abc.vn` are no triggers).
    pub fn clear(&mut self) {
        self.session.clear();
        // The caret has moved or the field has changed: a correction parked for the
        // old word would land somewhere it was never meant to.
        correction::discard(&mut self.session);
        shortcut_undo::dismiss(&mut self.session);
    }

    pub fn add_shortcut(&mut self, trigger: impl Into<String>, expansion: impl Into<String>) {
        let trigger = trigger.into();
        if !trigger.is_empty() {
            self.session.shortcuts.insert(trigger, expansion.into());
        }
    }

    pub fn remove_shortcut(&mut self, trigger: &str) {
        self.session.shortcuts.remove(trigger);
    }

    pub fn clear_shortcuts(&mut self) {
        self.session.shortcuts.clear();
    }

    pub fn shortcuts(&self) -> &HashMap<String, String> {
        self.session.shortcuts.entries()
    }

    pub fn buffer(&self) -> &str {
        &self.session.buffer
    }

    pub fn keys(&self) -> &str {
        &self.session.keys
    }
}

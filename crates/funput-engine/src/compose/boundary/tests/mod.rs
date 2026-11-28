use funput_core::{InputMethod, SyllableRules, ToneStyle};

use crate::compose::boundary::ShortcutTable;
use crate::compose::doubled::Literal;
use crate::model::{EngineConfig, Lead, SentenceTrace, Session};

fn session(method: InputMethod, buffer: &str, keys: &str) -> Session {
    Session {
        enabled: true,
        config: EngineConfig {
            method,
            tone_style: ToneStyle::Traditional,
            smart_restore: true,
            eager_restore: true,
            restore_doubled_keys: true,
            restore_collisions: true,
            spell_check: false,
            syllable_rules: SyllableRules::STANDARD,
            auto_capitalize: false,
            shortcuts_enabled: true,
            shortcut_smart_case: true,
            shortcuts_in_english: true,
            shortcut_affixes: false,
            typo_correction: false,
            bracket_vowels: true,
        },
        buffer: buffer.into(),
        keys: keys.into(),
        literal: Literal::new(),
        sentence: SentenceTrace::mid_text(),
        shortcuts: ShortcutTable::default(),
        shortcut_undo: None,
        vn_form: String::new(),
        restore_override: None,
        correction: None,
        lead: Lead::default(),
    }
}

mod commit;
mod restore;

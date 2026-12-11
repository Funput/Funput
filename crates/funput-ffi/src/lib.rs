//! C ABI boundary for `funput-engine`.
//!
//! Lets a non-Rust shell (Swift IMKit, C# on Windows, a C terminal interposer…)
//! drive the Vietnamese IME engine. A Rust consumer should link `funput-engine`
//! directly instead.
//!
//! # Model
//!
//! Handle-based: [`funput_engine_new`] returns an opaque `*mut FunputEngine`; pass
//! it to every call and release it with [`funput_engine_free`]. Results come back
//! by value as [`FunputResult`] (POD, no allocation, no free).
//!
//! # Layout
//!
//! Two independent C APIs over shared plumbing; each submodule re-exports flat here
//! so the C header stays one namespace:
//!
//! - `engine/` — the composition IME ([`FunputEngine`] + the `funput_*` calls),
//!   including the typo-correction handshake ([`funput_engine_set_next_key_touch`]
//!   and friends).
//! - `suggestion/` — the personal-suggestion store ([`FunputSuggestionEngine`] +
//!   the `funput_suggestion_*` calls, the personal dictionary included),
//!   independent of composition.
//! - `app_language/` — per-app VI/EN memory ([`FunputAppLanguage`] + the
//!   `funput_app_language_*` calls), independent of composition too; the host
//!   wires its decision into [`funput_set_enabled`] itself.
//! - `charset/` — converting text between Unicode and the legacy Vietnamese
//!   encodings ([`funput_charset_convert`] and friends). Behind the `charset`
//!   cargo feature, off by default, and independent of everything above: it takes
//!   text and returns text, and never touches an engine handle.
//! - `sentence/` — where a sentence begins ([`funput_starts_sentence`],
//!   [`funput_starts_word`]), for a soft keyboard deciding whether to raise its
//!   Shift key. Stateless, so handle-free, and not feature-gated because the
//!   keyboards build this crate with default features only.
//! - `abi/` — the shared panic guard, null-handle check, and UTF-32 marshalling.
//!
//! # Safety
//!
//! All functions are null-safe: a null handle (or invalid codepoint) yields a
//! no-op [`FunputResult::none`] / does nothing. The caller must not use a handle
//! after freeing it, and must not free the same handle twice.
//!
//! Every entry point that touches the engine runs inside `abi`'s panic guard, so a
//! panic in the engine is caught at the boundary and turned into a no-op result —
//! it never unwinds into the host (which would abort the whole IME process).

mod abi;
mod app_language;
#[cfg(feature = "charset")]
mod charset;
#[cfg(feature = "convert")]
mod convert;
mod engine;
mod sentence;
mod suggestion;

pub use app_language::{
    APP_LANG_ENGLISH, APP_LANG_UNKNOWN, APP_LANG_VIETNAMESE, FunputAppLanguage,
    funput_app_language_clear, funput_app_language_forget, funput_app_language_free,
    funput_app_language_new, funput_app_language_note_focus, funput_app_language_note_toggle,
    funput_app_language_seed,
};
#[cfg(feature = "charset")]
pub use charset::{
    FUNPUT_CHARSET_UNKNOWN, FunputConversion, funput_charset_convert, funput_charset_count,
    funput_charset_detect, funput_charset_name,
};
#[cfg(feature = "convert")]
pub use convert::*;
pub use engine::{
    ACTION_NONE, ACTION_RESTORE, ACTION_SEND, CHARS_CAP, CORRECTION_CAP, CORRECTION_CHARS_CAP,
    CORRECTION_VERDICT_AMBIGUOUS, CORRECTION_VERDICT_APPLY, CORRECTION_VERDICT_AS_TYPED,
    CORRECTION_VERDICT_REFUSED, FunputConfig, FunputCorrectionCandidate, FunputCorrectionMetrics,
    FunputCorrectionRanking, FunputEngine, FunputKeyTouch, FunputResult, METHOD_TELEX,
    METHOD_TELEX_ADVANCED, METHOD_VNI, ONSET_F, ONSET_J, ONSET_W, ONSET_Z, SOURCE_NUMPAD,
    SOURCE_STANDARD, TOUCH_ALTERNATE_CAP, funput_add_shortcut, funput_adopt,
    funput_arm_capitalization, funput_backspace, funput_buffer, funput_clear,
    funput_clear_shortcuts, funput_composes_bracket, funput_configure,
    funput_engine_apply_correction, funput_engine_choose_correction,
    funput_engine_correction_candidates, funput_engine_correction_metrics,
    funput_engine_correction_undo_text, funput_engine_dismiss_correction_undo,
    funput_engine_dismiss_shortcut_undo, funput_engine_expand_shortcut, funput_engine_free,
    funput_engine_has_correction_undo, funput_engine_has_pending_correction, funput_engine_new,
    funput_engine_pending_correction_backspace, funput_engine_preview_correction,
    funput_engine_rank_correction, funput_engine_rearm_shortcut_undo,
    funput_engine_refuse_correction, funput_engine_seal, funput_engine_set_next_key_touch,
    funput_engine_shortcut_undo_text, funput_engine_shortcut_undo_written,
    funput_engine_undo_shortcut, funput_flip_composing, funput_process_char, funput_process_key,
    funput_process_key_text, funput_set_bracket_vowels, funput_set_enabled,
    funput_set_extra_onsets, funput_set_method, funput_set_shortcut_smart_case,
    funput_set_shortcuts_enabled, funput_set_shortcuts_in_english, funput_set_typo_correction,
};
pub use sentence::{funput_starts_sentence, funput_starts_word};
pub use suggestion::dictionary::*;
pub use suggestion::{
    FUNPUT_SEED_LANGUAGE_OFF, FUNPUT_SEED_LANGUAGE_VIETNAMESE, FunputSuggestionCandidate,
    FunputSuggestionEngine, FunputSuggestionResult, FunputSuggestionStats, SUGGESTION_CAP,
    SUGGESTION_CHARS_CAP, funput_suggestion_attach_lexicon, funput_suggestion_compact,
    funput_suggestion_engine_free, funput_suggestion_engine_new_in_memory,
    funput_suggestion_engine_open, funput_suggestion_flush, funput_suggestion_frequency,
    funput_suggestion_is_known_word, funput_suggestion_learn, funput_suggestion_learn_after,
    funput_suggestion_query, funput_suggestion_query_in, funput_suggestion_query_with,
    funput_suggestion_reset, funput_suggestion_set_seed_language, funput_suggestion_stats,
    funput_suggestion_syllable_tier, funput_suggestion_syllable_weight,
};

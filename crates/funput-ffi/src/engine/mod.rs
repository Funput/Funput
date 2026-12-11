//! Composition-engine C ABI: the opaque [`FunputEngine`] handle and the `funput_*`
//! calls that drive it.
//!
//! - [`compose`] — feed keys, read the composing buffer, and edit a word on screen.
//! - [`config`] — method, tone style, and the boolean feature toggles.
//! - [`brackets`] — Advanced Telex's `[`/`]` vowels, and whether the engine takes one.
//! - [`correction`] — the typo-correction handshake at a word boundary.
//! - [`shortcuts`] — the gõ tắt (text-expansion) table, its one-Backspace undo, and
//!   expansion for Enter or Tab.
//! - [`result`] — the POD [`FunputResult`] returned by value from each keystroke.
//!
//! The handle mirrors [`crate::suggestion`]'s: an opaque `*mut` boxed over a
//! `funput_engine::Engine`, created by [`funput_engine_new`] and released by
//! [`funput_engine_free`].

mod brackets;
mod compose;
mod config;
mod correction;
mod result;
mod shortcuts;

use funput_engine::Engine;

pub(crate) use config::decode_tone_style;

pub use brackets::{funput_composes_bracket, funput_set_bracket_vowels};
pub use compose::{
    SOURCE_NUMPAD, SOURCE_STANDARD, funput_adopt, funput_arm_capitalization, funput_backspace,
    funput_buffer, funput_clear, funput_engine_seal, funput_flip_composing, funput_process_char,
    funput_process_key,
};
pub use config::{
    FunputConfig, METHOD_TELEX, METHOD_TELEX_ADVANCED, METHOD_VNI, ONSET_F, ONSET_J, ONSET_W,
    ONSET_Z, funput_configure, funput_set_enabled, funput_set_extra_onsets, funput_set_method,
};
pub use correction::{
    CORRECTION_CAP, CORRECTION_CHARS_CAP, CORRECTION_VERDICT_AMBIGUOUS, CORRECTION_VERDICT_APPLY,
    CORRECTION_VERDICT_AS_TYPED, CORRECTION_VERDICT_REFUSED, FunputCorrectionCandidate,
    FunputCorrectionMetrics, FunputCorrectionRanking, FunputKeyTouch, TOUCH_ALTERNATE_CAP,
    funput_engine_apply_correction, funput_engine_choose_correction,
    funput_engine_correction_candidates, funput_engine_correction_metrics,
    funput_engine_correction_undo_text, funput_engine_dismiss_correction_undo,
    funput_engine_has_correction_undo, funput_engine_has_pending_correction,
    funput_engine_pending_correction_backspace, funput_engine_preview_correction,
    funput_engine_rank_correction, funput_engine_refuse_correction,
    funput_engine_set_next_key_touch, funput_set_typo_correction,
};
pub use result::{ACTION_NONE, ACTION_RESTORE, ACTION_SEND, CHARS_CAP, FunputResult};
pub use shortcuts::{
    funput_add_shortcut, funput_clear_shortcuts, funput_engine_dismiss_shortcut_undo,
    funput_engine_expand_shortcut, funput_engine_rearm_shortcut_undo,
    funput_engine_shortcut_undo_text, funput_engine_shortcut_undo_written,
    funput_engine_undo_shortcut, funput_process_key_text, funput_set_shortcut_smart_case,
    funput_set_shortcuts_enabled, funput_set_shortcuts_in_english,
};

/// Opaque IME engine handle for C callers. Create with [`funput_engine_new`],
/// release with [`funput_engine_free`]. cbindgen emits this as an opaque struct.
pub struct FunputEngine {
    pub(crate) inner: Engine,
}

/// Create a new engine. Release it with [`funput_engine_free`].
#[unsafe(no_mangle)]
pub extern "C" fn funput_engine_new() -> *mut FunputEngine {
    Box::into_raw(Box::new(FunputEngine {
        inner: Engine::new(),
    }))
}

/// Free an engine created by [`funput_engine_new`]. Null is ignored.
///
/// # Safety
/// `engine` must come from [`funput_engine_new`] and not be freed already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn funput_engine_free(engine: *mut FunputEngine) {
    if !engine.is_null() {
        drop(unsafe { Box::from_raw(engine) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flip_composing_on_fresh_engine_is_noop() {
        let engine = funput_engine_new();
        let result = unsafe { funput_flip_composing(engine) };
        assert_eq!(result.action, ACTION_NONE); // nothing composing
        unsafe { funput_engine_free(engine) };
    }
}

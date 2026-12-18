//! Word-boundary handling — end-of-word clears composition state.

mod shortcut;
pub(crate) mod shortcut_undo;

pub(crate) use shortcut::{ShortcutTable, expansion_in_place, starts_a_trigger};

use funput_core::is_bare_shaped_vowel;

use crate::ImeResult;
use crate::compose::{RestoreOverride, collision, doubled};
use crate::correction;
use crate::model::{EngineConfig, Session};

/// What ends a word with no input method in play — English mode, where nothing
/// composes and so no key is spoken for.
pub(crate) fn is_english_boundary(key: char) -> bool {
    key.is_whitespace() || key.is_ascii_punctuation()
}

pub(crate) fn is_word_boundary(config: &EngineConfig, key: char) -> bool {
    !config.composes_bracket(key) && is_english_boundary(key)
}

/// The boundary's read of the word it is about to commit.
///
/// One struct because one `is_complete_syllable` call answers both questions, and
/// that call allocates: it builds the rhyme it validates. English restore and typo
/// correction each need the verdict, and asking twice would put a second allocation
/// on every word boundary.
pub(crate) struct Verdict {
    /// The buffer is a finished Vietnamese syllable.
    pub(crate) complete: bool,
    /// English restore wants this word back as its raw keystrokes.
    pub(crate) restore: bool,
}

pub(crate) fn judge(session: &Session) -> Verdict {
    let pinned = session.restore_override == Some(RestoreOverride::ForceVietnamese);
    let restore_candidate = !pinned
        && session.config.smart_restore
        && !session.buffer.is_empty()
        && session.keys != session.buffer;
    // With restore already refused and correction unable to act, nobody needs the
    // verdict — and the engine must not start paying for a syllable check it never
    // made before.
    if !restore_candidate && !correction::wants_verdict(session) {
        return Verdict {
            complete: false,
            restore: false,
        };
    }
    let complete = !session.buffer.is_empty()
        && session
            .config
            .syllable_rules
            .is_complete_syllable(&session.buffer);
    Verdict {
        complete,
        restore: restore_candidate && !complete && !keystrokes_intend_vietnamese(session),
    }
}

/// The restore half of [`judge`], for tests that ask about it on its own.
#[cfg(test)]
pub(crate) fn should_restore(session: &Session) -> bool {
    judge(session).restore
}

/// Whether the keystrokes behind `buffer` can only have been meant as Vietnamese,
/// which outranks the structural verdict of
/// [`funput_core::SyllableRules::is_complete_syllable`].
///
/// Three signals say so:
/// - a composed `đ`, unless a stray `w` shows the word is still mid-intent (`dwd`);
/// - any digit in the keys — in VNI the modifiers *are* digits, so a word that
///   used one was deliberately shaped;
/// - a word that is nothing but a shaped vowel (`aw` → `ă`, `aa` → `â`). Neither
///   is a complete syllable, since Vietnamese has no open `ă`/`â` rhyme, yet an
///   isolated one is exactly the letter the user asked for. Telex needs this
///   spelled out; VNI already lands here via its digit keys, and this keeps the
///   two methods answering `Aw`/`A8` the same way. An onset still means English:
///   `caw` and `law` compose to `că`/`lă` and are restored as before.
fn keystrokes_intend_vietnamese(session: &Session) -> bool {
    let unresolved_w =
        session.config.method.is_telex_family() && session.buffer.contains(['w', 'W']);
    (session.buffer.contains(['đ', 'Đ']) && !unresolved_w)
        || session.keys.contains(|c: char| c.is_ascii_digit())
        || is_bare_shaped_vowel(&session.buffer)
}

/// The word as one of the embedded English lists says it was typed, ready to
/// replace what is shown: the keys a revert swallowed, or the shortened keys of a
/// word shown raw that the list does not hold ([`doubled`]), or the keys a
/// composition rule read as diacritics ([`collision`]). These outrank the syllable
/// verdict, because each list holds exactly the words that verdict gets wrong.
fn listed_restore(session: &Session, boundary_key: char) -> Option<ImeResult> {
    let raw = if let Some(form) = doubled::boundary_form(session) {
        form
    } else if collision::restorable(session) {
        session.keys.as_str()
    } else {
        return None;
    };
    Some(replace_word(session, raw, boundary_key))
}

/// Replace the word on screen with `text`, then type the boundary key after it.
fn replace_word(session: &Session, text: &str, boundary_key: char) -> ImeResult {
    let backspace = session.buffer.chars().count();
    ImeResult::send(backspace, format!("{text}{boundary_key}"))
}

/// English-mode word boundary: gõ tắt is all that is left to do. There is no
/// composition to restore (the keys are already the text on screen) and
/// auto-capitalize is a Vietnamese-mode feature, so neither runs here.
pub(crate) fn on_english_boundary(session: &mut Session, boundary_key: char) -> ImeResult {
    let result = (!shortcut_undo::declined(session))
        .then(|| shortcut::expansion(session, boundary_key))
        .flatten()
        .unwrap_or_else(ImeResult::none);
    session.clear();
    result
}

pub(crate) fn on_word_boundary(session: &mut Session, boundary_key: char) -> ImeResult {
    let result = boundary_result(session, boundary_key);
    session.clear();
    result
}

fn boundary_result(session: &mut Session, boundary_key: char) -> ImeResult {
    // An undone trigger gets no expansion and no repair; English restore still runs.
    let declined = shortcut_undo::declined(session);
    if !declined && let Some(expansion) = shortcut::expansion(session, boundary_key) {
        return expansion;
    }
    if let Some(result) = listed_restore(session, boundary_key) {
        // The word is English, so typo correction must not park a repair for it.
        correction::drop_preview(session);
        return result;
    }
    let verdict = judge(session);
    // Typo correction looks at the word before English restore does, and is
    // deliberately not hung off `restore`: the eager restore in `pipeline` has usually
    // already rewritten the buffer to the raw keys by now, which is what makes
    // `restore` false for precisely the mistyped words correction exists for. It only
    // *parks* what it finds, for the platform to answer on a later call. This
    // keystroke then does exactly what it did before the feature existed, restore
    // included, so nothing here can change the text the app already shows — and the
    // parked correction is told which text that is.
    if declined {
        correction::drop_preview(session);
    } else {
        correction::offer(session, boundary_key, &verdict);
    }
    if verdict.restore {
        replace_word(session, &session.keys, boundary_key)
    } else {
        ImeResult::none()
    }
}

#[cfg(test)]
mod tests;

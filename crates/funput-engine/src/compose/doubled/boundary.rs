//! What doubled-key restore makes of a word at its boundary: give back the key a
//! revert swallowed, or take back a mid-word switch the word did not live up to.

use super::{DECISIVE, WORDS, has_literal};
use crate::model::Session;

/// Endings English adds to a word without touching its spelling: `messes` is
/// `mess`, `kisser` is `kiss`, `messier` is `messy` on `mess`. A listed word before
/// one of them counts as reached even when it ends ahead of the decisive prefix,
/// where `massa` (`mass` + `a`) does not. Keeping a word as typed is all an ending
/// can do, which is what every switched word got before #818.
const ENDINGS: &[&str] = &[
    "able", "ed", "er", "ers", "es", "est", "ful", "ied", "ier", "iers", "ies", "iest", "ily",
    "iness", "ing", "ings", "less", "ly", "ment", "ness", "s", "y",
];

/// What the word boundary should write over the word, if this feature decides it:
/// the keys as typed for a listed word not shown yet (`pas` → `pass`), or what was
/// on screen before a decisive prefix showed the word raw, when the word never
/// reached a listed one (`massa` → `masa`, #818).
///
/// Taking a word back needs plain keys to go back to: a word decided on its
/// reverting key never showed any (`keepe`), and one whose revert left a mark
/// (`rêcs` for `recess`) stays as typed rather than turn into neither language.
///
/// A manual flip is the user's own choice for the word and outranks the table.
/// Digits glued to the end are a number, not part of the word: `pass1` is `pass`.
pub(crate) fn boundary_form(session: &Session) -> Option<&str> {
    let literal = session.literal.as_str();
    if !has_literal(session) || session.restore_override.is_some() {
        return None;
    }
    let word = literal.trim_end_matches(|key: char| key.is_ascii_digit());
    match (session.buffer == literal, WORDS.contains(word)) {
        (false, true) => Some(literal),
        (true, false) if !reaches_a_listed_word(word) => session
            .literal
            .shortened()
            .filter(|&keys| keys != literal && keys.is_ascii()),
        _ => None,
    }
}

/// Whether `word` runs through a listed word that keeps the promise the switch
/// made: one at or past the decisive prefix (`massages` holds `massage`,
/// `coffeehouse` holds `coffee`), or one with only an English ending after it
/// (`messes`). `massa` stops at its own prefix, and `mass` + `a` is no ending.
fn reaches_a_listed_word(word: &str) -> bool {
    let ends = || (1..=word.len()).filter(|&end| word.is_char_boundary(end));
    let decided = ends().find(|&end| DECISIVE.contains(&word[..end]));
    ends()
        .filter(|&end| WORDS.contains(&word[..end]))
        .any(|end| {
            decided.is_some_and(|decided| end >= decided)
                || ENDINGS
                    .iter()
                    .any(|ending| ending.eq_ignore_ascii_case(&word[end..]))
        })
}

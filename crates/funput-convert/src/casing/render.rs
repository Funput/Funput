//! The one place a document changes charset or case.

use funput_core::charset::{self, Charset, Pivoted, Rendered};

use super::Casing;

/// Read a document, change its case, and write it out as `to` spells it.
///
/// **The only place a conversion happens in this crate.** Four callers need the same
/// answer — the preview pane, the clipboard, the bytes a file receives, and the
/// `N chữ sẽ mất` note on a batch row — and the note is the one that proves why:
/// UPPERCASE makes letters TCVN3 has no room for, so a note counted before the
/// transform would promise a cost the file will not keep to.
pub(crate) fn render(text: &str, from: Charset, casing: &Casing, to: Charset) -> Rendered {
    charset::render(&read(text, from, casing), to)
}

/// The half of it before the writing: the document as Unicode, in its new case.
pub(crate) fn read(text: &str, from: Charset, casing: &Casing) -> Pivoted {
    let mut pivoted = charset::read(text, from);
    if !casing.transforms.is_empty() {
        // Assigned rather than rebuilt: `Pivoted` is `#[non_exhaustive]`, and the two
        // counters beside the text describe the *reading* — how much of the source
        // charset was undefined, how much it respelled — which changing the case
        // neither adds to nor excuses.
        pivoted.text = casing.run(&pivoted.text);
    }
    pivoted
}

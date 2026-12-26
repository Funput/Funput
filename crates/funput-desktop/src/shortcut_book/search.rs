//! Reading text the way a search does: without case or tone marks, on one line.

use std::ops::Range;

use funput_core::textcase::{self, Transform};

/// `Cảm ơn` → `cam on`. Line breaks become spaces, so a phrase is found across them.
pub fn fold(text: &str) -> String {
    let plain = textcase::apply(text, Transform::NoDiacritics, Default::default());
    plain.chars().flat_map(fold_char).collect()
}

fn fold_char(c: char) -> impl Iterator<Item = char> {
    let c = if c.is_whitespace() { ' ' } else { c };
    c.to_lowercase()
}

/// Where `query`, a [`fold`]ed text, first shows up in `text`: the bytes to highlight.
///
/// Folds one character at a time to know where each one came from, so it is for the
/// lines on screen, not for searching the table.
pub fn locate(text: &str, query: &str) -> Option<Range<usize>> {
    if query.is_empty() {
        return None;
    }
    let mut folded = String::with_capacity(text.len());
    // For each byte of `folded`, the character of `text` it came from.
    let mut origin = Vec::with_capacity(text.len());
    let mut buffer = [0; 4];
    for (at, c) in text.char_indices() {
        if c.is_ascii() {
            folded.extend(fold_char(c)); // most of any text, and nothing to look up
        } else {
            folded.push_str(&fold(c.encode_utf8(&mut buffer)));
        }
        origin.resize(folded.len(), at);
    }
    let start = folded.find(query)?;
    let end = origin.get(start + query.len()).copied();
    Some(origin[start]..end.unwrap_or(text.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folding_drops_marks_case_and_line_breaks() {
        assert_eq!(fold("Cảm ƠN\nĐẹp"), "cam on dep");
        assert_eq!(fold("Tie\u{302}\u{301}ng"), "tieng", "marks of their own");
    }

    #[test]
    fn a_match_is_located_in_the_text_as_written() {
        let text = "Xin chân thành cảm ơn quý khách";
        let found = locate(text, "cam on").expect("it is there");
        assert_eq!(&text[found], "cảm ơn");
        let end = locate(text, "khach").expect("at the very end");
        assert_eq!(&text[end], "khách");
        assert_eq!(locate(text, "khong"), None);
        assert_eq!(locate(text, ""), None);
    }
}

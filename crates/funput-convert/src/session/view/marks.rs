//! The result in pieces, with the letters that the target could not spell set apart, for a
//! shell that shows them where they are.

use std::collections::HashMap;

use funput_core::charset::{self, Charset};

use crate::session::Session;
use crate::text::{PREVIEW, capped};
use crate::{at, casing};

/// A piece of the result.
#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    /// These letters came out as something else.
    pub lost: bool,
}

impl Session {
    /// The start of the result, as much as [`View::output_preview`](super::View) shows.
    ///
    /// Written a letter at a time, so it is for a result that lost something: only then is
    /// there anything to set apart.
    pub fn marked(&self) -> Vec<Run> {
        let Some((text, from, to)) = self.conversion() else {
            return Vec::new();
        };
        let cut = text
            .char_indices()
            .nth(PREVIEW)
            .map_or(text.len(), |(index, _)| index);
        let document = casing::read(&text[..cut], from, &self.casing);
        let mut runs = pieces(&document.text, to);
        if let Some(last) = runs.last_mut().filter(|_| cut < text.len()) {
            last.text.push('…');
        }
        runs
    }
}

fn pieces(unicode: &str, to: Charset) -> Vec<Run> {
    let mut spelled: HashMap<char, (String, bool)> = HashMap::new();
    let mut runs: Vec<Run> = Vec::new();
    // Line ends are settled before anything is taken apart: `\r\n` is one of them.
    for letter in capped(unicode).chars() {
        let (text, lost) = spelled.entry(letter).or_insert_with(|| spell(letter, to));
        match runs.last_mut() {
            Some(run) if run.lost == *lost => run.text.push_str(text),
            _ => runs.push(Run {
                text: text.clone(),
                lost: *lost,
            }),
        }
    }
    runs
}

fn spell(letter: char, to: Charset) -> (String, bool) {
    if letter == char::REPLACEMENT_CHARACTER {
        return (letter.to_string(), false);
    }
    let one = charset::read(&letter.to_string(), at(0));
    let out = charset::render(&one, to);
    (out.text, out.cost.unrepresentable > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(text: &str, target: usize) -> Session {
        let mut session = Session::new();
        session.set_input(text.to_string());
        session.pick_source(Some(0));
        session.set_target(target);
        session.refresh();
        session
    }

    /// The pieces are the result, not another reading of it.
    #[test]
    fn put_together_they_are_what_the_pane_shows() {
        let text = "Về LỊCH sửa ĐƯỜNG ống nước\r\ntừ 8 giờ 😀 đến\t17 giờ";
        for target in 0..charset::ALL.len() {
            let session = session(text, target);
            let whole: String = session.marked().into_iter().map(|run| run.text).collect();
            assert_eq!(whole, session.view().output_preview, "target {target}");
        }
    }

    #[test]
    fn only_the_letters_that_changed_are_set_apart() {
        let marked = session("LỊCH sửa", 1).marked();
        let lost: Vec<bool> = marked.iter().map(|run| run.lost).collect();
        assert_eq!(lost, [false, true, false]);
        assert_eq!(marked[0].text, "L");
        assert_eq!(marked[2].text, "CH söa");
    }

    #[test]
    fn a_long_result_ends_where_the_pane_does() {
        let session = session(&"Ịa".repeat(PREVIEW), 1);
        let whole: String = session.marked().into_iter().map(|run| run.text).collect();
        assert_eq!(whole, session.view().output_preview);
    }
}

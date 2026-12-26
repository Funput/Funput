//! The result as text with some of its letters marked.
//!
//! Slint only takes that as Markdown, which a document is not: every character that means
//! something there has to stop meaning it, and every line has to stay a line.

use std::fmt::Write;

use funput_convert::Run;
use slint::{Color, StyledText};

/// `None` when no letter is to be marked: a plain text can also be selected.
pub(super) fn styled(runs: &[Run], colour: Color) -> Option<StyledText> {
    if !runs.iter().any(|run| run.lost) {
        return None;
    }
    // The parser refuses nothing that this writes, but plain text beats no text.
    let plain = || runs.iter().map(|run| run.text.as_str()).collect::<String>();
    Some(
        StyledText::from_markdown(&markdown(runs, colour))
            .unwrap_or_else(|_| StyledText::from_plain_text(&plain())),
    )
}

fn markdown(runs: &[Run], colour: Color) -> String {
    let mut out = String::new();
    let mut line_start = true;
    for run in runs {
        for (index, piece) in run.text.split('\n').enumerate() {
            if index > 0 {
                // A line with nothing on it would end the paragraph and vanish.
                if line_start {
                    out.push('\u{a0}');
                }
                out.push('\n');
                line_start = true;
            }
            if piece.is_empty() {
                continue;
            }
            if run.lost {
                let _ = write!(
                    out,
                    "<font color=\"#{:02x}{:02x}{:02x}\"><u>",
                    colour.red(),
                    colour.green(),
                    colour.blue()
                );
            }
            for letter in piece.chars() {
                escape(letter, line_start, &mut out);
                line_start &= letter.is_whitespace();
            }
            if run.lost {
                out.push_str("</u></font>");
            }
        }
    }
    out
}

fn escape(letter: char, line_start: bool, out: &mut String) {
    match letter {
        '\t' => out.push_str("\u{a0}\u{a0}\u{a0}\u{a0}"),
        // At the start of a line it would be dropped.
        ' ' if line_start => out.push('\u{a0}'),
        // Slint puts the parts of a `@markdown` in its place.
        '\u{e541}' => out.push(char::REPLACEMENT_CHARACTER),
        letter if letter.is_ascii_punctuation() => {
            out.push('\\');
            out.push(letter);
        }
        letter => out.push(letter),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use funput_convert::Session;

    fn marked(text: &str) -> StyledText {
        let mut session = Session::new();
        session.set_input(text.to_string());
        session.pick_source(Some(0));
        session.set_target(1);
        session.refresh();
        styled(&session.marked(), Color::from_rgb_u8(1, 2, 3)).expect("something was lost")
    }

    /// What Slint made of it, a line at a time. It has no other way to be asked.
    fn lines(text: &StyledText) -> Vec<String> {
        format!("{text:?}")
            .split("StyledTextParagraph { text: \"")
            .skip(1)
            .map(|rest| rest.split("\", formatting").next().unwrap().to_string())
            .collect()
    }

    #[test]
    fn a_document_that_looks_like_markdown_is_shown_as_it_is() {
        let shown = lines(&marked("Ị\n\n1. *a* <b> [c](d) # e_f_\n- g & h\n  thut"));
        assert_eq!(
            shown,
            [
                "ị",
                "\\u{a0}",
                "1. *a* <b> [c](d) # e_f_",
                "- g & h",
                "\\u{a0}\\u{a0}thut"
            ]
            .map(|line| line.replace('ị', "Þ"))
        );
    }

    #[test]
    fn a_result_that_lost_nothing_stays_plain() {
        assert_eq!(styled(&[Run::default()], Color::default()), None);
    }

    /// Every line of it, or the marks would sit on the wrong letters.
    #[test]
    fn marked_letters_can_be_anywhere_on_a_line() {
        let shown = lines(&marked("LỊCH SỬA\nnƯỚC\nỊ"));
        assert_eq!(shown.len(), 3);
        assert!(shown[1].starts_with('n'), "{shown:?}");
    }
}

//! Finding the way among the lines: past headings, and from letter to letter.

use funput_desktop::Line;

use crate::ShortcutLetter;

pub(super) fn near(lines: &[Line], line: i32, by: i32) -> Option<usize> {
    let row = |at: usize| match lines[at] {
        Line::Row(index) => Some(index),
        Line::Letter(_) => None,
    };
    let at = usize::try_from(line).unwrap_or(0);
    let at = at.min(lines.len().checked_sub(1)?);
    let (mut down, mut up) = ((at..lines.len()).filter_map(row), (0..=at).rev());
    if by < 0 {
        up.find_map(row).or_else(|| down.next())
    } else {
        down.next().or_else(|| up.find_map(row))
    }
}

pub(super) fn letters(lines: &[Line]) -> Vec<ShortcutLetter> {
    let mut letters: Vec<ShortcutLetter> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if let Line::Letter(letter) = line {
            letters.push(ShortcutLetter {
                letter: letter.to_string().into(),
                first: at as i32,
                last: at as i32,
            });
        } else if let Some(letter) = letters.last_mut() {
            letter.last = at as i32;
        }
    }
    letters
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINES: [Line; 5] = [
        Line::Letter('C'),
        Line::Row(7),
        Line::Row(2),
        Line::Letter('V'),
        Line::Row(4),
    ];

    #[test]
    fn moving_skips_the_headings_and_stops_at_the_ends() {
        assert_eq!(near(&LINES, 0, 1), Some(7));
        assert_eq!(near(&LINES, 3, 1), Some(4), "down over a heading");
        assert_eq!(near(&LINES, 3, -1), Some(2), "up over it");
        assert_eq!(near(&LINES, 0, -1), Some(7), "nothing above the first");
        assert_eq!(near(&LINES, -9, -1), Some(7));
        assert_eq!(near(&LINES, 99, 1), Some(4));
        assert_eq!(near(&[], 0, 1), None);
    }

    #[test]
    fn a_letter_covers_the_rows_under_it() {
        let spans: Vec<_> = letters(&LINES)
            .into_iter()
            .map(|l| (l.letter.to_string(), l.first, l.last))
            .collect();
        assert_eq!(spans, [("C".into(), 0, 2), ("V".into(), 3, 4)]);
        assert!(letters(&LINES[1..3]).is_empty(), "a search has none");
    }
}

//! Whether a row can be saved, and saying things about one in few words.

use funput_config::Shortcut;
use funput_core::shortcut::check_trigger;

/// A note quoting another row's content has room for this many characters of it.
const QUOTE: usize = 40;

/// Why a row cannot be saved as it reads.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::ui::settings::shortcuts) enum Refusal {
    /// The trigger or the content is still blank, which needs no telling.
    Blank,
    NeverFires(String),
    /// The row at this index has the trigger already.
    Taken(usize),
}

/// Whether `row` may take the place of the one at `open`, or be added. A trigger that
/// was there before is let through whatever it is: the table can hold some that never
/// fire, and their content can still be edited.
pub(in crate::ui::settings::shortcuts) fn check(
    rows: &[Shortcut],
    open: Option<usize>,
    row: &Shortcut,
) -> Result<(), Refusal> {
    if row.trigger.is_empty() || row.expansion.trim().is_empty() {
        return Err(Refusal::Blank);
    }
    if open.is_some_and(|open| rows[open].trigger == row.trigger) {
        return Ok(());
    }
    if let Err(reason) = check_trigger(&row.trigger) {
        return Err(Refusal::NeverFires(reason.to_string()));
    }
    match rows.iter().position(|r| r.trigger == row.trigger) {
        Some(twin) => Err(Refusal::Taken(twin)),
        None => Ok(()),
    }
}

pub(super) fn quote(content: &str) -> String {
    let line: String = content.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(QUOTE) {
        Some((end, _)) => format!("{}…", line[..end].trim_end()),
        None => line,
    }
}

pub(super) fn size(content: &str) -> String {
    if content.is_empty() {
        return String::new();
    }
    let lines = content.matches('\n').count() + 1;
    format!("{lines} dòng, {} ký tự", content.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(trigger: &str, expansion: &str) -> Shortcut {
        Shortcut {
            trigger: trigger.into(),
            expansion: expansion.into(),
        }
    }

    #[test]
    fn a_row_has_to_be_whole_and_its_own() {
        let rows = [row("ck", "chuyển khoản"), row("vn", "Việt Nam")];
        let check = |open, trigger, content| check(&rows, open, &row(trigger, content));
        assert_eq!(check(None, "ct", "công ty"), Ok(()));
        assert_eq!(check(None, "", "công ty"), Err(Refusal::Blank));
        assert_eq!(check(None, "ct", " \n"), Err(Refusal::Blank));
        assert_eq!(check(None, "vn", "x"), Err(Refusal::Taken(1)));
        assert_eq!(check(Some(0), "vn", "x"), Err(Refusal::Taken(1)));
        assert_eq!(check(Some(1), "vn", "x"), Ok(()), "itself");
        assert!(matches!(
            check(None, "c t", "x"),
            Err(Refusal::NeverFires(_))
        ));
    }

    /// Rows an older build let in: their trigger stays until the user fixes it.
    #[test]
    fn a_row_that_never_fires_can_still_have_its_content_edited() {
        let rows = [row("c t", "a"), row("vn", "b"), row("vn", "c")];
        assert_eq!(check(&rows, Some(0), &row("c t", "mới")), Ok(()));
        assert_eq!(check(&rows, Some(2), &row("vn", "mới")), Ok(()));
    }

    #[test]
    fn sizes_and_quotes_read_well() {
        assert_eq!(size(""), "");
        assert_eq!(size("Xin chào\nbạn"), "2 dòng, 12 ký tự");
        assert_eq!(quote("Xin\n chào"), "Xin chào");
        assert_eq!(quote(&"đ".repeat(50)), format!("{}…", "đ".repeat(QUOTE)));
    }
}

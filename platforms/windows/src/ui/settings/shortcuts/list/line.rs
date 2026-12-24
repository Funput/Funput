//! What one line of the list shows of its row.

use funput_config::Shortcut;
use funput_desktop::locate;
use slint::{ModelRc, SharedString, VecModel};

use crate::ShortcutLine;

/// A trigger up to this long is drawn a letter a key; a longer one is a single key.
const SPELLED: usize = 4;
/// As much of a long trigger as its key has room for.
const TRIGGER: usize = 14;
/// More of the content than the widest list shows.
const PREVIEW: usize = 90;
/// How much of the content is kept before what a search found in it.
const LEAD: usize = 14;

pub(super) fn draw(row: &Shortcut, query: &str) -> ShortcutLine {
    let trigger = cut(&row.trigger, TRIGGER);
    let keys: Vec<SharedString> = if row.trigger.chars().count() <= SPELLED {
        trigger.chars().map(|c| c.to_string().into()).collect()
    } else {
        vec![trigger.into()]
    };
    let [before, hit, after] = preview(&row.expansion, query);
    ShortcutLine {
        keys: ModelRc::new(VecModel::from(keys)),
        trigger: row.trigger.as_str().into(),
        before: before.into(),
        hit: hit.into(),
        after: after.into(),
        ..Default::default()
    }
}

/// One line of `content`: up to what `query` found, that, and the rest.
fn preview(content: &str, query: &str) -> [String; 3] {
    let Some(found) = locate(content, query) else {
        return [cut(content.trim_start(), PREVIEW), "".into(), "".into()];
    };
    let before = &content[..found.start];
    let lead = match before.char_indices().rev().nth(LEAD - 1) {
        Some((at, _)) if at > 0 => format!("…{}", one_line(whole_words(&before[at..]))),
        _ => one_line(before),
    };
    [
        lead,
        cut(&content[found.clone()], PREVIEW),
        cut(&content[found.end..], PREVIEW),
    ]
}

/// `text` from its first whole word on, if it has one.
fn whole_words(text: &str) -> &str {
    let rest = text.split_once(char::is_whitespace).map(|(_, rest)| rest);
    rest.filter(|rest| !rest.trim().is_empty()).unwrap_or(text)
}

/// The first `most` characters, on one line.
fn cut(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", one_line(&text[..end])),
        None => one_line(text),
    }
}

/// Line breaks and all, a run of blanks is one space.
fn one_line(text: &str) -> String {
    let mut line = String::with_capacity(text.len());
    for c in text.chars() {
        if !c.is_whitespace() {
            line.push(c);
        } else if !line.ends_with(' ') {
            line.push(' ');
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::preview;

    #[test]
    fn a_preview_is_one_line_around_what_was_found() {
        let content = "Kính gửi anh chị,\nxin cảm ơn quý khách";
        assert_eq!(
            preview(content, "")[0],
            "Kính gửi anh chị, xin cảm ơn quý khách"
        );
        let [before, hit, after] = preview(content, "cam on");
        assert_eq!(before, "…anh chị, xin ");
        assert_eq!(hit, "cảm ơn");
        assert_eq!(after, " quý khách");
        let [before, ..] = preview("Quý khách chuyển\n\nkhoản", "khoan");
        assert_eq!(before, "…chuyển ", "not from the middle of a word");
    }
}

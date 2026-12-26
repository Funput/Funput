//! Saying what a conversion costs, in the words a window uses.
//!
//! The measuring is [`charset::Cost`]'s, in core, because a terminal needs the same
//! numbers and words them differently. What is here is the sentence — one copy, so
//! the window on Windows and the window on Linux cannot word it for themselves.

mod capped;

pub(crate) use capped::PREVIEW;
pub use capped::capped;

use funput_core::charset::{self, Charset, Cost};

use crate::Unreadable;

/// How many characters to name before the warning gets longer than it is useful.
const NAMED: usize = 6;

/// The warning line, or empty when nothing will be lost.
///
/// **Two different problems, and they are not the same sentence.** Reading can fail —
/// characters the *source* charset does not define, which means the wrong source was
/// picked or the document is damaged, and the user can act on that. Writing can fail —
/// characters the *target* cannot represent, which is a cost to accept or avoid by
/// choosing elsewhere. Reporting only the second is what let a wrong source guess pass
/// silently, which is the thing this window was built to stop.
///
/// The target line **names the characters**. A count tells someone something is wrong
/// without telling them where to look, and a conversion that quietly drops `Ề` from a
/// letterhead is the failure the whole window exists to prevent.
///
/// `normalized` is deliberately not mentioned: converting to Unicode tổ hợp respells
/// every toned vowel and loses nothing, so counting it would teach people to ignore
/// this line.
pub fn warning(cost: &Cost, from: Charset, to: Charset) -> String {
    let mut lines = Vec::new();
    if cost.undefined > 0 {
        lines.push(format!(
            "{} chữ không thuộc {}, có thể bảng mã nguồn chọn sai, hoặc tệp đã hỏng",
            cost.undefined,
            from.name()
        ));
    }
    if !cost.lost.is_empty() {
        lines.push(target_line(&cost.lost, to));
    }
    lines.join("\n")
}

/// The same cost in a few words, or empty.
///
/// One sentence, the one to act on first: a document that was read wrong says so before it
/// says what it lost on the way out.
pub fn brief(cost: &Cost, to: Charset) -> String {
    if cost.undefined > 0 {
        return format!("{} chữ đọc không ra", cost.undefined);
    }
    match cost.unrepresentable {
        0 => String::new(),
        lost if cost.lost.iter().all(|&letter| falls_to_lower(letter, to)) => {
            format!("{lost} chữ hoa thành chữ thường")
        }
        lost => format!("{lost} chữ không có trong {}", to.name()),
    }
}

/// TCVN3 has no capitals with a tone: they come out as the small letter.
fn falls_to_lower(letter: char, to: Charset) -> bool {
    let out = charset::render(&charset::read(&letter.to_string(), Charset::Unicode), to);
    letter.is_uppercase()
        && charset::read(&out.text, to)
            .text
            .chars()
            .eq(letter.to_lowercase())
}

/// What the target cannot represent, named rather than counted.
fn target_line(lost: &[char], to: Charset) -> String {
    let shown: String = lost
        .iter()
        .take(NAMED)
        .map(char::to_string)
        .collect::<Vec<_>>()
        .join("  ");
    let rest = lost.len().saturating_sub(NAMED);
    let tail = if rest > 0 {
        format!(" và {rest} chữ khác")
    } else {
        String::new()
    };
    format!(
        "{} chữ không có trong {}:  {shown}{tail}",
        lost.len(),
        to.name()
    )
}

/// The files a drop could not read, named — or empty when it read them all.
///
/// **Named, not counted**, for the same reason the warning above names characters:
/// ten files dropped and eight rows shown is a question a number cannot answer, and
/// the reason separates "fix the permissions" from "that file is not what you think
/// it is".
pub fn unreadable_line(files: &[Unreadable]) -> String {
    if files.is_empty() {
        return String::new();
    }
    let named: Vec<String> = files
        .iter()
        .take(NAMED)
        .map(|file| format!("{} ({})", file.name, file.reason))
        .collect();
    let rest = files.len().saturating_sub(NAMED);
    let tail = if rest > 0 {
        format!(" và {rest} tệp khác")
    } else {
        String::new()
    };
    format!("Không đọc được: {}{tail}", named.join(", "))
}

#[cfg(test)]
mod tests;

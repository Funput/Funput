//! What the book keeps about one row.

use funput_config::Shortcut;

use super::search::fold;

/// Heading for triggers that open with a symbol or a digit (`;ct`, `2k`).
const NO_LETTER: char = '#';

/// Longer than this many characters, content is a passage: about what one line of the
/// list has room for.
const ONE_LINE: usize = 40;

#[derive(Debug)]
pub(super) struct Entry {
    /// Its first letter, without marks: the heading it is listed under.
    pub letter: char,
    pub long: bool,
    /// Trigger and content as a search reads them.
    trigger: String,
    content: String,
    /// The trigger in lowercase, marks kept: settles the order of `di` and `đi`.
    lower: String,
}

/// How well a row matches a search; the smaller the better.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rank {
    Whole,
    Opens,
    Trigger,
    Content,
}

impl Entry {
    pub fn new(row: &Shortcut) -> Self {
        let trigger = fold(&row.trigger);
        let letter = trigger
            .chars()
            .next()
            .filter(|c| c.is_alphabetic())
            .and_then(|c| c.to_uppercase().next())
            .unwrap_or(NO_LETTER);
        Self {
            letter,
            long: row.expansion.contains('\n') || row.expansion.chars().nth(ONE_LINE).is_some(),
            content: fold(&row.expansion),
            lower: row.trigger.to_lowercase(),
            trigger,
        }
    }

    /// Sorts the way a reader looks a trigger up: by its letters without tone marks or
    /// case (`đi` next to `di`, `Ăn` next to `an`), then by the exact lowercase spelling
    /// so the plain letter comes before its marked forms. Symbols and digits go first,
    /// under one heading.
    pub fn place(&self) -> impl Ord + '_ {
        let has_letter = self.letter != NO_LETTER;
        (has_letter, self.trigger.as_str(), self.lower.as_str())
    }

    /// How this row matches `query`, or `None` when it does not.
    pub fn rank(&self, query: &str) -> Option<Rank> {
        match self.trigger.find(query) {
            Some(0) if self.trigger.len() == query.len() => Some(Rank::Whole),
            Some(0) => Some(Rank::Opens),
            Some(_) => Some(Rank::Trigger),
            None => self.content.contains(query).then_some(Rank::Content),
        }
    }
}

//! A few words of the document, for where a whole pane is too much: a line of it under
//! each charset of a menu, and its opening before and after.

use funput_core::charset::{self, Charset};

use crate::casing::{self, Casing};
use crate::session::Session;
use crate::text::{PREVIEW, capped};
use crate::{at, index_of};

/// How much of the document is looked through for a line worth showing.
const SEARCHED: usize = 2_000;
/// The longest line, in characters.
const LINE: usize = 60;
/// How many words the opening is.
const WORDS: usize = 4;

/// The opening of a document, as it is and as it comes out.
#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Glance {
    pub before: String,
    /// Empty while nothing says what the document is.
    pub after: String,
}

/// The opening of a text in an old charset, and of the Vietnamese it holds. `None` when it
/// is ordinary Unicode already, or nothing we know.
pub fn glance(text: &str) -> Option<Glance> {
    let from = charset::detect(text).filter(|&from| index_of(from) != Some(0))?;
    let line = telling_line(text);
    Some(Glance {
        before: opening(&line),
        after: opening(&charset::read(&line, from).text),
    })
}

impl Session {
    /// The document on screen as a pane shows it, whoever's it is, and whether that is all
    /// of it. For a shell that has to fill its own field: a paste too long for one, or a text
    /// that was turned round.
    pub fn page(&self) -> (String, bool) {
        let text = self.text();
        let whole = text.chars().nth(PREVIEW).is_none();
        if self.open_file().is_some() || !whole {
            return (capped(text), whole);
        }
        // This one comes back corrected, so nothing in it may be replaced on the way.
        (text.replace("\r\n", "\n").replace('\r', "\n"), whole)
    }

    /// The opening of the document on screen.
    pub fn glance(&self) -> Glance {
        let (text, from) = self.sample();
        let line = telling_line(text);
        Glance {
            before: opening(&line),
            after: from
                .map(|from| opening(&self.written(&line, from, self.target)))
                .unwrap_or_default(),
        }
    }

    /// One line of the document read as each charset, in the order of `charset::ALL`: the
    /// right one is the one that can be read.
    pub fn read_as_each(&self) -> Vec<String> {
        let line = telling_line(self.text());
        (0..charset::ALL.len())
            .map(|source| charset::read(&line, at(source)).text)
            .collect()
    }

    /// The same line of the result, spelled the way each charset would.
    pub fn written_as_each(&self) -> Vec<String> {
        let (text, from) = self.sample();
        let line = telling_line(text);
        (0..charset::ALL.len())
            .map(|target| match from {
                Some(from) => self.written(&line, from, target),
                None => line.clone(),
            })
            .collect()
    }

    fn written(&self, line: &str, from: Charset, target: usize) -> String {
        casing::render(line, from, &self.casing, at(target)).text
    }

    /// What to show a few words of: the document on screen or, for a batch that is only a
    /// list, the first file whose charset is known.
    fn sample(&self) -> (&str, Option<Charset>) {
        let known = || self.files.iter().find(|file| file.charset.is_some());
        match self.open_file().or_else(known) {
            Some(file) => (&file.text, file.charset),
            None => (self.text(), self.source_index().map(at)),
        }
    }
}

/// The start of a file, on one line: its Vietnamese if we know what it is.
pub(super) fn snippet(text: &str, from: Option<Charset>) -> String {
    let head: String = text.chars().take(4 * LINE).collect();
    let head = match from {
        Some(from) => casing::render(&head, from, &Casing::default(), at(0)).text,
        None => head,
    };
    let line = capped(&head)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    line.chars().take(2 * LINE).collect()
}

/// The first line with a letter outside ASCII, which is where charsets differ, or the
/// first line with anything on it.
fn telling_line(text: &str) -> String {
    let head: String = text.chars().take(SEARCHED).collect();
    let head = capped(&head);
    let line = head
        .lines()
        .find(|line| !line.is_ascii())
        .or_else(|| head.lines().find(|line| !line.trim().is_empty()))
        .unwrap_or_default()
        .trim();
    line.chars().take(LINE).collect()
}

fn opening(line: &str) -> String {
    line.split_whitespace()
        .take(WORDS)
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_text_is_recognised_and_read() {
        let seen = glance("Kinh gui\nViÖt Nam, Hµ Néi m\u{ee}a thu").unwrap();
        assert_eq!(seen.before, "ViÖt Nam, Hµ Néi");
        assert_eq!(seen.after, "Việt Nam, Hà Nội");
    }

    #[test]
    fn unicode_and_plain_text_have_nothing_to_offer() {
        assert_eq!(glance("Việt Nam, Hà Nội mùa thu"), None);
        assert_eq!(glance("the quick brown fox"), None);
        assert_eq!(glance(""), None);
    }

    /// Each line of the two menus is what picking it would give.
    #[test]
    fn the_menus_show_the_document_under_every_charset() {
        let mut session = Session::new();
        session.set_input("Hello\nViÖt Nam".to_string());
        session.refresh();
        let read = session.read_as_each();
        assert_eq!(read.len(), charset::ALL.len());
        assert_eq!((&read[0][..], &read[1][..]), ("ViÖt Nam", "Việt Nam"));
        assert_eq!(session.written_as_each()[..2], ["Việt Nam", "ViÖt Nam"]);
        assert_eq!(session.glance().after, "Việt Nam");
    }

    #[test]
    fn a_snippet_is_one_line_and_can_be_read() {
        let text = "ViÖt Nam\r\n\r\n  Hµ Néi\n";
        assert_eq!(snippet(text, Some(at(1))), "Việt Nam Hà Nội");
        assert_eq!(snippet(text, None), "ViÖt Nam Hµ Néi");
    }
}

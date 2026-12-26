//! What a button does, as opposed to everything the window shows.
//!
//! Each one asks [`Session::conversion`] the same question the panes ask, so what is
//! copied, what is saved and what is on screen cannot disagree about which document
//! is being converted. That rule used to exist in three places in the Windows shell
//! and was wrong in one of them.

use funput_core::charset::Charset;

use crate::at;
use crate::batch::{self, Entry, Outcome};
use crate::casing::{self, Casing};

use super::Session;

/// A batch, ready to be written on whatever thread the shell picks.
///
/// Writing every file in a drop is I/O, and which thread that belongs on is the shell's
/// call: GTK reaches for `gio::spawn_blocking` and Slint for a thread plus
/// `invoke_from_event_loop`. So the session hands out the work instead of doing it.
pub struct Job {
    entries: Vec<Entry>,
    casing: Casing,
    target: Charset,
}

impl Job {
    pub fn run(self) -> Outcome {
        self.run_with(|_| {})
    }

    /// The same, saying after each file how many have been dealt with.
    pub fn run_with(self, on_file: impl FnMut(usize)) -> Outcome {
        batch::write_all(&self.entries, &self.casing, self.target, on_file)
    }
}

impl Session {
    /// The whole converted document, for the clipboard — **not** the capped preview,
    /// which would hand over a document with its tail quietly missing.
    pub fn result_text(&self) -> Option<String> {
        self.conversion()
            .map(|(text, from, to)| casing::render(text, from, &self.casing, to).text)
    }

    /// The bytes to save. A legacy target stores one byte per letter, and writing the
    /// same characters as UTF-8 would produce a file `.VnTime` cannot read back.
    pub fn save_bytes(&self) -> Option<Vec<u8>> {
        self.conversion()
            .map(|(text, from, to)| casing::render(text, from, &self.casing, to).bytes)
    }

    /// The batch as a unit of work that can leave this thread.
    pub fn batch_job(&self) -> Job {
        Job {
            entries: self.files.clone(),
            casing: self.casing.clone(),
            target: at(self.target),
        }
    }
}

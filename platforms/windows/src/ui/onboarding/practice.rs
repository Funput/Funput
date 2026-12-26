//! The word to try: typed by the engine, and followed key by key.

use funput_config::Settings;
use funput_desktop::Trial;
use slint::platform::Key;

use super::samples::{WORD, samples};
use crate::ui::trial::{is_typed, press};

pub(super) struct Practice {
    trial: Trial,
    /// The keys that made the text, as far as they are still in it.
    keys: Vec<char>,
    /// The keys to press for the word.
    pub asked: &'static str,
}

impl Practice {
    pub fn new(settings: Settings) -> Self {
        Self {
            asked: samples(settings.method).word,
            trial: Trial::new(settings),
            keys: Vec::new(),
        }
    }

    pub fn press(&mut self, text: &str) {
        if !press(&mut self.trial, text) {
            return;
        }
        match text.chars().next() {
            Some(c) if c == char::from(Key::Backspace) => {
                self.keys.pop();
            }
            Some(c) if is_typed(c) => self.keys.extend(c.to_lowercase()),
            _ => {}
        }
        // Backspace takes a letter, which may have been more than one key.
        if self.text().is_empty() {
            self.keys.clear();
        }
    }

    pub fn text(&self) -> &str {
        self.trial.text()
    }

    /// The word is there, whatever comes after it and whichever way it was typed.
    pub fn done(&self) -> bool {
        self.text().to_lowercase().starts_with(WORD)
    }

    /// How many of the keys asked for have been pressed, in their order.
    pub fn followed(&self) -> usize {
        if self.done() {
            return self.asked.len();
        }
        let pressed = self.asked.chars().zip(&self.keys);
        pressed.take_while(|(asked, key)| asked == *key).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::models::METHODS;
    use funput_config::Method;

    fn practice(method: Method) -> Practice {
        Practice::new(Settings {
            method,
            ..Settings::default()
        })
    }

    fn type_all(practice: &mut Practice, keys: &str) {
        for key in keys.chars() {
            practice.press(&key.to_string());
        }
    }

    #[test]
    fn each_key_asked_for_lights_the_next() {
        for method in METHODS {
            let mut practice = practice(method);
            for (i, key) in samples(method).word.chars().enumerate() {
                assert_eq!((practice.followed(), practice.done()), (i, false));
                practice.press(&key.to_string());
            }
            assert_eq!(practice.text(), WORD);
            assert!(practice.done());
            assert_eq!(practice.followed(), samples(method).word.len());
        }
    }

    #[test]
    fn a_wrong_key_lights_nothing_and_backspace_takes_it_back() {
        let mut practice = practice(Method::Telex);
        type_all(&mut practice, "chx");
        assert_eq!(practice.followed(), 2);
        practice.press(&char::from(Key::Backspace).to_string());
        practice.press("a");
        assert_eq!(practice.followed(), 3);
    }

    /// Capitals, the mark before the last letter, and more words after it.
    #[test]
    fn the_word_counts_however_it_is_typed() {
        for keys in ["CHAOF", "Chafo", "chaof banj"] {
            let mut practice = practice(Method::Telex);
            type_all(&mut practice, keys);
            assert!(practice.done(), "{}", practice.text());
        }
    }

    #[test]
    fn keys_that_type_nothing_leave_it_alone() {
        let mut practice = practice(Method::Telex);
        practice.press(&char::from(Key::LeftArrow).to_string());
        practice.press("");
        assert_eq!((practice.text(), practice.followed()), ("", 0));
    }
}

//! What the pictures of the page show. The tests type every one of them.

use crate::EnglishSamples;
use crate::ui::models::{keycaps, letter_caps};

pub(super) struct Samples {
    before: &'static str,
    /// An English word, at each of [`funput_config::EnglishLevel::ALL`]. The last is how
    /// it is spelled, and so the keys that type it.
    words: [&'static str; 4],
    accented: &'static str,
    flipped: &'static str,
    /// Typed with Ctrl pressed in between, and what that gives with the setting on, off.
    split: (&'static str, &'static str),
    kept: &'static str,
    unkept: &'static str,
}

pub(super) const TELEX: Samples = Samples {
    before: "Uống",
    words: ["cofê", "cofee", "coffee", "coffee"],
    accented: "tét",
    flipped: "test",
    split: ("vo", "ws"),
    kept: "vows",
    unkept: "vớ",
};

/// Here a W is a letter of its own, ư: "vows" cut in two would come to "voứ".
pub(super) const TELEX_PLUS: Samples = Samples {
    split: ("lo", "st"),
    kept: "lost",
    unkept: "lót",
    ..TELEX
};

pub(super) const VNI: Samples = Samples {
    before: "Vào",
    // A digit is how VNI writes a tone, so the engine never takes a word with one for a
    // finished English word: the third level leaves it.
    words: ["Teám", "Team1", "Teám", "Team1"],
    accented: "Cá",
    flipped: "Ca1",
    split: ("A", "1"),
    kept: "A1",
    unkept: "Á",
};

impl Samples {
    pub fn show(&self) -> EnglishSamples {
        EnglishSamples {
            before: self.before.into(),
            words: keycaps(&self.words.map(String::from)),
            keys: letter_caps(self.words[3]),
            accented: self.accented.into(),
            flipped: self.flipped.into(),
            head: letter_caps(self.split.0),
            tail: letter_caps(self.split.1),
            kept: self.kept.into(),
            unkept: self.unkept.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use funput_config::{EnglishLevel, Method, Settings};
    use funput_desktop::Trial;

    const PAGES: [(Method, Samples); 3] = [
        (Method::Telex, TELEX),
        (Method::TelexAdvanced, TELEX_PLUS),
        (Method::Vni, VNI),
    ];

    fn trial(method: Method, change: impl FnOnce(&mut Settings)) -> Trial {
        let mut settings = Settings {
            method,
            auto_capitalize: false,
            ..Settings::default()
        };
        change(&mut settings);
        Trial::new(settings)
    }

    /// The text after typing `keys` too.
    fn typed<'a>(trial: &'a mut Trial, keys: &str) -> &'a str {
        keys.chars().for_each(|key| trial.key(key));
        trial.text()
    }

    #[test]
    fn the_word_comes_out_as_each_level_shows_it() {
        for (method, samples) in PAGES {
            for (level, shown) in EnglishLevel::ALL.into_iter().zip(samples.words) {
                let mut trial = trial(method, |settings| level.apply(settings));
                let word = typed(&mut trial, samples.words[3]);
                if level == EnglishLevel::FixedAfterWord {
                    assert_eq!(word, samples.words[0], "{method:?} did not wait");
                    trial.key(' ');
                }
                assert_eq!(trial.text().trim_end(), shown, "{method:?} {level:?}");
            }
        }
    }

    /// The page then shows it as the last level does, see `spared` in page.slint.
    #[test]
    fn the_spelling_check_left_on_at_the_third_level_keeps_the_word_as_typed() {
        for (method, samples) in PAGES {
            let mut trial = trial(method, |settings| {
                EnglishLevel::FixedAfterWord.apply(settings);
                settings.spell_check = true;
                assert_eq!(EnglishLevel::of(settings), EnglishLevel::FixedAfterWord);
            });
            typed(&mut trial, samples.words[3]);
            trial.key(' ');
            assert_eq!(trial.text().trim_end(), samples.words[3], "{method:?}");
        }
    }

    #[test]
    fn the_word_before_it_is_vietnamese_at_every_level() {
        for (method, before, keys) in [
            (Method::Telex, TELEX.before, "Uoongs "),
            (Method::Vni, VNI.before, "Va2o "),
        ] {
            for level in EnglishLevel::ALL {
                let mut trial = trial(method, |settings| level.apply(settings));
                assert_eq!(typed(&mut trial, keys).trim_end(), before, "{level:?}");
            }
        }
    }

    #[test]
    fn the_word_just_typed_flips_to_what_the_card_shows() {
        for (method, samples) in PAGES {
            let mut trial = trial(method, |_| ());
            assert_eq!(typed(&mut trial, samples.flipped), samples.accented);
            trial.flip();
            assert_eq!(trial.text(), samples.flipped);
        }
    }

    #[test]
    fn ctrl_halfway_keeps_the_word_only_while_it_is_on() {
        for (method, samples) in PAGES {
            for (on, shown) in [(true, samples.kept), (false, samples.unkept)] {
                let mut trial = trial(method, |settings| settings.ctrl_seals_word = on);
                typed(&mut trial, samples.split.0);
                trial.ctrl();
                let word = typed(&mut trial, samples.split.1);
                assert_eq!(word, shown, "{method:?} {on}");
            }
        }
    }
}

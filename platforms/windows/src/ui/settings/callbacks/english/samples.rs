//! What the pictures of the page show. The tests type every one of them.

use crate::EnglishSamples;
use crate::ui::models::keycaps;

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
        let caps = |typed: &str| {
            let caps: Vec<String> = typed.to_uppercase().chars().map(String::from).collect();
            keycaps(&caps)
        };
        EnglishSamples {
            before: self.before.into(),
            words: keycaps(&self.words.map(String::from)),
            keys: caps(self.words[3]),
            accented: self.accented.into(),
            flipped: self.flipped.into(),
            head: caps(self.split.0),
            tail: caps(self.split.1),
            kept: self.kept.into(),
            unkept: self.unkept.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use funput_config::{EnglishLevel, Method, Settings};
    use funput_desktop::{ImeResult, KeySource, Mods, ShellState, plan_inject};

    /// Types into a text of its own the way the hook types into an app.
    struct Typist {
        shell: ShellState,
        text: String,
    }

    impl Typist {
        fn new(settings: Settings) -> Self {
            let mut shell = ShellState::new(None);
            shell.replace_settings(settings);
            let text = String::new();
            Self { shell, text }
        }

        fn apply(&mut self, result: &ImeResult) -> bool {
            let Some(plan) = plan_inject(result) else {
                return false;
            };
            for _ in 0..plan.backspaces {
                self.text.pop();
            }
            self.text.push_str(&result.output);
            true
        }

        fn keys(&mut self, keys: &str) -> &mut Self {
            for key in keys.chars() {
                let result = self.shell.process_key(key, KeySource::Standard);
                if !self.apply(&result) {
                    self.text.push(key);
                }
            }
            self
        }

        fn flip(&mut self) -> &mut Self {
            let result = self.shell.flip_composing();
            self.apply(&result);
            self
        }

        fn ctrl(&mut self) -> &mut Self {
            self.shell.seal_word(Mods {
                ctrl: true,
                ..Mods::default()
            });
            self
        }
    }

    const PAGES: [(Method, Samples); 3] = [
        (Method::Telex, TELEX),
        (Method::TelexAdvanced, TELEX_PLUS),
        (Method::Vni, VNI),
    ];

    fn typist(method: Method, change: impl FnOnce(&mut Settings)) -> Typist {
        let mut settings = Settings {
            method,
            enabled: true,
            auto_capitalize: false,
            ..Settings::default()
        };
        change(&mut settings);
        Typist::new(settings)
    }

    #[test]
    fn the_word_comes_out_as_each_level_shows_it() {
        for (method, samples) in PAGES {
            for (level, shown) in EnglishLevel::ALL.into_iter().zip(samples.words) {
                let mut typist = typist(method, |settings| level.apply(settings));
                typist.keys(samples.words[3]);
                if level == EnglishLevel::FixedAfterWord {
                    assert_eq!(typist.text, samples.words[0], "{method:?} did not wait");
                    typist.keys(" ");
                }
                assert_eq!(typist.text.trim_end(), shown, "{method:?} {level:?}");
            }
        }
    }

    #[test]
    fn the_word_before_it_is_vietnamese_at_every_level() {
        for (method, before, keys) in [
            (Method::Telex, TELEX.before, "Uoongs "),
            (Method::Vni, VNI.before, "Va2o "),
        ] {
            for level in EnglishLevel::ALL {
                let mut typist = typist(method, |settings| level.apply(settings));
                assert_eq!(typist.keys(keys).text.trim_end(), before, "{level:?}");
            }
        }
    }

    #[test]
    fn the_word_just_typed_flips_to_what_the_card_shows() {
        for (method, samples) in PAGES {
            let mut typist = typist(method, |_| ());
            assert_eq!(typist.keys(samples.flipped).text, samples.accented);
            assert_eq!(typist.flip().text, samples.flipped);
        }
    }

    #[test]
    fn ctrl_halfway_keeps_the_word_only_while_it_is_on() {
        for (method, samples) in PAGES {
            for (on, shown) in [(true, samples.kept), (false, samples.unkept)] {
                let mut typist = typist(method, |settings| settings.ctrl_seals_word = on);
                typist.keys(samples.split.0).ctrl().keys(samples.split.1);
                assert_eq!(typist.text, shown, "{method:?} {on}");
            }
        }
    }
}

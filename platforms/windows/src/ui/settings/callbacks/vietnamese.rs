//! "Tiếng Việt": how what is typed is spelled.
//!
//! Rust is the source of truth: every press is written through `commands`, then what the
//! settings say is shown again, see `on!`.

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::shared::{commands, shell};
use crate::ui::models;
use crate::{Onset, SettingsWindow, ToneSample, Vietnamese};
use funput_config::{ExtraOnsetLetters, OnsetLetter, Settings, ToneStyle};

/// The words in the picture and on the slider, by the older rules and the newer.
const TONES: [(&str, &str); 2] = [("Hòa", "hòa, thúy"), ("Hoà", "hoà, thuý")];
/// What types the word in the picture.
const TONE_KEYS: &str = "Hoaf";
const TONE_KEYS_VNI: &str = "Hoa2";

pub(super) fn wire(window: &SettingsWindow) {
    let page = window.global::<Vietnamese>();
    let sample = |(word, pair): (&str, &str)| ToneSample {
        word: word.into(),
        pair: pair.into(),
    };
    page.set_tones(ModelRc::new(VecModel::from_iter(TONES.map(sample))));
    page.set_tone_keys(models::letter_caps(TONE_KEYS));
    page.set_tone_keys_vni(models::letter_caps(TONE_KEYS_VNI));

    on!(Vietnamese::on_set_modern_tones, show, |window, on| {
        commands::set_tone_style(match on {
            true => ToneStyle::Modern,
            false => ToneStyle::Traditional,
        });
    });
    on!(Vietnamese::on_set_onset, show, |window, index, on| {
        if let Some(letter) = OnsetLetter::ALL.get(index as usize) {
            commands::set_extra_onsets(shell::read(|s| s.extra_onsets).with(*letter, on));
        }
    });
    on!(Vietnamese::on_set_brackets, show, |window, on| {
        commands::set_bracket_vowels(on);
    });
    on!(Vietnamese::on_set_auto_capitalize, show, |window, on| {
        commands::set_auto_capitalize(on);
    });
}

/// Show the page as `settings` stand, all but the typing method; see
/// [`super::show_method`].
pub(in crate::ui::settings) fn show(window: &SettingsWindow, settings: &Settings) {
    let page = window.global::<Vietnamese>();
    page.set_modern_tones(settings.tone_style == ToneStyle::Modern);
    page.set_brackets(settings.bracket_vowels);
    page.set_auto_capitalize(settings.auto_capitalize);
    page.set_any_onset(!settings.extra_onsets.is_empty());

    let onsets = onsets(settings.extra_onsets);
    let shown = page.get_onsets();
    if shown.row_count() != onsets.len() {
        page.set_onsets(ModelRc::new(VecModel::from(onsets)));
        return;
    }
    // Row by row: a new model would put new keys under the pointer in the middle of a press.
    for (index, onset) in onsets.into_iter().enumerate() {
        if shown.row_data(index).as_ref() != Some(&onset) {
            shown.set_row_data(index, onset);
        }
    }
}

/// A key per letter, in the order of [`OnsetLetter::ALL`].
fn onsets(admitted: ExtraOnsetLetters) -> Vec<Onset> {
    let onset = |letter: OnsetLetter| Onset {
        letter: letter.symbol().to_string().into(),
        example: example(letter).into(),
        // A `w` alone is ư there.
        telex_plus: match letter {
            OnsetLetter::W => "gõ ww".into(),
            _ => "".into(),
        },
        on: admitted.contains(letter),
    };
    OnsetLetter::ALL.into_iter().map(onset).collect()
}

/// The first of its examples: there is room for one.
fn example(letter: OnsetLetter) -> &'static str {
    letter.examples().split(',').next().unwrap_or_default()
}

/// Here the engine types the examples of the page. The brackets and the sentence it shows
/// are drawn in Slint, so for those two the words below are copies.
#[cfg(test)]
mod tests {
    use super::*;
    use funput_config::Method;
    use funput_desktop::Trial;

    const METHODS: [Method; 3] = [Method::Telex, Method::TelexAdvanced, Method::Vni];

    fn typed(keys: &str, settings: Settings) -> String {
        let mut trial = Trial::new(settings);
        keys.chars().for_each(|c| trial.key(c));
        trial.text().to_owned()
    }

    fn with(method: Method) -> Settings {
        Settings {
            method,
            ..Settings::default()
        }
    }

    #[test]
    fn tones_go_where_the_slider_says() {
        for method in METHODS {
            let (word_keys, pair_keys) = match method {
                Method::Vni => (TONE_KEYS_VNI, "hoa2, thuy1"),
                _ => (TONE_KEYS, "hoaf, thuys"),
            };
            let styles = [ToneStyle::Traditional, ToneStyle::Modern];
            for (tone_style, (word, pair)) in styles.into_iter().zip(TONES) {
                let settings = Settings {
                    tone_style,
                    ..with(method)
                };
                assert_eq!(typed(word_keys, settings.clone()), word, "{method:?}");
                assert_eq!(typed(pair_keys, settings), pair, "{method:?}");
            }
        }
    }

    #[test]
    fn an_admitted_letter_writes_its_example() {
        let keys = |method, letter| match (method, letter) {
            (Method::Vni, OnsetLetter::Z) => "zo6",
            (Method::Vni, OnsetLetter::F) => "fai3",
            (Method::Vni, OnsetLetter::W) => "wa1",
            (Method::Vni, OnsetLetter::J) => "jo72",
            (_, OnsetLetter::Z) => "zoo",
            (_, OnsetLetter::F) => "fair",
            (Method::TelexAdvanced, OnsetLetter::W) => "wwas",
            (_, OnsetLetter::W) => "was",
            (_, OnsetLetter::J) => "jowf",
        };
        for method in METHODS {
            for letter in OnsetLetter::ALL {
                let keys = keys(method, letter);
                let text = |on| {
                    let settings = Settings {
                        extra_onsets: ExtraOnsetLetters::NONE.with(letter, on),
                        ..with(method)
                    };
                    typed(keys, settings)
                };
                assert_eq!(text(true), example(letter), "{method:?} {keys}");
                assert_ne!(text(false), example(letter), "{method:?} {keys}");
            }
        }
    }

    #[test]
    fn telex_plus_needs_w_twice() {
        let settings = Settings {
            extra_onsets: ExtraOnsetLetters::ALL,
            ..with(Method::TelexAdvanced)
        };
        assert_eq!(typed("w", settings.clone()), "ư");
        assert_eq!(typed("ww", settings), "w");
        let hints: Vec<Onset> = onsets(ExtraOnsetLetters::ALL);
        for onset in hints {
            assert_eq!(onset.telex_plus.is_empty(), onset.letter != "w");
        }
    }

    #[test]
    fn the_brackets_are_vowels_in_telex_plus_alone() {
        for method in METHODS {
            for on in [true, false] {
                let text = |keys| {
                    let settings = Settings {
                        bracket_vowels: on,
                        ..with(method)
                    };
                    typed(keys, settings)
                };
                let vowels = on && method == Method::TelexAdvanced;
                let expected = if vowels { ["ơ", "ư"] } else { ["[", "]"] };
                assert_eq!([text("["), text("]")], expected, "{method:?} {on}");
            }
        }
    }

    #[test]
    fn a_sentence_starts_with_a_capital_when_told_to() {
        for (auto_capitalize, expected) in [(true, "A. Xin chào"), (false, "A. xin chào")] {
            let settings = Settings {
                auto_capitalize,
                ..with(Method::Telex)
            };
            assert_eq!(typed("A. xin chaof", settings), expected);
        }
    }

    #[test]
    fn a_key_is_lit_while_its_letter_is_admitted() {
        let lit = |id| -> String {
            let onsets = onsets(ExtraOnsetLetters::from_id(id)).into_iter();
            onsets
                .filter(|o| o.on)
                .map(|o| o.letter.to_string())
                .collect()
        };
        assert_eq!(lit("jz"), "zj");
        assert_eq!(lit(""), "");
    }
}

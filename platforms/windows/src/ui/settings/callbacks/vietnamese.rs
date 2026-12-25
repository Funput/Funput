//! "Tiếng Việt": how what is typed is spelled.
//!
//! Rust is the source of truth: every press is written through `commands`, then what the
//! settings say is shown again.

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::shared::{commands, shell};
use crate::{Onset, SettingsWindow, Vietnamese};
use funput_config::{ExtraOnsetLetters, OnsetLetter, Settings, ToneStyle};

pub(super) fn wire(window: &SettingsWindow) {
    let page = window.global::<Vietnamese>();

    let weak = window.as_weak();
    page.on_set_modern_tones(move |on| {
        commands::set_tone_style(match on {
            true => ToneStyle::Modern,
            false => ToneStyle::Traditional,
        });
        reflect(&weak);
    });

    let weak = window.as_weak();
    page.on_set_onset(move |index, on| {
        if let Some(letter) = OnsetLetter::ALL.get(index as usize) {
            commands::set_extra_onsets(shell::snapshot().extra_onsets.with(*letter, on));
            reflect(&weak);
        }
    });

    let weak = window.as_weak();
    page.on_set_brackets(move |on| {
        commands::set_bracket_vowels(on);
        reflect(&weak);
    });

    let weak = window.as_weak();
    page.on_set_auto_capitalize(move |on| {
        commands::set_auto_capitalize(on);
        reflect(&weak);
    });
}

fn reflect(weak: &slint::Weak<SettingsWindow>) {
    if let Some(window) = weak.upgrade() {
        show(&window, &shell::snapshot());
    }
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

/// The page draws what the keys type; here the engine types them.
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
            let hoa = if method == Method::Vni {
                "Hoa2"
            } else {
                "Hoaf"
            };
            let thuy = if method == Method::Vni {
                "thuy1"
            } else {
                "thuys"
            };
            for (tone_style, expected) in [
                (ToneStyle::Modern, ["Hoà", "thuý"]),
                (ToneStyle::Traditional, ["Hòa", "thúy"]),
            ] {
                let settings = Settings {
                    tone_style,
                    ..with(method)
                };
                assert_eq!(typed(hoa, settings.clone()), expected[0], "{method:?}");
                assert_eq!(typed(thuy, settings), expected[1], "{method:?}");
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

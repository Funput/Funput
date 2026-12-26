//! What each typing method shows of itself. Nothing here is an imitation: the greeting is
//! what the engine makes of its keys, and the tests type the rest.

use funput_config::{Method, Settings};
use funput_desktop::Trial;
use slint::{ModelRc, SharedString, VecModel};

use crate::ui::models::{METHODS, letter_caps, method_name};
use crate::{MethodOption, TypedKey};

/// The word to try, and the one the greeting ends with.
pub(super) const WORD: &str = "chào";

pub(super) struct Samples {
    /// The letter that tells it from the other methods, and its keys.
    letter: (&'static str, &'static str),
    /// The keys of "nước", and the places of those that make its marks.
    water: (&'static str, [usize; 3]),
    /// The keys of [`WORD`].
    pub word: &'static str,
}

pub(super) const fn samples(method: Method) -> &'static Samples {
    match method {
        Method::Telex => &Samples {
            letter: ("as", "á"),
            water: ("nuwowcs", [2, 4, 6]),
            word: "chaof",
        },
        Method::TelexAdvanced => &Samples {
            letter: ("[", "ơ"),
            water: ("n][cs", [1, 2, 4]),
            word: "chaof",
        },
        Method::Vni => &Samples {
            letter: ("a1", "á"),
            water: ("nu7o7c1", [2, 4, 6]),
            word: "chao2",
        },
    }
}

/// The methods to pick from, in the order of [`METHODS`].
pub(super) fn options() -> ModelRc<MethodOption> {
    let options = METHODS.map(|method| {
        let (keys, gives) = samples(method).letter;
        MethodOption {
            name: method_name(method).into(),
            keys: letter_caps(keys),
            gives: gives.into(),
        }
    });
    ModelRc::new(VecModel::from_iter(options))
}

/// The keys of "nước", those that make its marks lit.
pub(super) fn water_keys(method: Method) -> ModelRc<TypedKey> {
    let (keys, marks) = &samples(method).water;
    typed_keys(keys, |i| marks.contains(&i))
}

pub(super) fn typed_keys(keys: &str, lit: impl Fn(usize) -> bool) -> ModelRc<TypedKey> {
    let keys = keys.chars().enumerate().map(|(i, key)| TypedKey {
        text: key.to_uppercase().to_string().trim().into(),
        lit: lit(i),
    });
    ModelRc::new(VecModel::from_iter(keys))
}

fn greeting_typed(method: Method) -> String {
    format!("Xin {}", samples(method).word)
}

pub(super) fn greeting_keys(method: Method) -> ModelRc<TypedKey> {
    typed_keys(&greeting_typed(method), |_| true)
}

/// What the greeting reads after each of its keys, starting from nothing.
pub(super) fn greeting(method: Method) -> Vec<SharedString> {
    let mut trial = Trial::new(Settings {
        method,
        ..Settings::default()
    });
    let mut shown = vec![SharedString::default()];
    for key in greeting_typed(method).chars() {
        trial.key(key);
        shown.push(trial.text().into());
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(method: Method, keys: &str) -> String {
        let mut trial = Trial::new(Settings {
            method,
            ..Settings::default()
        });
        keys.chars().for_each(|key| trial.key(key));
        trial.text().into()
    }

    #[test]
    fn every_method_types_what_it_shows() {
        for method in METHODS {
            let Samples {
                letter: (keys, gives),
                water,
                word,
            } = samples(method);
            assert_eq!(typed(method, keys), *gives, "{method:?}");
            assert_eq!(typed(method, water.0), "nước", "{method:?}");
            assert_eq!(typed(method, word), WORD, "{method:?}");
        }
    }

    /// Without its lit keys, "nước" has none of its marks.
    #[test]
    fn the_lit_keys_are_the_ones_that_make_the_marks() {
        for method in METHODS {
            let (keys, marks) = &samples(method).water;
            let left: String = keys
                .chars()
                .enumerate()
                .filter_map(|(i, key)| (!marks.contains(&i)).then_some(key))
                .collect();
            assert!(
                "nuoc".starts_with(&left[..1]) && left.ends_with('c'),
                "{left}"
            );
            assert!(left.chars().all(|key| "nuoc".contains(key)), "{left}");
        }
    }

    #[test]
    fn the_greeting_is_typed_from_nothing_to_the_whole() {
        for method in METHODS {
            let shown = greeting(method);
            assert_eq!(shown.first().map(SharedString::as_str), Some(""));
            assert_eq!(shown.last().map(SharedString::as_str), Some("Xin chào"));
            assert_eq!(shown.len(), greeting_typed(method).len() + 1);
        }
    }
}

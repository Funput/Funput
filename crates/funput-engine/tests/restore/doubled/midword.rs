//! The mid-word switch: once the shortened form on screen can no longer begin an
//! English word, the raw keys come back at once instead of at the word boundary.

use funput_core::{ExtraOnsets, InputMethod, SyllableRules};
use funput_engine::{Action, Engine, ImeResult};

use super::{engine, telex};
use crate::support::app_text_in;

const WORDS: &str = include_str!("../../../data/doubled/words.txt");

fn typed(engine: &mut Engine, keys: &str) {
    for key in keys.chars() {
        engine.process_char(key);
    }
}

#[test]
fn the_raw_keys_come_back_on_the_decisive_key() {
    let mut on = engine(InputMethod::Telex, true);
    typed(&mut on, "pass");
    assert_eq!(on.buffer(), "pas");
    assert_eq!(
        on.process_char('w'),
        ImeResult {
            action: Action::Send,
            backspace: 0,
            output: "sw".into(),
        }
    );
    assert_eq!(on.buffer(), "passw");
    assert_eq!(on.keys(), "passw");
    typed(&mut on, "ord");
    assert_eq!(on.process_char(' ').action, Action::None);
}

#[test]
fn each_word_switches_where_the_generator_found_it_decided() {
    for (word, decisive) in [
        ("password", "passw"),
        ("correct", "correc"),
        ("office", "offi"),
        ("different", "diffe"),
        ("session", "sessi"),
        ("Password", "Passw"),
        // Decisive on the reverting key itself: `bái` + `s` shows `basis` at once.
        ("basis", "basis"),
    ] {
        let mut on = engine(InputMethod::Telex, true);
        typed(&mut on, &decisive[..decisive.len() - 1]);
        assert_ne!(
            on.buffer(),
            &decisive[..decisive.len() - 1],
            "{word} switched early"
        );
        typed(&mut on, &decisive[decisive.len() - 1..]);
        assert_eq!(on.buffer(), decisive, "{word}");
    }
}

#[test]
fn the_doubled_key_habit_never_switches_mid_word() {
    for keys in [
        "tesst ", "lasst ", "iss ", "mixx ", "off ", "offf ", "hiss ",
    ] {
        let mut on = engine(InputMethod::Telex, true);
        let mut off = engine(InputMethod::Telex, false);
        for key in keys.chars() {
            assert_eq!(
                on.process_char(key),
                off.process_char(key),
                "{keys:?} at {key:?}"
            );
        }
    }
}

#[test]
fn eager_restore_off_waits_for_the_boundary() {
    let mut waiting = engine(InputMethod::Telex, true);
    waiting.update_config(|config| config.eager_restore = false);
    typed(&mut waiting, "passw");
    assert_ne!(waiting.buffer(), "passw");
    assert_eq!(app_text_in(&mut waiting, "ord "), "password ");
}

#[test]
fn flip_after_the_switch_toggles_like_any_restored_word() {
    let mut on = engine(InputMethod::Telex, true);
    typed(&mut on, "passw");
    on.flip_composing();
    assert_eq!(on.buffer(), "păs");
    on.flip_composing();
    assert_eq!(on.buffer(), "passw");
    typed(&mut on, "ord");
    assert_eq!(on.buffer(), "password");
}

/// The mid-word switch only moves the moment a listed word is decided, never the
/// word it ends up as: with eager restore on or off, every listed word in every
/// setup the list was built from commits the same text.
#[test]
fn every_listed_word_ends_the_same_switched_mid_word_or_at_the_boundary() {
    let wide = SyllableRules::STANDARD.with_extra_onsets(ExtraOnsets::ZFWJ);
    for method in [InputMethod::Telex, InputMethod::TelexAdvanced] {
        for rules in [SyllableRules::STANDARD, wide] {
            let text = |eager: bool, word: &str| {
                let mut engine = engine(method, true);
                engine.update_config(|config| {
                    config.syllable_rules = rules;
                    config.eager_restore = eager;
                });
                app_text_in(&mut engine, &format!("{word} "))
            };
            for word in WORDS.lines() {
                assert_eq!(
                    text(true, word),
                    text(false, word),
                    "{word} under {method:?}"
                );
            }
        }
    }
}

/// A decisive prefix only promises a listed word. Where the word ends unlisted, the
/// boundary takes the switch back and commits what the feature off would:
/// `massa` → `masa`, `muffi` → `mufi` (#818).
#[test]
fn a_word_switched_mid_word_keeps_its_doubled_key_only_if_listed() {
    let wide = SyllableRules::STANDARD.with_extra_onsets(ExtraOnsets::ZFWJ);
    let text = |restore_doubled_keys: bool, keys: &str| {
        let mut engine = engine(InputMethod::Telex, restore_doubled_keys);
        engine.update_config(|config| config.syllable_rules = wide);
        app_text_in(&mut engine, keys)
    };
    for (keys, shown) in [
        ("massa ", "masa "),
        ("Massa ", "Masa "),
        ("muffi ", "mufi "),
        ("passw ", "pasw "),
        ("nassa ", "nasa "),
        ("warrem ", "warem "),
        ("massage ", "massage "),
        ("massages ", "massages "),
        ("coffees ", "coffees "),
        ("esteeming ", "esteeming "),
        ("harasser ", "harasser "),
        ("coffeehouse ", "coffeehouse "),
        ("messes ", "messes "),
        ("kisser ", "kisser "),
        ("puffers ", "puffers "),
        ("messier ", "messier "),
        ("grassless ", "grassless "),
        ("recessions ", "recessions "),
        ("muffin ", "muffin "),
        ("warren ", "warren "),
        ("Password ", "Password "),
    ] {
        assert_eq!(text(true, keys), shown, "{keys:?}");
    }
    const DECISIVE: &str = include_str!("../../../data/doubled/decisive.txt");
    let listed: std::collections::HashSet<&str> = WORDS.lines().collect();
    // Every unlisted prefix commits what the feature off commits, except where the
    // reverting key was itself the decisive one: no shortened keys were ever on
    // screen (`keepe`, `quiesce`), so the word stays as typed.
    for prefix in DECISIVE.lines().filter(|prefix| !listed.contains(prefix)) {
        let keys = format!("{prefix} ");
        let on = text(true, &keys);
        assert!(on == text(false, &keys) || on == keys, "{prefix}: {on:?}");
    }
}

#[test]
fn a_manual_flip_to_the_typed_keys_outlasts_the_boundary() {
    let mut on = engine(InputMethod::Telex, true);
    typed(&mut on, "massa");
    on.flip_composing();
    on.flip_composing();
    assert_eq!(on.buffer(), "massa");
    assert_eq!(app_text_in(&mut on, " "), " ");
}

/// What `words.txt` cannot hold, a word built on a listed one and shown raw mid-word,
/// keeps its doubled key when it ends: an inflection (`coffees`, `massages`, and
/// `messes`, whose stem ends before the decisive prefix), or a compound on a word
/// the switch already reached (`coffeehouse`).
#[test]
fn a_word_built_on_a_listed_word_keeps_the_doubled_key_it_showed() {
    const DECISIVE: &str = include_str!("../../../data/doubled/decisive.txt");
    let switched = |word: &str| DECISIVE.lines().any(|prefix| word.starts_with(prefix));
    let mut lost = Vec::new();
    for word in WORDS.lines() {
        let tails = [
            "s", "es", "ed", "er", "ers", "ing", "ly", "y", "ier", "iest", "ily", "iness", "less",
            "able",
        ]
        .into_iter();
        let compound = switched(word).then_some("house");
        for ending in tails
            .chain(compound)
            .filter(|ending| switched(&format!("{word}{ending}")))
        {
            let keys = format!("{word}{ending} ");
            let shown = telex(&keys);
            if shown.chars().count() < keys.chars().count() {
                lost.push(format!("{keys:?} -> {shown:?}"));
            }
        }
    }
    assert!(
        lost.is_empty(),
        "{} lost a key:\n{}",
        lost.len(),
        lost.join("\n")
    );
}

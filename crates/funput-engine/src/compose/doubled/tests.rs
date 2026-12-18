use funput_core::InputMethod;

use super::literal::CAPACITY;
use super::*;
use crate::compose::pipeline;
use crate::compose::sorted_lines::{self, SortedLines};

/// Feed `keys` the way `Engine::compose_key` does: raw key first, then the pipeline.
fn typed_in(mut session: Session, keys: &str) -> Session {
    for key in keys.chars() {
        session.push_key(key);
        pipeline::process(&mut session, key, key, false);
    }
    session
}

fn typed(method: InputMethod, keys: &str) -> Session {
    let mut session = Session::new();
    session.config.method = method;
    typed_in(session, keys)
}

/// The shared shape check, plus what the literal's reserved capacity relies on: no
/// entry longer than it.
fn assert_well_formed(list: SortedLines) {
    sorted_lines::assert_well_formed(list);
    for entry in list.lines() {
        assert!(
            entry.len() <= CAPACITY,
            "{entry:?} would outgrow the literal's reserved capacity"
        );
    }
}

#[test]
fn the_shipped_lists_are_sorted_lowercase_and_newline_terminated() {
    assert_well_formed(WORDS);
    assert_well_formed(DECISIVE);
}

#[test]
fn every_decisive_prefix_starts_a_listed_word() {
    for prefix in DECISIVE.lines() {
        assert!(
            WORDS.lines().any(|word| word.starts_with(prefix)),
            "{prefix:?} starts no listed word"
        );
    }
}

#[test]
fn decides_at_the_decisive_prefix_and_not_before() {
    let mut session = typed(InputMethod::Telex, "pass");
    assert!(!decides_raw(&session, "pas"));
    session.push_key('w');
    assert!(decides_raw(&session, "pasw"));
    session.config.eager_restore = false;
    assert!(!decides_raw(&session, "pasw"));
}

#[test]
fn the_pipeline_shows_the_raw_keys_once_decided() {
    let session = typed(InputMethod::Telex, "passw");
    assert_eq!(session.buffer, "passw");
    assert_eq!(session.keys, "passw");
    // Cut short there, the word is no listed one: the boundary takes back the switch.
    assert_eq!(boundary_form(&session), Some("pasw"));
}

#[test]
fn the_shipped_list_holds_the_shortened_words_and_not_the_habits() {
    for word in [
        "password", "correct", "pass", "office", "coffee", "issue", "session",
    ] {
        assert!(WORDS.contains(word), "{word} should be listed");
    }
    // `of` outranks `off`, and the rest are how UniKey users get a plain letter back
    // (`ww` is a plain `w` in Telex nâng cao).
    for word in ["off", "tesst", "mixx", "iss", "mix", "test", "ww"] {
        assert!(!WORDS.contains(word), "{word} should not be listed");
    }
}

#[test]
fn a_word_without_a_revert_keeps_literal_empty() {
    for keys in ["mas", "chaof", "card", "text", "ddaayf"] {
        assert!(
            !typed(InputMethod::Telex, keys).literal.is_active(),
            "{keys}"
        );
    }
}

#[test]
fn the_first_revert_keeps_the_doubled_key_and_later_keys_follow() {
    let session = typed(InputMethod::Telex, "pass");
    assert_eq!(session.keys, "pas");
    assert_eq!(session.literal.as_str(), "pass");
    let session = typed(InputMethod::Telex, "passwor");
    assert_eq!(session.literal.as_str(), "passwor");
}

#[test]
fn the_boundary_writes_the_typed_keys_only_for_a_listed_word_not_yet_shown() {
    let form = |keys| boundary_form(&typed(InputMethod::Telex, keys)).map(str::to_owned);
    assert_eq!(form("pass").as_deref(), Some("pass"));
    assert_eq!(form("tesst"), None);
    assert_eq!(form("mixx"), None);
    // Decided mid-word, `password` is already shown as typed when it ends.
    assert_eq!(form("password"), None);
    let mut waiting = Session::new();
    waiting.config.eager_restore = false;
    assert_eq!(
        boundary_form(&typed_in(waiting, "password")),
        Some("password")
    );
}

#[test]
fn a_word_shown_raw_but_unlisted_goes_back_to_its_shortened_keys() {
    // `massa` is decisive (`massage`, `massacre`) but no word itself (#818).
    let session = typed(InputMethod::Telex, "massa");
    assert_eq!(session.buffer, "massa");
    assert_eq!(boundary_form(&session), Some("masa"));
    // Keys after the switch join the shortened form too.
    assert_eq!(
        boundary_form(&typed(InputMethod::Telex, "massac")),
        Some("masac")
    );
    // A manual flip to the typed keys is the user's choice and stays.
    let mut flipped = typed(InputMethod::Telex, "massa");
    flipped.restore_override = Some(crate::compose::RestoreOverride::ForceRaw);
    assert_eq!(boundary_form(&flipped), None);
}

#[test]
fn switched_off_it_never_starts() {
    let mut session = Session::new();
    session.config.restore_doubled_keys = false;
    let session = typed_in(session, "pass");
    assert!(!session.literal.is_active());
    assert_eq!(boundary_form(&session), None);
}

#[test]
fn vni_never_starts() {
    assert!(!typed(InputMethod::Vni, "a11").literal.is_active());
}

#[test]
fn clear_and_backspace_drop_literal() {
    let mut session = typed(InputMethod::Telex, "pass");
    session.clear();
    assert!(!session.literal.is_active());
    let mut session = typed(InputMethod::Telex, "pass");
    session.buffer.pop();
    session.resync_after_backspace();
    assert!(!session.literal.is_active());
}

#[test]
fn keys_seeded_from_the_screen_never_start_a_literal() {
    // Backspace leaves `keys` as the screen spells the word: `â`, not `aa`.
    let mut session = typed(InputMethod::Telex, "aao");
    session.buffer.pop();
    session.resync_after_backspace();
    assert_eq!(session.keys, "â");
    let session = typed_in(session, "a");
    assert_eq!(session.buffer, "aa");
    assert!(!session.literal.is_active());
}

#[test]
fn digits_glued_to_the_end_do_not_hide_a_listed_word() {
    let form = |keys| boundary_form(&typed(InputMethod::Telex, keys)).map(str::to_owned);
    assert_eq!(form("pass1").as_deref(), Some("pass1"));
    assert_eq!(form("boss23").as_deref(), Some("boss23"));
    assert_eq!(form("off1"), None);
}

#[test]
fn the_typed_keys_are_the_literal_once_a_revert_dropped_one() {
    let session = typed(InputMethod::Telex, "pass");
    assert_eq!(typed_keys(&session), "pass");
    assert_eq!(session.keys, "pas");
    let session = typed(InputMethod::Telex, "mas");
    assert_eq!(typed_keys(&session), "mas");
    let mut session = typed(InputMethod::Telex, "pass");
    session.config.restore_doubled_keys = false;
    assert_eq!(typed_keys(&session), "pas");
}

#[test]
fn a_literal_follows_only_once_started() {
    let mut literal = Literal::new();
    literal.follow('a');
    assert!(!literal.is_active());
    literal.start("pass");
    literal.follow('w');
    literal.start("ignored");
    assert_eq!(literal.as_str(), "passw");
    literal.reset();
    assert!(!literal.is_active());
}

#[test]
fn the_shortened_keys_are_set_aside_once_and_follow_after() {
    let mut literal = Literal::new();
    literal.set_aside("ignored");
    assert_eq!(
        literal.shortened(),
        None,
        "nothing to set aside before a revert"
    );
    literal.start("mass");
    literal.follow('a');
    literal.set_aside("masa");
    literal.set_aside("ignored");
    literal.follow('c');
    assert_eq!(literal.as_str(), "massac");
    assert_eq!(literal.shortened(), Some("masac"));
    literal.reset();
    assert_eq!(literal.shortened(), None);
}

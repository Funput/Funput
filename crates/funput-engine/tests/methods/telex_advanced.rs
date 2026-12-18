use funput_core::InputMethod;
use funput_engine::{Action, Engine};

fn engine() -> Engine {
    let mut engine = Engine::new();
    engine.set_method(InputMethod::TelexAdvanced);
    engine
}

#[test]
fn full_telex_runs_end_to_end() {
    for (keys, output) in [
        ("w ", "ư "),
        ("wf ", "ừ "),
        ("t] ", "tư "),
        ("m[ ", "mơ "),
        ("m[[ ", "m[ "),
        ("t]] ", "t] "),
        ("[[ ", "[ "),
        ("tr][ngf ", "trường "),
        ("ng][if ", "người "),
        ("giwx ", "giữ "),
        ("giwax ", "giữa "),
        ("WWindowws ", "Windows "),
    ] {
        assert_eq!(
            crate::support::app_text(InputMethod::TelexAdvanced, keys),
            output,
            "{keys}"
        );
    }
}

#[test]
fn canonical_and_full_corpora_commit_the_same_text() {
    let canonical = "uw uwf tuw mow truwowngf nguwowif uwngf.";
    let full = "w wf t] m[ tr][ngf ng][if wngf.";
    assert_eq!(
        crate::support::app_text(InputMethod::Telex, canonical),
        crate::support::app_text(InputMethod::TelexAdvanced, full)
    );
}

#[test]
fn direct_shortcuts_emit_minimal_diffs() {
    let mut engine = engine();
    let leading = engine.process_char('w');
    assert_eq!((leading.backspace, leading.output.as_str()), (0, "ư"));
    let reverted = engine.process_char('w');
    assert_eq!((reverted.backspace, reverted.output.as_str()), (1, "w"));

    engine.clear();
    engine.process_char('t');
    let horn_u = engine.process_char(']');
    assert_eq!((horn_u.backspace, horn_u.output.as_str()), (0, "ư"));
    engine.clear();
    for key in "tr]".chars() {
        engine.process_char(key);
    }
    let horn_o = engine.process_char('[');
    assert_eq!((horn_o.backspace, horn_o.output.as_str()), (0, "ơ"));
}

#[test]
fn raw_keys_flip_and_sticky_latin_survive_boundary() {
    let mut engine = engine();
    for key in "tr][ngf".chars() {
        engine.process_char(key);
    }
    assert_eq!(engine.buffer(), "trường");
    assert_eq!(engine.keys(), "tr][ngf");

    engine.flip_composing();
    assert_eq!(engine.buffer(), "tr][ngf");
    engine.flip_composing();
    assert_eq!(engine.buffer(), "trường");
    engine.flip_composing();
    assert_eq!(engine.buffer(), "tr][ngf");
    engine.process_char(' ');
    assert!(engine.buffer().is_empty());
}

#[test]
fn brackets_stay_punctuation_when_the_switch_is_off() {
    let mut engine = engine();
    engine.update_config(|config| config.bracket_vowels = false);
    engine.process_char('t');
    assert_eq!(engine.process_char(']').action, Action::None);
    assert!(engine.buffer().is_empty());
    engine.process_char('m');
    assert_eq!(engine.process_char('[').action, Action::None);
    assert!(engine.buffer().is_empty());
}

#[test]
fn leading_w_stays_when_brackets_are_punctuation() {
    let mut engine = engine();
    engine.update_config(|config| config.bracket_vowels = false);
    for (keys, output) in [("w ", "ư "), ("wf ", "ừ "), ("thw ", "thư ")] {
        assert_eq!(
            crate::support::app_text_in(&mut engine, keys),
            output,
            "{keys}"
        );
        engine.clear();
    }
}

#[test]
fn turning_bracket_vowels_off_drops_the_open_word() {
    let mut engine = engine();
    engine.process_char('t');
    engine.process_char(']');
    assert_eq!(engine.buffer(), "tư");
    engine.update_config(|config| config.bracket_vowels = false);
    assert!(engine.buffer().is_empty());
    assert!(engine.keys().is_empty());
}

/// The switch changes the Advanced Telex grammar, so any open word goes, even one
/// typed without a bracket, and in either direction.
#[test]
fn flipping_bracket_vowels_drops_any_advanced_word() {
    for (from, to) in [(true, false), (false, true)] {
        let mut engine = engine();
        engine.update_config(|config| config.bracket_vowels = from);
        for key in "chaof".chars() {
            engine.process_char(key);
        }
        assert_eq!(engine.buffer(), "chào", "{from} -> {to}");
        engine.update_config(|config| config.bracket_vowels = to);
        assert!(engine.buffer().is_empty(), "{from} -> {to}");
        assert!(engine.keys().is_empty(), "{from} -> {to}");
    }
}

#[test]
fn bracket_switch_leaves_a_plain_telex_word_alone() {
    let mut engine = Engine::new();
    for key in "chaof".chars() {
        engine.process_char(key);
    }
    assert_eq!(engine.buffer(), "chào");
    engine.update_config(|config| config.bracket_vowels = false);
    assert_eq!(engine.buffer(), "chào");
    assert_eq!(engine.keys(), "chaof");
}

#[test]
fn brackets_are_boundaries_only_outside_advanced_telex() {
    let mut standard = Engine::new();
    standard.process_char('t');
    assert_eq!(standard.process_char(']').action, Action::None);
    assert!(standard.buffer().is_empty());

    let mut advanced = engine();
    advanced.process_char('t');
    assert_eq!(advanced.process_char(']').action, Action::Send);
    assert_eq!(advanced.buffer(), "tư");
}

#[test]
fn unresolvable_composition_restores_at_boundary() {
    // `h` + `w` takes the `ư`, then `d` leaves it unspellable — the raw run comes
    // back at the word boundary, as in plain Telex.
    assert_eq!(
        crate::support::app_text(InputMethod::TelexAdvanced, "hwd "),
        "hwd "
    );
    // `dwd` does resolve here: `w` is the `ư` key and `d` is the stroke, so Full
    // Telex commits `đư` where plain Telex restores the pending `w` as `dwd`.
    assert_eq!(
        crate::support::app_text(InputMethod::TelexAdvanced, "dwd "),
        "đư "
    );
    assert_eq!(crate::support::app_text(InputMethod::Telex, "dwd "), "dwd ");
}

#[test]
fn capitalization_backspace_and_method_switch_stay_synchronized() {
    let mut engine = engine();
    engine.update_config(|c| c.auto_capitalize = true);
    engine.arm_capitalization();
    engine.process_char(']');
    assert_eq!(engine.buffer(), "Ư");
    assert_eq!(engine.keys(), "]");
    engine.on_backspace();
    assert!(engine.buffer().is_empty());
    assert!(engine.keys().is_empty());

    engine.process_char('w');
    engine.set_method(InputMethod::TelexAdvanced);
    assert_eq!(engine.buffer(), "ư");
    engine.set_method(InputMethod::Telex);
    assert!(engine.buffer().is_empty());
    assert!(engine.keys().is_empty());
}

#[test]
fn layout_stays_compact() {
    assert_eq!(std::mem::size_of::<InputMethod>(), 1);
    // 136 had no padding left, so `NumberGlue` (one byte, gõ tắt after a number)
    // costs a whole word, and typo correction adds `Option<Box<CorrectionState>>`:
    // the state itself is several hundred bytes, so it is boxed and the engine pays
    // one pointer for a feature that is off by default. Doubled-key restore adds the
    // `literal` string (24 bytes); `Session::new` reserves its 32 bytes up front, so
    // the revert that fills it never allocates on the keystroke path.
    // The sentence-undo ring is boxed, so Backspace history costs one pointer
    // (176 → 184) and nothing on the keystroke path. Gõ tắt undo is the same:
    // `Option<Box<_>>`, present only after an expansion (184 → 192). The gõ tắt
    // table's index of capitalized triggers is boxed the same way, present only once
    // one is stored (192 → 200). `NumberGlue` grew into `Lead`, which keeps up to 8
    // symbols glued in front of a word inline so the keystroke path never allocates
    // for them (200 → 216). Doubled-key restore keeps the shortened keys it shows
    // raw over, so the boundary can take an unlisted word back (`massa` → `masa`):
    // a second string, reserved up front like the first (216 → 240).
    // Keep `benchmarks/README.md` in step when this moves.
    assert_eq!(std::mem::size_of::<Engine>(), 240);
}

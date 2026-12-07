//! These exercise rules that were unreachable while the state lived inside a
//! process-global mutex: which app gets Vietnamese, which surface is allowed to
//! pin one, and when composition is thrown away.

use funput_config::{ExtraOnsetLetters, Method, Settings};
use funput_engine::{Action, ImeResult, KeySource};

use super::*;
use crate::{Caret, TriggerKey};

/// In memory only — no settings file, so nothing touches the disk.
fn shell() -> ShellState {
    ShellState::new(None)
}

fn shell_with(settings: Settings) -> ShellState {
    let mut state = shell();
    state.replace_settings(settings);
    state
}

/// A shell that already remembers `(id, is_vietnamese)` for each pair.
fn shell_remembering(entries: &[(&str, bool)]) -> ShellState {
    let mut settings = Settings::default();
    for (id, on) in entries {
        settings.app_language_memory.insert((*id).to_string(), *on);
    }
    shell_with(settings)
}

// --- per-app VI/EN ---------------------------------------------------------

#[test]
fn an_app_with_no_remembered_choice_leaves_the_toggle_alone() {
    // Funput only replays decisions the user made; it never guesses one.
    let mut state = shell();
    assert_eq!(state.apply_for_app("code.exe"), None);
    assert!(state.enabled());
}

#[test]
fn a_remembered_app_switches_to_english_and_an_unseen_one_does_not_switch_back() {
    let mut state = shell_remembering(&[("code.exe", false)]);

    assert_eq!(state.apply_for_app("code.exe"), Some(false));
    assert!(!state.enabled());
    // notepad.exe has no remembered choice, so it inherits the current state
    // rather than being forced back to Vietnamese.
    assert_eq!(state.apply_for_app("notepad.exe"), None);
    assert!(!state.enabled());
}

#[test]
fn focusing_the_same_app_twice_reports_no_change() {
    let mut state = shell_remembering(&[("code.exe", false)]);
    assert_eq!(state.apply_for_app("code.exe"), Some(false));
    assert_eq!(state.apply_for_app("code.exe"), None);
}

/// The flyout is a global surface — it has no app in front of it, so it pins none.
/// It used to bind to whatever the user clicked into next, which pinned an app they
/// had never mentioned.
#[test]
fn a_flyout_toggle_does_not_pin_the_next_app() {
    let mut state = shell();

    state.set_enabled(false); // flyout turned Vietnamese off
    // code.exe has no opinion, so it simply inherits the new default…
    assert_eq!(state.apply_for_app("code.exe"), None);
    assert!(!state.enabled());
    // …and nothing was written down about it.
    assert!(state.settings().app_language_memory.is_empty());
}

/// Stand in for the Control Center: another process flips VI/EN in the shared file,
/// and the background picks it up the way the platform does.
fn flip_elsewhere(path: &std::path::Path, background: &mut ShellState, on: bool) {
    let mut control_center = ShellState::new(Some(path.to_path_buf()));
    control_center.refresh_hook_state();
    control_center.set_enabled(on);
    background.reload_settings();
}

/// #549, second path: the user was in an app pinned to English, opened the Control
/// Center and chose Vietnamese — then went back and got English again, because the
/// old pin replayed. The latest choice wins, so the pin moves with it.
#[test]
fn a_flyout_flip_moves_the_pin_of_the_app_just_left() {
    let (dir, path) = shared_file("flip-moves-pin");
    let mut background = ShellState::new(Some(path.clone()));
    background.note_foreground("a.exe".into());
    background.toggle_enabled_hotkey(); // a.exe → English
    background.save_settings();
    background.clear_foreground(); // the taskbar, then the flyout

    flip_elsewhere(&path, &mut background, true);
    assert!(background.enabled(), "the flip reached this process");
    assert_eq!(
        background.apply_for_app("a.exe"),
        None,
        "back in a.exe: still VI"
    );
    assert_eq!(
        background.settings().app_language_memory.get("a.exe"),
        Some(&true)
    );
    let reopened = ShellState::new(Some(path));
    assert_eq!(
        reopened.settings().app_language_memory.get("a.exe"),
        Some(&true),
        "and it reached the disk"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// Only the app the user left is moved: every other pin is a choice made elsewhere.
#[test]
fn a_pinned_app_the_user_did_not_just_leave_keeps_its_pin() {
    let (dir, path) = shared_file("flip-other-pin");
    let mut background = ShellState::new(Some(path.clone()));
    background.note_foreground("b.exe".into());
    background.toggle_enabled_hotkey(); // b.exe → English
    background.save_settings();
    background.note_foreground("a.exe".into()); // no pin

    flip_elsewhere(&path, &mut background, true);
    assert_eq!(
        background.apply_for_app("b.exe"),
        Some(false),
        "the pin wins"
    );
    assert_eq!(background.settings().app_language_memory.len(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

/// The flyout moves pins that exist; it never makes one the user did not ask for.
#[test]
fn a_flyout_flip_never_creates_a_pin() {
    let (dir, path) = shared_file("flip-no-pin");
    let mut background = ShellState::new(Some(path.clone()));
    background.note_foreground("a.exe".into());
    background.clear_foreground();

    flip_elsewhere(&path, &mut background, false);
    assert!(!background.enabled());
    assert!(background.settings().app_language_memory.is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

/// With the memory switched off, the pins are history and a flip leaves them be.
#[test]
fn a_flip_with_the_memory_switched_off_touches_no_pin() {
    let (dir, path) = shared_file("flip-memory-off");
    let mut settings = Settings::default();
    settings.app_language_memory.insert("a.exe".into(), false);
    settings.app_language_memory_enabled = false;
    settings.save_to(&path);
    let mut background = ShellState::new(Some(path.clone()));
    background.note_foreground("a.exe".into());

    flip_elsewhere(&path, &mut background, false);
    flip_elsewhere(&path, &mut background, true);
    assert_eq!(
        background.settings().app_language_memory.get("a.exe"),
        Some(&false)
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// The whole rule in one place: the hotkey is the only surface that creates a pin.
#[test]
fn only_the_hotkey_writes_the_memory() {
    let mut state = shell();

    state.set_enabled(false);
    state.apply_for_app("code.exe");
    state.set_enabled(true);
    state.apply_for_app("notepad.exe");
    assert!(state.settings().app_language_memory.is_empty());

    state.note_foreground("code.exe".into());
    state.toggle_enabled_hotkey();
    assert_eq!(
        state.settings().app_language_memory.get("code.exe"),
        Some(&false)
    );
    assert_eq!(state.settings().app_language_memory.len(), 1);
}

/// The hotkey fires while the target app is focused, so it binds immediately.
#[test]
fn a_hotkey_toggle_binds_to_the_focused_app() {
    let mut state = shell();
    state.note_foreground("code.exe".into());

    assert!(!state.toggle_enabled_hotkey(), "hotkey turned it off");
    // An app with its own remembered choice still switches…
    state.remember("notepad.exe", true);
    assert_eq!(state.apply_for_app("notepad.exe"), Some(true));
    // …and returning to code.exe honours the manual choice made there.
    assert_eq!(state.apply_for_app("code.exe"), Some(false), "remembered");
}

/// The Settings window and the Control Center are their own processes, so their
/// flip reaches the hook process as a settings file. It is a global default and
/// arrives as one — no app is pinned on the way in.
#[test]
fn a_flip_written_by_another_process_changes_the_global_state_without_pinning() {
    let dir = std::env::temp_dir().join(format!("funput-reload-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");

    let mut background = ShellState::new(Some(path.clone()));
    // Stand in for the child process: flip VI off and persist.
    let mut child = ShellState::new(Some(path.clone()));
    child.set_enabled(false);

    assert!(background.reload_settings());
    assert!(!background.enabled(), "the flip reached this process");
    assert_eq!(background.apply_for_app("code.exe"), None, "already off");
    assert!(
        background.settings().app_language_memory.is_empty(),
        "and pinned nothing on the way"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_remembered_choice_survives_a_restart() {
    let dir = std::env::temp_dir().join(format!("funput-memory-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");

    let mut state = ShellState::new(Some(path.clone()));
    state.note_foreground("code.exe".into());
    state.toggle_enabled_hotkey(); // code.exe → English, in memory…
    state.save_settings(); // …and on disk, the step the hook defers

    let mut reopened = ShellState::new(Some(path));
    assert_eq!(
        reopened.settings().app_language_memory.get("code.exe"),
        Some(&false)
    );
    // The global toggle reloads as English too, so drive it back on through an
    // app remembered as Vietnamese and check code.exe still pulls it down.
    reopened.remember("notepad.exe", true);
    assert_eq!(reopened.apply_for_app("notepad.exe"), Some(true));
    assert_eq!(reopened.apply_for_app("code.exe"), Some(false), "replayed");
    let _ = std::fs::remove_dir_all(dir);
}

/// The reported bug, first path: on the desktop, the taskbar or a Funput window
/// there is no app in front, and a hotkey pressed there used to re-pin the app the
/// user had just left — so they came back to it in the other language.
#[test]
fn a_hotkey_with_no_app_in_front_pins_nothing() {
    let mut state = shell_remembering(&[("a.exe", false)]);
    state.note_foreground("a.exe".into());
    assert_eq!(state.apply_for_app("a.exe"), Some(false));

    state.clear_foreground(); // the user clicked the desktop
    assert!(
        state.toggle_enabled_hotkey(),
        "the global switch still flips"
    );
    assert_eq!(
        state.settings().app_language_memory.get("a.exe"),
        Some(&false),
        "a.exe keeps the pin it was given inside it"
    );
    assert_eq!(
        state.apply_for_app("a.exe"),
        Some(false),
        "and gets it back"
    );
}

#[test]
fn an_unresolvable_window_counts_as_no_app() {
    let mut state = shell();
    state.note_foreground("a.exe".into());
    state.note_foreground(String::new());
    assert_eq!(state.foreground_id(), None);
}

/// A scratch settings file shared by a "background" and a "Settings window"
/// state, the way the two processes share one on Windows.
fn shared_file(tag: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("funput-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    // Written up front so both sides start from the same file, as they do once
    // Funput has run before.
    Settings::default().save_to(&path);
    (dir, path)
}

/// The reported bug, second path: Settings left open reads the file once, and
/// every option it changes saves the whole struct — which used to put back the
/// pins from when it opened.
#[test]
fn a_stale_settings_window_does_not_erase_a_pin() {
    let (dir, path) = shared_file("stale-ui");
    let mut background = ShellState::new(Some(path.clone()));
    let mut settings_window = ShellState::new(Some(path.clone())); // opened now

    background.note_foreground("a.exe".into());
    assert!(!background.toggle_enabled_hotkey(), "a.exe → English");
    background.save_settings();

    // The user changes an unrelated option in the window they left open, through
    // the same refresh-then-write path the platform wrappers take.
    let spell = !settings_window.settings().spell_check;
    settings_window.refresh_hook_state();
    settings_window.set_spell_check(spell);

    // A focus change, in the order the foreground hook runs it: reload first.
    assert!(background.reload_settings());
    assert_eq!(
        background.settings().spell_check,
        spell,
        "the option arrived"
    );
    background.note_foreground("b.exe".into());
    background.remember("b.exe", true);
    assert_eq!(background.apply_for_app("b.exe"), Some(true));
    assert_eq!(
        background.settings().app_language_memory.get("a.exe"),
        Some(&false),
        "and a.exe's pin survived it"
    );
    assert_eq!(background.apply_for_app("a.exe"), Some(false));
    let _ = std::fs::remove_dir_all(dir);
}

/// The same lost update the other way round: a hotkey pressed while Settings has
/// focus used to save the hook process's stale copy over what Settings wrote.
#[test]
fn a_hotkey_save_does_not_erase_a_settings_change() {
    let (dir, path) = shared_file("stale-hook");
    let mut background = ShellState::new(Some(path.clone()));
    let mut settings_window = ShellState::new(Some(path.clone()));

    let spell = !settings_window.settings().spell_check;
    settings_window.refresh_hook_state();
    settings_window.set_spell_check(spell);

    background.note_foreground("a.exe".into());
    background.toggle_enabled_hotkey();
    background.save_settings();

    let on_disk = Settings::load_from(&path);
    assert_eq!(
        on_disk.spell_check, spell,
        "Settings' change is still there"
    );
    assert_eq!(on_disk.app_language_memory.get("a.exe"), Some(&false));
    assert!(!on_disk.enabled);
    assert_eq!(
        background.settings().spell_check,
        spell,
        "and in memory too"
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// A UI process takes only the hook's two fields from the file: its own unsaved
/// gõ tắt drafts are not written to disk on purpose and must survive the refresh.
#[test]
fn refreshing_a_settings_window_keeps_its_drafts() {
    let (dir, path) = shared_file("drafts");
    let mut settings_window = ShellState::new(Some(path.clone()));
    settings_window.add_shortcut(); // a blank draft, never saved

    let mut background = ShellState::new(Some(path.clone()));
    background.note_foreground("a.exe".into());
    background.toggle_enabled_hotkey();
    background.save_settings();

    settings_window.refresh_hook_state();
    assert_eq!(
        settings_window.shortcuts().len(),
        1,
        "the draft is still there"
    );
    assert!(!settings_window.settings().enabled, "VI/EN arrived");
    assert_eq!(
        settings_window.settings().app_language_memory.get("a.exe"),
        Some(&false),
        "and so did the pin"
    );
    let _ = std::fs::remove_dir_all(dir);
}

// --- the per-app memory switch ---------------------------------------------

/// Off, the map is history: every app follows the global switch, even one the
/// user pinned back when the memory was on.
#[test]
fn the_switch_being_off_leaves_every_app_alone() {
    let mut state = shell_remembering(&[("code.exe", false)]);
    state.set_remember_app_language(false);

    assert_eq!(state.apply_for_app("code.exe"), None);
    assert!(state.enabled());
}

/// …and it stops the one writer too, so a hotkey toggle is purely global.
#[test]
fn the_switch_being_off_stops_the_hotkey_from_pinning() {
    let mut state = shell();
    state.set_remember_app_language(false);
    state.note_foreground("code.exe".into());

    assert!(!state.toggle_enabled_hotkey(), "still a global flip");
    assert!(!state.enabled());
    assert!(state.settings().app_language_memory.is_empty());
}

/// Off means ignored, not forgotten: the pins are what the user gets back, which
/// is why the switch never touches the map.
#[test]
fn turning_the_switch_back_on_replays_the_pins_it_was_hiding() {
    let mut state = shell_remembering(&[("code.exe", false)]);
    state.set_remember_app_language(false);
    assert_eq!(state.apply_for_app("code.exe"), None, "hidden while off");

    state.set_remember_app_language(true);
    assert_eq!(
        state.settings().app_language_memory.get("code.exe"),
        Some(&false),
        "the entry was never deleted"
    );
    assert_eq!(state.apply_for_app("code.exe"), Some(false), "and replays");
}

#[test]
fn an_empty_app_id_is_ignored() {
    let mut state = shell();
    state.note_foreground(String::new());
    assert_eq!(state.foreground_id(), None);

    // A window that resolved to no executable must not claim an entry, from either
    // direction: nothing to replay for it, and a hotkey pressed in it writes nothing.
    assert_eq!(state.apply_for_app(""), None);
    state.toggle_enabled_hotkey();
    assert!(state.settings().app_language_memory.is_empty());
}

// --- composition lifecycle -------------------------------------------------

#[test]
fn switching_to_english_throws_away_the_composition() {
    let mut state = shell();
    state.process_key('c', KeySource::Standard);
    assert!(state.is_composing());

    state.set_enabled(false);
    assert!(!state.is_composing());
}

/// Turning Vietnamese back *on* must drop the shadow too: English-mode keystrokes
/// never reached the engine, so it no longer describes the text at the caret.
#[test]
fn switching_back_to_vietnamese_also_drops_the_shadow() {
    let mut state = shell();
    state.process_key('p', KeySource::Standard);
    state.process_key('h', KeySource::Standard);
    state.process_key('u', KeySource::Standard);
    state.process_key('r', KeySource::Standard);
    state.process_key(' ', KeySource::Standard);

    state.set_enabled(false);
    state.set_enabled(true);

    state.on_backspace();
    assert!(
        !state.is_composing(),
        "no word may be re-opened after EN mode"
    );
}

#[test]
fn changing_the_input_method_throws_away_the_composition() {
    let mut state = shell();
    state.process_key('c', KeySource::Standard);
    state.set_method(InputMethod::Vni);
    assert!(!state.is_composing());
}

/// The whole retone feature, driven through the state the hook actually holds.
#[test]
fn backspace_after_a_word_boundary_reopens_the_word() {
    let mut state = shell();
    state.set_method(InputMethod::Telex);
    for key in "phur ".chars() {
        state.process_key(key, KeySource::Standard);
    }
    assert!(!state.is_composing(), "the space committed the word");

    state.on_backspace();
    assert!(state.is_composing(), "phủ was re-opened");
}

// --- caret moves -----------------------------------------------------------

fn shell_autocap() -> ShellState {
    shell_with(Settings {
        auto_capitalize: true,
        ..Settings::default()
    })
}

#[test]
fn a_caret_move_commits_the_word_and_drops_the_shadow() {
    let mut state = shell();
    app_text(&mut state, "phur ");
    state.process_key('c', KeySource::Standard);

    state.caret_moved(Caret::Unknown);
    assert!(!state.is_composing());

    state.on_backspace();
    assert!(!state.is_composing(), "phủ sits somewhere else now");
}

/// `Xong. `, then a click into the middle of another sentence: the full stop the
/// user typed is no longer in front of the caret.
#[test]
fn a_sentence_end_does_not_survive_a_caret_move() {
    let mut state = shell_autocap();
    app_text(&mut state, "xong. ");

    state.caret_moved(Caret::Unknown);

    assert_eq!(app_text(&mut state, "tiep"), "tiep");
}

#[test]
fn a_line_start_capitalizes_the_next_word() {
    let mut state = shell_autocap();
    app_text(&mut state, "xong");

    state.caret_moved(Caret::LineStart);

    assert_eq!(app_text(&mut state, "tiep"), "Tiep");
}

/// Issue 619: deleting the full stop must forget it, so the space that follows
/// does not capitalize the next word.
#[test]
fn deleting_a_full_stop_then_spacing_does_not_capitalize() {
    let mut state = shell_autocap();
    state.set_method(InputMethod::Telex);
    let mut app = String::new();
    type_into(&mut state, &mut app, "tieengs vieetj.");
    backspace_into(&mut state, &mut app);
    type_into(&mut state, &mut app, " tiep");

    assert_eq!(app, "tiếng việt tiep");
}

#[test]
fn deleting_question_or_bang_then_spacing_does_not_capitalize() {
    for punct in ['?', '!'] {
        let mut state = shell_autocap();
        let mut app = String::new();
        type_into(&mut state, &mut app, &format!("xong{punct}"));
        backspace_into(&mut state, &mut app);
        type_into(&mut state, &mut app, " tiep");
        assert_eq!(app, "xong tiep", "{punct}");
    }
}

/// Deleting the full stop forgets it, so the next word is not capitalized.
#[test]
fn deleting_a_full_stop_after_a_word_does_not_capitalize() {
    let mut state = shell_autocap();
    let mut app = String::new();
    type_into(&mut state, &mut app, "ok.");
    backspace_into(&mut state, &mut app);
    type_into(&mut state, &mut app, " tiep");

    assert_eq!(app, "ok tiep");
}

#[test]
fn a_full_stop_that_stays_still_capitalizes() {
    let mut state = shell_autocap();
    assert_eq!(app_text(&mut state, "xong. tiep"), "xong. Tiep");
}

#[test]
fn deleting_the_confirming_space_does_not_capitalize() {
    let mut state = shell_autocap();
    let mut app = String::new();
    type_into(&mut state, &mut app, "xong. ");
    backspace_into(&mut state, &mut app);
    type_into(&mut state, &mut app, "tiep");

    assert_eq!(app, "xong.tiep");
}

#[test]
fn deleting_a_comma_still_does_not_capitalize() {
    let mut state = shell_autocap();
    let mut app = String::new();
    type_into(&mut state, &mut app, "xong,");
    backspace_into(&mut state, &mut app);
    type_into(&mut state, &mut app, " tiep");

    assert_eq!(app, "xong tiep");
}

// --- shortcuts -------------------------------------------------------------

#[test]
fn a_half_typed_shortcut_stays_visible_but_is_not_persisted() {
    let mut state = shell();
    state.add_shortcut();
    state.set_shortcut_trigger(0, "vn".into());

    // The draft is still in the list the UI renders…
    assert_eq!(state.shortcuts().len(), 1);
    assert!(state.shortcuts()[0].expansion.is_empty());
    // …and blocks adding another row until it is finished.
    assert!(!state.can_add_shortcut());

    state.set_shortcut_expansion(0, "Việt Nam".into());
    assert!(state.can_add_shortcut());
}

#[test]
fn pruning_drops_drafts_and_keeps_complete_rows() {
    let mut state = shell();
    state.add_shortcut();
    state.set_shortcut_trigger(0, "vn".into());
    state.set_shortcut_expansion(0, "Việt Nam".into());
    state.add_shortcut(); // a blank draft

    state.prune_incomplete_shortcuts();
    assert_eq!(state.shortcuts().len(), 1);
    assert_eq!(state.shortcuts()[0].trigger, "vn");
}

/// Type `keys` through the shell and rebuild what the app would be showing, the
/// same way the hook applies an [`ImeResult`]: pass the key through, or eat the
/// backspaces and inject.
fn app_text(state: &mut ShellState, keys: &str) -> String {
    let mut app = String::new();
    type_into(state, &mut app, keys);
    app
}

fn type_into(state: &mut ShellState, app: &mut String, keys: &str) {
    for key in keys.chars() {
        let result = state.process_key(key, KeySource::Standard);
        match result.action {
            Action::None => app.push(key),
            Action::Send => apply(app, &result),
            Action::Restore => unreachable!("Restore not implemented yet"),
        }
    }
}

/// The Windows hook lets Backspace through and the shell only stays in step with
/// it, unless the shell hands back an undo to inject in its place.
fn backspace_into(state: &mut ShellState, app: &mut String) {
    match state.on_backspace() {
        Some(undo) => apply(app, &undo),
        None => {
            app.pop();
        }
    }
}

fn apply(app: &mut String, result: &ImeResult) {
    for _ in 0..result.backspace {
        app.pop();
    }
    app.push_str(&result.output);
}

/// A shell holding one finished row, `tp` → `TP. HCM`.
fn shell_with_tp() -> ShellState {
    let mut state = shell();
    state.add_shortcut();
    state.set_shortcut_trigger(0, "tp".into());
    state.set_shortcut_expansion(0, "TP. HCM".into());
    state
}

#[test]
fn smart_case_is_on_by_default() {
    let mut state = shell_with_tp();
    assert_eq!(app_text(&mut state, "Tp "), "TP. HCM ");
}

/// The Settings switch has to reach the engine, not just the settings file — on
/// this shell that is `update_config` re-syncing the whole `EngineConfig`, with no
/// separate setter to forget.
#[test]
fn turning_smart_case_off_reaches_the_engine() {
    let mut state = shell_with_tp();
    state.set_shortcut_smart_case(false);

    assert_eq!(
        app_text(&mut state, "Tp "),
        "Tp ",
        "a differently cased trigger must be left alone"
    );
    assert_eq!(
        app_text(&mut state, "tp "),
        "TP. HCM ",
        "the row itself is untouched — the exact trigger still expands"
    );
}

/// Flipping it back must take effect without re-pushing the table.
#[test]
fn turning_smart_case_back_on_restores_matching() {
    let mut state = shell_with_tp();
    state.set_shortcut_smart_case(false);
    state.set_shortcut_smart_case(true);

    assert_eq!(app_text(&mut state, "Tp "), "TP. HCM ");
}

// --- keyboard layout -------------------------------------------------------

/// Real Windows layout handles. `JAPANESE_IME` is what Microsoft IME reports;
/// `US` and `VIETNAMESE` are plain keyboard layouts.
const US: u32 = 0x0409_0409;
const VIETNAMESE: u32 = 0x042A_042A;
const JAPANESE_IME: u32 = 0xE020_0411;
const RUSSIAN: u32 = 0x0419_0419;

#[test]
fn a_foreign_layout_suspends_vietnamese_and_leaving_it_gives_it_back() {
    let mut state = shell();
    assert_eq!(state.apply_for_layout(US), None); // nothing to do, already typing

    assert_eq!(state.apply_for_layout(JAPANESE_IME), Some(false));
    assert!(!state.enabled());
    assert_eq!(state.apply_for_layout(US), Some(true));
    assert!(state.enabled());
}

#[test]
fn the_same_layout_twice_reports_no_change() {
    let mut state = shell();
    assert_eq!(state.apply_for_layout(RUSSIAN), Some(false));
    assert_eq!(state.apply_for_layout(RUSSIAN), None);
}

/// The suspension is about the keyboard, not about what the user asked for. Their
/// setting has to survive it untouched, or returning to a Latin layout would come
/// back to English and the choice would have been quietly eaten.
#[test]
fn a_suspension_never_writes_to_the_setting() {
    let mut state = shell();
    state.apply_for_layout(JAPANESE_IME);

    assert!(!state.enabled(), "not running");
    assert!(
        state.settings().enabled,
        "but still what the user asked for"
    );
}

#[test]
fn the_vietnamese_layout_is_not_a_foreign_one() {
    let mut state = shell();
    assert_eq!(state.apply_for_layout(VIETNAMESE), None);
    assert!(state.enabled());
}

#[test]
fn nothing_is_suspended_while_the_user_is_already_in_english() {
    let mut state = shell_remembering(&[("code.exe", false)]);
    assert_eq!(state.apply_for_app("code.exe"), Some(false));

    // Already off: the layout has nothing left to take away, and the tray must not
    // be told about a change that did not happen.
    assert_eq!(state.apply_for_layout(JAPANESE_IME), None);
}

/// The platform applies the layout rule after the per-app one, so a layout veto is
/// the last word: an app remembered as Vietnamese does not switch it back on while
/// a Japanese IME is loaded.
#[test]
fn a_layout_veto_outranks_a_remembered_app() {
    let mut state = shell_remembering(&[("code.exe", true)]);
    state.apply_for_layout(JAPANESE_IME);

    state.note_foreground("code.exe".to_string());
    assert_eq!(state.apply_for_app("code.exe"), None);
    assert_eq!(state.apply_for_layout(JAPANESE_IME), None);
    assert!(!state.enabled());
}

#[test]
fn the_hotkey_overrules_the_layout_until_the_user_moves_to_another_one() {
    let mut state = shell();
    assert_eq!(state.apply_for_layout(JAPANESE_IME), Some(false));

    // The hotkey is measured against what is running, so this turns it back on
    // rather than toggling the setting that already said "on".
    assert!(state.toggle_enabled_hotkey());
    assert!(state.enabled());
    assert_eq!(
        state.apply_for_layout(JAPANESE_IME),
        None,
        "no second opinion"
    );

    // The override was for that keyboard only.
    assert_eq!(state.apply_for_layout(US), None);
    assert_eq!(state.apply_for_layout(JAPANESE_IME), Some(false));
}

#[test]
fn the_switch_being_off_leaves_every_layout_alone() {
    let mut state = shell_with(Settings {
        auto_english_on_foreign_layout: false,
        ..Settings::default()
    });
    assert_eq!(state.apply_for_layout(JAPANESE_IME), None);
    assert!(state.enabled());
}

/// Turning the switch off in Settings has to give Vietnamese back there and then —
/// waiting for the user to change keyboards would look like the switch did nothing.
#[test]
fn turning_the_switch_off_lifts_a_suspension_already_in_place() {
    let mut state = shell();
    assert_eq!(state.apply_for_layout(JAPANESE_IME), Some(false));

    state.set_auto_english_on_foreign_layout(false);
    assert!(state.enabled());
}

// --- persistence -----------------------------------------------------------

#[test]
fn settings_survive_a_restart() {
    let dir = std::env::temp_dir().join(format!("funput-shell-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");

    let mut state = ShellState::new(Some(path.clone()));
    state.set_method(InputMethod::Vni);
    state.set_spell_check(true);
    state.set_shortcut_smart_case(false);

    let reopened = ShellState::new(Some(path));
    assert_eq!(reopened.settings().method, Method::Vni);
    assert!(reopened.settings().spell_check);
    assert!(!reopened.settings().shortcut_smart_case);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn bracket_vowels_reach_the_engine_and_survive_a_restart() {
    let dir = std::env::temp_dir().join(format!("funput-brackets-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");

    let mut state = ShellState::new(Some(path.clone()));
    assert!(state.engine.config().bracket_vowels);
    state.set_bracket_vowels(false);
    assert!(!state.engine.config().bracket_vowels);

    let reopened = ShellState::new(Some(path));
    assert!(!reopened.settings().bracket_vowels);
    assert!(!reopened.engine.config().bracket_vowels);
    let _ = std::fs::remove_dir_all(dir);
}

/// The switch changes how Advanced Telex composes, like a change of method: the
/// open word goes, and so does the committed text Backspace would re-open.
#[test]
fn the_bracket_switch_throws_away_the_composition() {
    let mut state = shell();
    state.set_method(InputMethod::TelexAdvanced);
    state.process_key('t', KeySource::Standard);
    state.process_key(']', KeySource::Standard);
    state.set_bracket_vowels(false);
    assert!(!state.is_composing());

    for key in "phur ".chars() {
        state.process_key(key, KeySource::Standard);
    }
    state.set_bracket_vowels(true);
    state.on_backspace();
    assert!(
        !state.is_composing(),
        "phủ was composed under the old rules"
    );
    assert_eq!(app_text(&mut state, "m[ "), "mơ ");
}

#[test]
fn without_a_settings_file_everything_still_works_in_memory() {
    let mut state = ShellState::new(None);
    assert_eq!(state.tone_style(), funput_core::ToneStyle::Modern);
    state.set_spell_check(true);
    assert!(state.settings().spell_check);
}

// ---- gõ tắt in English mode ----

/// English mode is the user's choice here, not a layout veto — the shell must still
/// let the hook see keys so a trigger can expand.
#[test]
fn english_mode_keeps_the_hook_active_for_shortcuts() {
    let mut state = shell_with_tp();
    state.set_enabled(false);

    assert!(!state.enabled(), "Vietnamese really is off");
    assert!(state.hook_active(), "but gõ tắt still has work to do");
    assert_eq!(app_text(&mut state, "tp "), "TP. HCM ");
}

#[test]
fn turning_the_english_switch_off_hands_english_mode_back() {
    let mut state = shell_with_tp();
    state.set_enabled(false);
    state.set_shortcuts_in_english(false);

    assert!(!state.hook_active());
    assert_eq!(app_text(&mut state, "tp "), "tp ");
}

/// No rows means nothing to expand, so English mode stays exactly as hands-off as
/// it was before the feature existed.
#[test]
fn an_empty_table_leaves_english_mode_out_of_the_hook() {
    let mut state = shell();
    state.set_enabled(false);

    assert!(!state.hook_active());
}

/// A suspended layout vetoes gõ tắt as well: an expansion injected into a CJK IME
/// corrupts its text exactly as composition would.
#[test]
fn a_suspended_layout_vetoes_english_shortcuts_too() {
    let mut state = shell_with_tp();
    state.apply_for_layout(JAPANESE_IME);

    assert!(!state.enabled());
    assert!(
        !state.hook_active(),
        "the layout suspension outranks the English-mode switch"
    );
}

/// Turning gõ tắt off entirely takes English mode with it — one feature, one switch.
#[test]
fn the_shortcuts_switch_also_closes_the_hook_in_english_mode() {
    let mut state = shell_with_tp();
    state.set_enabled(false);
    state.set_shortcuts_enabled(false);

    assert!(!state.hook_active());
}

/// Vietnamese mode never depends on the English-mode switch.
#[test]
fn the_english_switch_does_not_touch_vietnamese_mode() {
    let mut state = shell_with_tp();
    state.set_shortcuts_in_english(false);

    assert!(state.hook_active());
    assert_eq!(app_text(&mut state, "tp "), "TP. HCM ");
}

// --- extra onsets (z, f, w, j) -----------------------------------------------

/// A Telex shell admitting `letters`, set the way the Settings window sets them.
fn shell_with_onsets(letters: &str) -> ShellState {
    let mut state = shell();
    state.set_method(InputMethod::Telex);
    state.set_extra_onsets(ExtraOnsetLetters::from_id(letters));
    state
}

#[test]
fn extra_onsets_are_off_by_default() {
    let mut state = shell_with_onsets("");
    assert_eq!(app_text(&mut state, "zoo jowf fair "), "zoo jowf fair ");
}

/// The switch has to reach the engine, not just the settings file, and only the
/// letters picked may open a syllable.
#[test]
fn only_the_chosen_letters_open_a_syllable() {
    let mut state = shell_with_onsets("z");
    assert_eq!(app_text(&mut state, "zoo fair "), "zô fair ");

    state.set_extra_onsets(ExtraOnsetLetters::from_id("zf"));
    assert_eq!(app_text(&mut state, "zoo fair "), "zô fải ");
    assert_eq!(
        app_text(&mut state, "food "),
        "food ",
        "the rhyme still has to be Vietnamese"
    );

    state.set_extra_onsets(ExtraOnsetLetters::NONE);
    assert_eq!(app_text(&mut state, "zoo "), "zoo ");
}

/// Import and a write from the Settings process arrive as a whole document, and
/// take the same road to the engine.
#[test]
fn replaced_settings_carry_the_letters_to_the_engine() {
    let mut state = shell_with(Settings {
        method: Method::Telex,
        extra_onsets: ExtraOnsetLetters::ALL,
        ..Settings::default()
    });
    assert_eq!(app_text(&mut state, "jowf was "), "jờ wá ");
}

#[test]
fn full_telex_keeps_its_leading_w() {
    let mut state = shell_with_onsets("zfwj");
    state.set_method(InputMethod::TelexAdvanced);
    assert_eq!(app_text(&mut state, "wa wwas "), "ưa wá ");
}

/// A shell holding one finished row, `ctsg` → `cơm tấm Sài Gòn`.
fn shell_with_ctsg() -> ShellState {
    let mut state = shell();
    state.add_shortcut();
    state.set_shortcut_trigger(0, "ctsg".into());
    state.set_shortcut_expansion(0, "cơm tấm Sài Gòn".into());
    state
}

/// English mode keeps gõ tắt live, so a mistyped trigger is fixable there too: the
/// shell's own Backspace path re-opens its start with Vietnamese off.
#[test]
fn a_mistyped_trigger_is_fixed_in_english_mode() {
    let mut state = shell_with_ctsg();
    state.set_enabled(false);
    let mut app = app_text(&mut state, "ctss ");
    backspace_into(&mut state, &mut app);
    backspace_into(&mut state, &mut app);
    type_into(&mut state, &mut app, "g ");
    assert_eq!(app, "cơm tấm Sài Gòn ");
}

/// The visible cost of the repair: the start of a trigger re-opens like a syllable, so
/// a key typed after deleting the space composes onto it (`d` + `d` → `đ`), the same
/// as `a` + Space, ⌫, `a` gives `â`.
#[test]
fn a_reopened_trigger_start_composes_the_next_key() {
    let mut state = shell();
    state.set_method(InputMethod::Telex);
    state.add_shortcut();
    state.set_shortcut_trigger(0, "dc".into());
    state.set_shortcut_expansion(0, "được".into());
    let mut app = app_text(&mut state, "d ");
    backspace_into(&mut state, &mut app);
    type_into(&mut state, &mut app, "d ");
    assert_eq!(app, "đ ");
}

/// Backspace right after an expansion hands the hook an undo to inject, the key
/// swallowed in its place.
#[test]
fn backspace_after_an_expansion_returns_the_undo() {
    let mut state = shell_with_tp();
    let mut app = app_text(&mut state, "tp ");
    assert_eq!(app, "TP. HCM ");

    backspace_into(&mut state, &mut app);
    assert_eq!(app, "tp ");
}

/// English mode arms the same undo when gõ tắt runs there.
#[test]
fn the_undo_works_in_english_mode() {
    let mut state = shell_with_tp();
    state.set_enabled(false);
    let mut app = app_text(&mut state, "tp ");
    assert_eq!(app, "TP. HCM ");

    backspace_into(&mut state, &mut app);
    assert_eq!(app, "tp ");
}

/// A caret move between the expansion and Backspace drops the undo with the rest
/// of the composition: the key is plain again.
#[test]
fn a_caret_move_drops_the_undo() {
    let mut state = shell_with_tp();
    assert_eq!(app_text(&mut state, "tp "), "TP. HCM ");
    state.caret_moved(Caret::Unknown);

    assert_eq!(state.on_backspace(), None);
}

/// Enter or Tab through the hook: inject the expansion if there is one, then the
/// real key reaches the app either way.
fn press_into(state: &mut ShellState, app: &mut String, key: TriggerKey) {
    if let Some(expansion) = state.trigger_key(key) {
        for _ in 0..expansion.backspace {
            app.pop();
        }
        app.push_str(&expansion.output);
    }
    app.push(match key {
        TriggerKey::Enter => '\n',
        TriggerKey::Tab => '\t',
    });
}

#[test]
fn enter_and_tab_leave_a_trigger_alone_by_default() {
    let mut state = shell_with_tp();
    let mut app = app_text(&mut state, "tp");
    press_into(&mut state, &mut app, TriggerKey::Enter);
    type_into(&mut state, &mut app, "tp");
    press_into(&mut state, &mut app, TriggerKey::Tab);
    assert_eq!(app, "tp\ntp\t");
}

#[test]
fn enter_expands_a_trigger_when_switched_on() {
    let mut state = shell_with_tp();
    state.set_shortcut_on_enter(true);
    let mut app = app_text(&mut state, "tp");
    press_into(&mut state, &mut app, TriggerKey::Enter);
    assert_eq!(app, "TP. HCM\n");
    assert!(!state.is_composing());
}

#[test]
fn tab_expands_a_trigger_when_switched_on() {
    let mut state = shell_with_tp();
    state.set_shortcut_on_tab(true);
    let mut app = app_text(&mut state, "tp");
    press_into(&mut state, &mut app, TriggerKey::Tab);
    assert_eq!(app, "TP. HCM\t");
}

/// Each key has its own switch: Enter on leaves Tab as it was.
#[test]
fn the_enter_and_tab_switches_are_independent() {
    let mut state = shell_with_tp();
    state.set_shortcut_on_enter(true);
    let mut app = app_text(&mut state, "tp");
    press_into(&mut state, &mut app, TriggerKey::Tab);
    assert_eq!(app, "tp\t");
}

/// A word that is no trigger is committed as typed, as Enter always did.
#[test]
fn enter_commits_a_word_that_is_no_trigger() {
    let mut state = shell_with_tp();
    state.set_method(InputMethod::Telex);
    state.set_shortcut_on_enter(true);
    let mut app = app_text(&mut state, "cows");
    press_into(&mut state, &mut app, TriggerKey::Enter);
    assert_eq!(app, "cớ\n");
    assert!(!state.is_composing());
}

#[test]
fn enter_expands_in_english_mode_when_gõ_tắt_runs_there() {
    let mut state = shell_with_tp();
    state.set_shortcut_on_enter(true);
    state.set_enabled(false);
    let mut app = app_text(&mut state, "tp");
    press_into(&mut state, &mut app, TriggerKey::Enter);
    assert_eq!(app, "TP. HCM\n");
}

#[test]
fn the_enter_and_tab_switches_are_saved() {
    let mut state = shell();
    state.set_shortcut_on_enter(true);
    state.set_shortcut_on_tab(true);
    assert!(state.settings().shortcut_on_enter);
    assert!(state.settings().shortcut_on_tab);
}

/// An expansion made by Enter arms no undo: by the time Backspace comes, the line
/// is sent or broken, so Backspace deletes as usual.
#[test]
fn backspace_after_an_enter_expansion_is_plain() {
    let mut state = shell_with_tp();
    state.set_shortcut_on_enter(true);
    let mut app = app_text(&mut state, "tp");
    press_into(&mut state, &mut app, TriggerKey::Enter);
    assert_eq!(app, "TP. HCM\n");

    assert_eq!(state.on_backspace(), None);
}

// ---- what the table says about its rows ----

fn shell_with_rows(rows: &[(&str, &str)]) -> ShellState {
    let mut state = shell();
    for (index, (trigger, expansion)) in rows.iter().enumerate() {
        state.add_shortcut();
        state.set_shortcut_trigger(index, (*trigger).into());
        state.set_shortcut_expansion(index, (*expansion).into());
    }
    state
}

/// A trigger that can never fire is kept and saved, with the reason under it.
#[test]
fn a_trigger_that_never_fires_is_kept_and_explained() {
    let state = shell_with_rows(&[("c t", "cách"), ("vn", "Việt Nam")]);
    let notes = crate::shortcut_notes(state.shortcuts());
    assert_eq!(
        notes[0].error.as_deref(),
        Some("Chữ tắt không được có dấu cách.")
    );
    assert_eq!(notes[1], crate::ShortcutNote::default());
    assert_eq!(state.settings().shortcuts.len(), 2);
}

/// Of two rows spelled the same, the first fires and the second says why it does
/// not, instead of quietly taking over as it used to.
#[test]
fn a_repeated_trigger_keeps_the_first_row() {
    let mut state = shell_with_rows(&[("ct", "cơm tấm"), ("ct", "công ty")]);
    assert_eq!(app_text(&mut state, "ct "), "cơm tấm ");
    let notes = crate::shortcut_notes(state.shortcuts());
    assert!(notes[0].error.is_none());
    assert!(notes[1].error.is_some());
}

/// `tp` and `TP` both fire, each for its own spelling: allowed, with a warning.
#[test]
fn a_case_variant_is_allowed_with_a_warning() {
    let mut state = shell_with_rows(&[("tp", "thành phố"), ("TP", "TP. HCM")]);
    assert_eq!(app_text(&mut state, "TP "), "TP. HCM ");
    let notes = crate::shortcut_notes(state.shortcuts());
    assert!(
        notes
            .iter()
            .all(|n| n.error.is_none() && n.warning.is_some())
    );
}

/// A row still being typed says nothing yet.
#[test]
fn a_draft_row_has_no_note() {
    let mut state = shell();
    state.add_shortcut();
    assert_eq!(
        crate::shortcut_notes(state.shortcuts()),
        vec![crate::ShortcutNote::default()]
    );
}

// ---- the page's listing ----

/// `(stored index, trigger)` for each row, in the page's order.
fn listed(state: &ShellState) -> Vec<(usize, String)> {
    state
        .listed_shortcuts()
        .into_iter()
        .map(|row| (row.index, row.shortcut.trigger))
        .collect()
}

/// Finished rows read alphabetically, each still pointing at its stored row.
#[test]
fn rows_are_listed_by_trigger_with_their_stored_index() {
    let state = shell_with_rows(&[("cf", "cà phê"), ("vn", "Việt Nam"), ("ct", "cơm tấm")]);
    assert_eq!(
        listed(&state),
        [(0, "cf".into()), (2, "ct".into()), (1, "vn".into())]
    );
}

/// Letters decide before tone marks and case: `đi` sits by `di`, and the plain
/// spelling comes before its marked forms.
#[test]
fn vietnamese_triggers_sort_by_their_letters() {
    let state = shell_with_rows(&[
        ("đi", "đi đâu"),
        ("dz", "dzô"),
        ("Ăn", "ăn cơm"),
        ("b", "bạn"),
        ("an", "an toàn"),
        ("da", "đã"),
    ]);
    let triggers: Vec<_> = listed(&state).into_iter().map(|(_, t)| t).collect();
    assert_eq!(triggers, ["an", "Ăn", "b", "da", "đi", "dz"]);
}

/// "Thêm" adds the row listed first, right under the button, however long the
/// table is. It is stored last, and stays first while it is being typed.
#[test]
fn a_new_row_is_listed_first_while_it_is_typed() {
    let mut state = shell_with_rows(&[("vn", "Việt Nam"), ("hn", "Hà Nội")]);
    state.add_shortcut();
    state.set_shortcut_trigger(2, "zz".into());
    assert_eq!(
        listed(&state),
        [(2, "zz".into()), (1, "hn".into()), (0, "vn".into())]
    );
}

/// A row emptied to be retyped keeps its place instead of jumping to the top.
#[test]
fn an_emptied_row_keeps_its_place() {
    let mut state = shell_with_rows(&[("a", "x"), ("b", "y"), ("c", "z")]);
    state.set_shortcut_expansion(1, String::new());
    let triggers: Vec<_> = listed(&state).into_iter().map(|(_, t)| t).collect();
    assert_eq!(triggers, ["a", "b", "c"]);
}

/// Typing a trigger the table already holds into the new row: the row the user
/// already relies on keeps firing, is listed above its repeat, and the error lands
/// on the new row.
#[test]
fn a_repeat_typed_into_the_new_row_leaves_the_older_row_firing() {
    let mut state = shell_with_rows(&[("ct", "cơm tấm"), ("vn", "Việt Nam")]);
    state.add_shortcut();
    state.set_shortcut_trigger(2, "ct".into());
    state.set_shortcut_expansion(2, "cà phê".into());

    assert_eq!(app_text(&mut state, "ct "), "cơm tấm ");
    let rows = state.listed_shortcuts();
    assert_eq!(
        rows.iter().map(|row| row.index).collect::<Vec<_>>(),
        [0, 2, 1]
    );
    assert_eq!(rows[0].note.error, None);
    assert_eq!(
        rows[1].note.error.as_deref(),
        Some("Chữ tắt này đã có trong bảng, dòng này không bung.")
    );
}

// ---- triggers with symbols ----

/// The hook types exactly what the engine asks, committed text included, so a
/// trigger with a symbol prefix expands here, and Backspace gives the prefix back.
#[test]
fn a_trigger_with_a_symbol_prefix_expands_and_undoes() {
    let mut state = shell();
    state.add_shortcut();
    state.set_shortcut_trigger(0, ";ct".into());
    state.set_shortcut_expansion(0, "cơm tấm".into());

    let mut app = app_text(&mut state, "an ;ct ");
    assert_eq!(app, "an cơm tấm ");

    let undo = state.on_backspace().expect("the expansion is undone");
    app.truncate(app.len() - "cơm tấm ".len());
    app.push_str(&undo.output);
    assert_eq!(undo.backspace, "cơm tấm ".chars().count());
    assert_eq!(app, "an ;ct ");
}

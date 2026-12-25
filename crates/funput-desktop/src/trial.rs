//! Typing in Funput's own windows: a gõ tắt trigger tried out beside the table, and the
//! examples in Settings, which their tests type.
//!
//! The hook does not reach those windows, so a trial runs a shell of its own, typing
//! into a piece of text the way the hook types into an app. What the user sees there is
//! the engine's answer, not an imitation of it.

use funput_config::Settings;
use funput_engine::{ImeResult, KeySource};

use crate::{Mods, ShellState, TriggerKey, plan_inject};

/// A text typed only at its end, starting empty.
pub struct Trial {
    shell: ShellState,
    text: String,
}

impl Trial {
    /// Type as `settings` say, in Vietnamese whether or not it is on right now. The
    /// settings are only read: a trial has no file to save to.
    pub fn new(settings: Settings) -> Self {
        let mut shell = ShellState::new(None);
        shell.replace_settings(Settings {
            enabled: true,
            ..settings
        });
        Self {
            shell,
            text: String::new(),
        }
    }

    pub fn key(&mut self, c: char) {
        let result = self.shell.process_key(c, KeySource::Standard);
        if !self.inject(&result) {
            self.text.push(c);
        }
    }

    /// The flip shortcut, whatever its keys are.
    pub fn flip(&mut self) {
        let result = self.shell.flip_composing();
        self.inject(&result);
    }

    /// Ctrl pressed and let go of alone, which ends the word if the settings say so.
    pub fn ctrl(&mut self) {
        self.shell.seal_word(Mods {
            ctrl: true,
            ..Mods::default()
        });
    }

    /// Backspace, which right after an expansion gives the trigger back.
    pub fn backspace(&mut self) {
        match self.shell.on_backspace() {
            Some(undo) => self.replace_end(undo.backspace, &undo.output),
            None => {
                self.text.pop();
            }
        }
    }

    /// Enter: a line break, after whatever it expands.
    pub fn enter(&mut self) {
        if let Some(expansion) = self.shell.trigger_key(TriggerKey::Enter) {
            self.replace_end(expansion.backspace, &expansion.output);
        }
        self.text.push('\n');
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether there was anything to do. If not, the key itself goes to the text.
    fn inject(&mut self, result: &ImeResult) -> bool {
        let plan = plan_inject(result);
        if let Some(plan) = &plan {
            self.replace_end(plan.backspaces, &result.output);
        }
        plan.is_some()
    }

    fn replace_end(&mut self, characters: usize, with: &str) {
        for _ in 0..characters {
            self.text.pop();
        }
        self.text.push_str(with);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use funput_config::{Method, Shortcut};

    fn trial() -> Trial {
        Trial::new(Settings {
            enabled: false,
            method: Method::Telex,
            shortcuts: vec![Shortcut {
                trigger: "ck".into(),
                expansion: "chuyển khoản\nngân hàng".into(),
            }],
            ..Settings::default()
        })
    }

    #[test]
    fn a_trigger_expands_and_backspace_gives_it_back() {
        let mut trial = trial();
        "Ck ".chars().for_each(|c| trial.key(c));
        assert_eq!(trial.text(), "Chuyển khoản\nngân hàng ");
        trial.backspace();
        assert_eq!(trial.text(), "Ck ");
    }

    #[test]
    fn enter_breaks_the_line_and_expands_when_it_is_told_to() {
        for (on, text) in [(false, "ck\n"), (true, "chuyển khoản\nngân hàng\n")] {
            let mut trial = trial();
            trial.shell.set_shortcut_on_enter(on);
            "ck".chars().for_each(|c| trial.key(c));
            trial.enter();
            assert_eq!(trial.text(), text);
        }
    }

    #[test]
    fn the_word_flips_and_flips_back() {
        let mut trial = trial();
        "test".chars().for_each(|c| trial.key(c));
        let accented = trial.text().to_owned();
        assert_ne!(accented, "test");
        trial.flip();
        assert_eq!(trial.text(), "test");
        trial.flip();
        assert_eq!(trial.text(), accented);
    }

    #[test]
    fn ctrl_ends_the_word_when_it_is_told_to() {
        for (on, text) in [(true, "dungx"), (false, "dũng")] {
            let mut trial = trial();
            trial.shell.set_ctrl_seals_word(on);
            "dung".chars().for_each(|c| trial.key(c));
            trial.ctrl();
            trial.key('x');
            assert_eq!(trial.text(), text);
        }
    }

    #[test]
    fn everything_else_is_plain_vietnamese() {
        let mut trial = trial();
        "vieejt".chars().for_each(|c| trial.key(c));
        assert_eq!(trial.text(), "việt");
        trial.backspace();
        assert_eq!(trial.text(), "việ");
    }
}

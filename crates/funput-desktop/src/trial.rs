//! Trying a gõ tắt trigger inside the window that edits it.
//!
//! The hook does not reach Funput's own windows, so the field runs a shell of its own,
//! typing into a piece of text the way the hook types into an app. What the user sees
//! there is the engine's answer, not an imitation of it.

use funput_config::Settings;
use funput_engine::KeySource;

use crate::{ShellState, TriggerKey, plan_inject};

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
        match plan_inject(&result) {
            Some(plan) => self.replace_end(plan.backspaces, &result.output),
            None => self.text.push(c),
        }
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
    fn everything_else_is_plain_vietnamese() {
        let mut trial = trial();
        "vieejt".chars().for_each(|c| trial.key(c));
        assert_eq!(trial.text(), "việt");
        trial.backspace();
        assert_eq!(trial.text(), "việ");
    }
}

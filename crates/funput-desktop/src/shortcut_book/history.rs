//! Taking back what was done to the table, one step at a time.

use funput_config::Shortcut;

/// Steps remembered; the oldest go first.
const DEPTH: usize = 100;

/// A change to the table, with what it takes to undo it. Indexes are stored ones, as
/// they were right after the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Inserted {
        index: usize,
    },
    Replaced {
        index: usize,
        before: Shortcut,
    },
    Removed {
        index: usize,
        row: Shortcut,
    },
    /// An import: the whole table as it was.
    Imported {
        before: Vec<Shortcut>,
    },
}

/// The steps of one window, gone when it closes.
#[derive(Debug, Default)]
pub struct History {
    steps: Vec<Step>,
    /// The last step is an edit still being typed; see [`Self::push`].
    open: bool,
}

impl History {
    /// Remember a step. An edit is saved every time its typing pauses, and those saves
    /// are one step for the user, so while the same row is being edited only the first
    /// is kept: it holds what the row said before all of them.
    pub fn push(&mut self, step: Step) {
        let editing = match &step {
            Step::Replaced { index, .. } => Some(*index),
            _ => None,
        };
        if self.open
            && let Some(Step::Replaced { index, .. }) = self.steps.last()
            && editing == Some(*index)
        {
            return;
        }
        if self.steps.len() == DEPTH {
            self.steps.remove(0);
        }
        self.steps.push(step);
        self.open = editing.is_some();
    }

    /// The user moved on, so the next edit is a step of its own, even of the same row.
    pub fn close_edit(&mut self) {
        self.open = false;
    }

    /// The step to undo next, which is then forgotten.
    pub fn pop(&mut self) -> Option<Step> {
        self.open = false;
        self.steps.pop()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(index: usize, before: &str) -> Step {
        let before = Shortcut {
            trigger: before.into(),
            expansion: "x".into(),
        };
        Step::Replaced { index, before }
    }

    #[test]
    fn saves_of_one_edit_are_one_step() {
        let mut history = History::default();
        for before in ["c", "ct", "cta"] {
            history.push(edit(3, before));
        }
        assert_eq!(history.pop(), Some(edit(3, "c")));
        assert!(history.is_empty());
    }

    #[test]
    fn another_row_or_moving_on_starts_a_new_step() {
        let mut history = History::default();
        history.push(edit(3, "a"));
        history.push(edit(4, "b"));
        history.close_edit();
        history.push(edit(4, "c"));
        assert_eq!(history.pop(), Some(edit(4, "c")));
        assert_eq!(history.pop(), Some(edit(4, "b")));
        assert_eq!(history.pop(), Some(edit(3, "a")));
    }

    #[test]
    fn only_so_many_steps_are_kept() {
        let mut history = History::default();
        for index in 0..=DEPTH {
            history.push(Step::Inserted { index });
        }
        assert_eq!(history.steps.len(), DEPTH);
        assert_eq!(history.steps[0], Step::Inserted { index: 1 });
    }
}

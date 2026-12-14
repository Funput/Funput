//! The keys the user really typed for the live word, kept once a revert starts
//! dropping one of them from `Session::keys`.

/// Room reserved up front, so the revert that starts a word's literal never
/// allocates on the keystroke path. Every listed word fits: the lexicon tool admits
/// nothing longer (its `MAX_LEN`), and a unit test holds both lists to it.
pub(crate) const CAPACITY: usize = 32;

/// Every key typed since the word boundary, including the ones a revert swallowed
/// (`pass` while `keys` holds `pas`).
///
/// Inactive (empty) until the word's first revert, so a word without one never
/// touches it: [`Literal::follow`] does nothing until [`Literal::start`] has run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Literal {
    typed: String,
    /// `Session::keys` as the screen switched to `typed` (`masa` for `massa`), plus
    /// the keys after it, kept for a word boundary that finds the word unlisted.
    /// After a revert `keys` is the text on screen, so it may carry marks (`rêcs`).
    /// Empty until [`Literal::set_aside`].
    shortened: String,
}

impl Literal {
    pub(crate) fn new() -> Self {
        Self {
            typed: String::with_capacity(CAPACITY),
            shortened: String::with_capacity(CAPACITY),
        }
    }

    /// Whether the word has had a revert, and so is being followed.
    pub(crate) fn is_active(&self) -> bool {
        !self.typed.is_empty()
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.typed
    }

    /// What the word was before the screen switched to the typed keys, if it has.
    pub(crate) fn shortened(&self) -> Option<&str> {
        (!self.shortened.is_empty()).then_some(self.shortened.as_str())
    }

    /// Start following the word from `keys`, which still hold the key the revert
    /// is about to collapse. A later revert in the same word finds it already
    /// following and leaves it alone.
    pub(crate) fn start(&mut self, keys: &str) {
        if !self.is_active() {
            self.typed.push_str(keys);
        }
    }

    /// Keep `keys`, the shortened form the screen is about to trade for the typed
    /// keys. Only the first switch counts: after it, the keys that follow join both.
    pub(crate) fn set_aside(&mut self, keys: &str) {
        if self.is_active() && self.shortened.is_empty() {
            self.shortened.push_str(keys);
        }
    }

    /// Record the key that just joined `keys`, while the word is being followed.
    pub(crate) fn follow(&mut self, key: char) {
        if self.is_active() {
            self.typed.push(key);
        }
        if !self.shortened.is_empty() {
            self.shortened.push(key);
        }
    }

    /// Drop the word, keeping the capacity for the next one.
    pub(crate) fn reset(&mut self) {
        self.typed.clear();
        self.shortened.clear();
    }
}

impl Default for Literal {
    fn default() -> Self {
        Self::new()
    }
}

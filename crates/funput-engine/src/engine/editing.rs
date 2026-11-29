use crate::compose::boundary::{self, shortcut_undo};
use crate::compose::{RestoreOverride, diff, doubled, flip};
use crate::correction;
use crate::{Engine, ImeResult};

impl Engine {
    /// Re-open an already-committed word as the live composition, so the next
    /// keystroke edits it — the host uses this when the caret lands back on a word
    /// (Android: Backspace over the space after `chào`, then `s` gives `cháo`).
    ///
    /// Returns whether `text` was taken. While Vietnamese is on, any word is: a
    /// syllable (`chuc` + `s` → `chúc`, `dien` + `e` → `diên`), an English word the
    /// user is still fixing (`side` + `bar` → `sidebar`), or the start of a gõ tắt
    /// trigger (`ctss` + Space, ⌫⌫, `g` + Space → `ctsg`). Tone and shape keys still
    /// mark only a real syllable, so `hello` + `s` stays `hellos`, while a
    /// near-syllable such as `die` + `e` becomes `diê`. A space, a punctuation mark,
    /// or a leading digit means this is not a word to edit, and it is refused. With
    /// Vietnamese off, only the
    /// start of a gõ tắt trigger is taken, and only while gõ tắt runs in English.
    ///
    /// The raw keystrokes that produced `text` are gone, so they are seeded from the
    /// text itself — the same state `on_backspace` leaves behind. Composition only
    /// ever reads the buffer, so tone and shape edits work from here; there is no raw
    /// form to flip back to, which makes the flip hotkey a no-op on an adopted word.
    ///
    /// Any word but the one a gõ tắt undo just put back ends that undo's one-time
    /// refusal, taken or not: the caret only reaches it by deleting the refused word.
    ///
    /// Nothing is known about the text in front of the word, so the word stands
    /// alone for gõ tắt; [`Self::adopt_after`] says what is there when the host can.
    pub fn adopt(&mut self, text: &str) -> bool {
        self.adopt_after(text, None)
    }

    /// [`Self::adopt`], with the character the host sees right before the word
    /// (`None` when there is none or it cannot read it). A word glued to text in
    /// front (`abc.vn`) is re-opened but never expands, as when it was first typed.
    pub fn adopt_after(&mut self, text: &str, before: Option<char>) -> bool {
        shortcut_undo::reopened(&mut self.session, text);
        let session = &self.session;
        // A space or a punctuation mark splits words on screen, so the host never
        // hands one over. While Vietnamese is on, the word itself needs no syllable
        // check: the next key still goes through composition, which marks a tone only
        // on a real syllable. English mode keeps the old gate, so a trigger can be
        // finished and an ordinary word stays put.
        let word = !text.is_empty()
            && !text.starts_with(|c: char| c.is_ascii_digit())
            && !text
                .chars()
                .any(|c| c.is_whitespace() || c.is_ascii_punctuation());
        let takes = word
            && (session.enabled
                || session.english_shortcuts() && boundary::starts_a_trigger(session, text));
        if !takes {
            return false;
        }
        self.session.clear();
        // The raw keys are being invented from the text, so there is no touch behind
        // them: the word stays out of typo correction until the user starts a new one.
        correction::discard(&mut self.session);
        correction::invalidate(&mut self.session);
        self.session.buffer.push_str(text);
        self.session.keys.push_str(text);
        self.session.vn_form.push_str(text);
        self.session.lead.reopen(before);
        true
    }

    /// End the live word exactly as it is shown, for a host gesture that says "leave
    /// this as I see it": a lone Ctrl tap on the desktop. Returns the shown text, or
    /// `None` with nothing composing.
    ///
    /// No word boundary runs: no gõ tắt, no typo correction, no English restore, and
    /// nothing is written. The word is already on screen or in the host's preedit, so
    /// putting it into the document is the host's job, and it can still offer the
    /// word back to [`Engine::adopt`] when Backspace returns to it. The next key
    /// starts a new word glued right behind this one (so `ct` Ctrl `.vn` stays as
    /// typed), and since no key was typed the sentence stands where it was.
    pub fn seal(&mut self) -> Option<String> {
        if self.session.buffer.is_empty() {
            return None;
        }
        let shown = self.session.buffer.clone();
        self.clear();
        self.session.lead.follow_text();
        Some(shown)
    }

    /// Synchronize engine state after a Backspace passed through to the host app.
    ///
    /// English mode keeps this too when gõ tắt is live there: a mistyped trigger has
    /// to be correctable, and `keys` is what the expansion is looked up by.
    pub fn on_backspace(&mut self) -> ImeResult {
        // A correction applied on the previous keystroke owns this Backspace: undo it
        // rather than nibble the boundary character. What it restores lives in the
        // correction state, not in `keys` — which this function overwrites below.
        if let Some(undo) = correction::take_undo(&mut self.session) {
            return undo;
        }
        if !self.session.enabled && !self.session.english_shortcuts() {
            return ImeResult::none();
        }
        correction::discard(&mut self.session);
        correction::invalidate(&mut self.session);
        // Rewinds only when the deleted character is the key that was pushed. A
        // composed `ệ` is not, and its keys must not be taken back one by one. Editing
        // the word also ends a gõ tắt refusal: what ends next is being retyped.
        if let Some(deleted) = self.session.buffer.pop() {
            self.rewind_sentence(deleted);
            shortcut_undo::backspaced(&mut self.session);
        }
        self.session.resync_after_backspace();
        ImeResult::none()
    }

    /// Undo the sentence effect of `deleted` when it is the last key the engine
    /// was fed. The desktop shell calls this for a committed character, which
    /// never lived in the composition buffer — a full stop, for example.
    ///
    /// Any other character means the engine has lost track of what is on screen,
    /// so Backspace stops rewinding until new keys are typed.
    pub fn rewind_sentence(&mut self, deleted: char) {
        self.session.sentence.rewind(deleted);
    }

    /// Flip the live word between its Vietnamese and raw-keystroke forms.
    ///
    /// The raw form is the keys as typed, so a key a doubled tone key swallowed
    /// comes back with it (`pas` → `pass`).
    pub fn flip_composing(&mut self) -> ImeResult {
        correction::discard(&mut self.session);
        match flip::flip(
            &self.session.buffer,
            doubled::typed_keys(&self.session),
            &self.session.vn_form,
        ) {
            Some((new_buffer, override_)) => {
                let (backspace, output) = diff::diff(&self.session.buffer, &new_buffer);
                self.session.buffer = new_buffer;
                self.session.restore_override = Some(override_);
                if override_ == RestoreOverride::ForceRaw && doubled::has_literal(&self.session) {
                    doubled::settle_keys(&mut self.session);
                }
                ImeResult::send(backspace, output)
            }
            None => ImeResult::none(),
        }
    }
}

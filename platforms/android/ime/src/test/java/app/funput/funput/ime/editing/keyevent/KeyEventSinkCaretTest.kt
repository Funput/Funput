package app.funput.funput.ime.editing.keyevent

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class KeyEventSinkCaretTest {
    @Test
    fun sinkThatNeverShrinksKeepsTheWord() {
        val caret = KeyEventSinkCaret()

        // `m`, `mo`, then `mơ` written as Delete + `ơ`: the sink drops the Delete and holds `moơ`.
        assertTrue(caret.owns(1, 1))
        assertTrue(caret.owns(2, 2))
        assertTrue(caret.owns(3, 3))
        // A Delete-only shrink leaves the sink where it was.
        assertTrue(caret.owns(3, 3))
    }

    @Test
    fun caretThatGoesBackReleasesTheWord() {
        val caret = KeyEventSinkCaret()

        assertTrue(caret.owns(4, 4))
        assertFalse(caret.owns(0, 0))
    }

    @Test
    fun selectionReleasesTheWord() {
        val caret = KeyEventSinkCaret()

        assertFalse(caret.owns(1, 4))
    }

    @Test
    fun newInputSessionForgetsTheOldSink() {
        val caret = KeyEventSinkCaret()

        assertTrue(caret.owns(9, 9))
        caret.forget()
        assertTrue(caret.owns(1, 1))
    }
}

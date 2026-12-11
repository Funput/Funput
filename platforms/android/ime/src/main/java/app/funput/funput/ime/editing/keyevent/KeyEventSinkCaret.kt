package app.funput.funput.ime.editing.keyevent

/**
 * Tells our own caret moves from a host's in sandbox hosts, whose only InputConnection is a
 * hidden sink EditText in front of the remote session.
 *
 * The sink keeps every Text stroke but drops every Delete (WPS Office PC holds `ngaày` while the
 * document shows `ngày`), so its text can never confirm the word we composed. What it does keep
 * is direction: our strokes only ever push its caret forward. A caret that goes back, or opens a
 * selection, came from the host clearing or refocusing the sink, and releases the word.
 */
internal class KeyEventSinkCaret {
    private var last: Int? = null

    fun owns(selectionStart: Int, selectionEnd: Int): Boolean {
        val previous = last
        last = selectionEnd
        return selectionStart == selectionEnd && (previous == null || selectionEnd >= previous)
    }

    /** A new input session: the sink may have been replaced, so no caret is known. */
    fun forget() {
        last = null
    }
}

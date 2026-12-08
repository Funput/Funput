package app.funput.funput.ime.editing.keyevent

/**
 * The fewest KeyEvents that turn the buffer before the caret into its replacement.
 *
 * The shared prefix stays on screen; only the tail that differs is deleted and retyped. Sandbox
 * hosts forward each stroke to a remote session that drops strokes when they arrive in a burst,
 * so a tone on `kho` must cost one Delete and `ô`, not three Deletes and `khô`: every Delete the
 * host loses re-exposes a letter we meant to replace.
 */
internal data class KeyEventTextPlan(val deleteCount: Int, val insert: String) {
    fun strokes(): List<KeyEventStroke> = buildList {
        repeat(deleteCount) { add(KeyEventStroke.Delete) }
        if (insert.isNotEmpty()) add(KeyEventStroke.Text(insert))
    }

    companion object {
        fun replace(previous: String, replacement: String): KeyEventTextPlan {
            // commonPrefixWith never ends between the halves of a surrogate pair.
            val kept = previous.commonPrefixWith(replacement).length
            return KeyEventTextPlan(previous.length - kept, replacement.substring(kept))
        }
    }
}

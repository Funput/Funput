package app.funput.funput.ime.editing.capitalization

import app.funput.funput.ime.editing.EditorInfoPolicy
import app.funput.funput.ime.editing.writesKeyEvents
import app.funput.funput.keyboard.model.ShiftState

/**
 * Synchronizes one-shot Shift with where the caret is.
 *
 * Recomputed from the document rather than accumulated: a caret moves for reasons
 * no keystroke explains — a paste, a tap elsewhere, a suggestion taken, a field
 * that opened with text already in it — so any running state would drift.
 */
internal class AutoCapitalizationController(
    private val boundary: CapitalizationBoundary,
    private val textBeforeCursor: () -> CharSequence?,
    private val currentShiftState: () -> ShiftState,
    private val updateShiftState: (ShiftState) -> Unit,
) {
    private var policy: EditorInfoPolicy? = null
    private var enabled = true
    private var mode = AutoCapitalizationMode.NONE

    /**
     * `null` means no editor is attached, which capitalizes nothing.
     *
     * Neither do sandbox hosts (WPS Office PC): their connection is a sink that keeps what we
     * insert and drops our Deletes, so it holds `ngaày` while the document shows `ngày`. Every
     * answer read from it is a guess, and the guesses raised Shift in the middle of words.
     */
    fun configure(policy: EditorInfoPolicy?) {
        this.policy = policy
        mode = policy?.takeUnless { it.compositionRenderMode.writesKeyEvents }
            ?.autoCapitalizationMode(enabled) ?: AutoCapitalizationMode.NONE
    }

    fun setEnabled(enabled: Boolean) {
        this.enabled = enabled
        configure(policy)
    }

    fun update(preserveCapsLock: Boolean = true) {
        if (preserveCapsLock && currentShiftState() == ShiftState.CAPS_LOCK) return
        val uppercase = boundary.uppercases(mode, textBeforeCursor() ?: "")
        updateShiftState(if (uppercase) ShiftState.ON else ShiftState.OFF)
    }
}

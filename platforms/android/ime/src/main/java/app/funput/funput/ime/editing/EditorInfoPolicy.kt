package app.funput.funput.ime.editing

import app.funput.funput.keyboard.model.KeyboardEditorMode
import app.funput.funput.keyboard.model.KeyboardEnterAction

internal enum class ImeSuggestionSource {
    NONE,
    FUNPUT,
    EDITOR,
}

internal data class EditorInfoPolicy(
    val editorMode: KeyboardEditorMode,
    val editorAction: ImeEditorAction,
    val capitalizationModes: Int,
    /**
     * Whether the field is one a sentence is ever typed into. False for passwords,
     * addresses and non-text editors, which is what keeps Funput's own sentence
     * detection out of them now that it no longer waits to be asked.
     */
    val allowsAutoCapitalization: Boolean,
    /**
     * Whether a field that set no `CAP_*` flag still gets sentence capitals. False where the
     * field turned suggestions off: it wants text exactly as typed, such as a code, a user name
     * or a password the app masks itself, the same signal `CorrectionFieldPolicy` reads.
     */
    val capitalizesUnasked: Boolean = true,
    val isMultiline: Boolean,
    val suggestionSource: ImeSuggestionSource,
    val allowsPersonalizedLearning: Boolean,
    val allowsPersonalSuggestions: Boolean,
    val allowsShortcuts: Boolean,
    val compositionRenderMode: CompositionRenderMode,
    /** Whether typo correction may repair words here; see `CorrectionFieldPolicy`. */
    val allowsCorrection: Boolean = true,
    /**
     * True when the editor declares no input class (`TYPE_NULL`), as terminals do. Its connection
     * keeps no text to read or edit, so Backspace reaches it only as a key press.
     */
    val isRawKeyEditor: Boolean = false,
) {
    val showsSuggestionBar: Boolean get() = suggestionSource != ImeSuggestionSource.NONE

    /** Holding Enter breaks the line where a tap performs an action and the field takes lines. */
    val breaksLineOnEnterHold: Boolean
        get() = isMultiline && editorAction.presentation != KeyboardEnterAction.Standard.NEW_LINE

    companion object {
        val Default = EditorInfoPolicy(
            editorMode = KeyboardEditorMode.TEXT,
            editorAction = ImeEditorAction.NewLine,
            capitalizationModes = 0,
            allowsAutoCapitalization = true,
            isMultiline = false,
            suggestionSource = ImeSuggestionSource.FUNPUT,
            allowsPersonalizedLearning = true,
            allowsPersonalSuggestions = true,
            allowsShortcuts = true,
            compositionRenderMode = CompositionRenderMode.COMPOSING,
        )
    }
}

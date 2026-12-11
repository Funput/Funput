package app.funput.funput.ime.editing.capitalization

import app.funput.funput.ime.editing.CompositionRenderMode
import app.funput.funput.ime.editing.EditorInfoPolicy
import app.funput.funput.keyboard.model.ShiftState
import org.junit.Assert.assertEquals
import org.junit.Test

/** Hosts that only take KeyEvents (WPS Office PC) hide their document from the keyboard. */
class KeyEventHostCapitalizationTest {
    private var shiftState = ShiftState.OFF
    private val asked = mutableListOf<AutoCapitalizationMode>()

    private val controller = AutoCapitalizationController(
        boundary = CapitalizationBoundary { mode, _ ->
            asked += mode
            mode != AutoCapitalizationMode.NONE
        },
        textBeforeCursor = { "" },
        currentShiftState = { shiftState },
        updateShiftState = { value -> shiftState = value },
    )

    @Test
    fun `a sandbox host that hides its text never shifts`() {
        // The empty sink reads like a document start, but it is not one.
        controller.configure(EditorInfoPolicy.Default.copy(compositionRenderMode = CompositionRenderMode.KEY_EVENT))

        controller.update()

        assertEquals(ShiftState.OFF, shiftState)
        assertEquals(AutoCapitalizationMode.NONE, asked.single())
    }

    @Test
    fun `a host that keeps its text still capitalizes the document start`() {
        controller.configure(EditorInfoPolicy.Default)

        controller.update()

        assertEquals(ShiftState.ON, shiftState)
        assertEquals(AutoCapitalizationMode.SENTENCES, asked.single())
    }
}

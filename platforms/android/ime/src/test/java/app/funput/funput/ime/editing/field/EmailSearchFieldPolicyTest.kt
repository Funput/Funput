package app.funput.funput.ime.editing.field

import android.text.InputType
import android.view.inputmethod.EditorInfo
import app.funput.funput.ime.editing.CompositionRenderMode
import app.funput.funput.ime.editing.EditorInfoPolicyResolver
import app.funput.funput.ime.speech.editor.SpeechEditorPolicy
import app.funput.funput.keyboard.model.KeyboardEditorMode
import app.funput.funput.keyboard.model.KeyboardEnterAction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** A search box declared as an email field (issue #824) types like any other search box. */
class EmailSearchFieldPolicyTest {
    private val email = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS

    @Test
    fun `email-typed search box composes Vietnamese like a search box`() {
        val policy = EditorInfoPolicyResolver.resolve(email, EditorInfo.IME_ACTION_SEARCH)

        assertEquals(KeyboardEditorMode.TEXT, policy.editorMode)
        assertTrue(policy.editorMode.supportsVietnameseComposition)
        assertTrue(policy.allowsShortcuts)
        assertTrue(policy.allowsCorrection)
        assertEquals(KeyboardEnterAction.Standard.SEARCH, policy.editorAction.presentation)
        assertEquals(
            EditorInfoPolicyResolver.resolve(InputType.TYPE_CLASS_TEXT, EditorInfo.IME_ACTION_SEARCH),
            policy,
        )
    }

    @Test
    fun `real email field keeps its email behavior`() {
        val policy = EditorInfoPolicyResolver.resolve(email, EditorInfo.IME_ACTION_DONE)

        assertEquals(KeyboardEditorMode.EMAIL, policy.editorMode)
        assertFalse(policy.editorMode.supportsVietnameseComposition)
        assertFalse(policy.allowsShortcuts)
        assertFalse(policy.allowsCorrection)
        assertFalse(policy.allowsAutoCapitalization)
    }

    @Test
    fun `voice input follows the same rule`() {
        assertTrue(speechAllows(EditorInfo.IME_ACTION_SEARCH))
        assertFalse(speechAllows(EditorInfo.IME_ACTION_DONE))
    }

    private fun speechAllows(action: Int) = SpeechEditorPolicy.allows(
        SearchFieldInputType.normalize(email, action),
        CompositionRenderMode.COMPOSING,
    )
}

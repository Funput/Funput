package app.funput.funput.ime.editing.field

import android.text.InputType
import android.view.inputmethod.EditorInfo
import org.junit.Assert.assertEquals
import org.junit.Test

class SearchFieldInputTypeTest {
    @Test
    fun `email field with a Search action becomes a normal text field`() {
        listOf(
            InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
            InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
        ).forEach { variation ->
            assertEquals(
                InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_NORMAL,
                normalize(InputType.TYPE_CLASS_TEXT or variation, EditorInfo.IME_ACTION_SEARCH),
            )
        }
    }

    @Test
    fun `rewriting the variation keeps every flag`() {
        val flags = InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        val imeOptions = EditorInfo.IME_ACTION_SEARCH or EditorInfo.IME_FLAG_NO_EXTRACT_UI

        assertEquals(
            InputType.TYPE_CLASS_TEXT or flags,
            normalize(InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS or flags, imeOptions),
        )
    }

    @Test
    fun `email field with any other action stays an email field`() {
        val email = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS
        listOf(
            EditorInfo.IME_ACTION_UNSPECIFIED,
            EditorInfo.IME_ACTION_NONE,
            EditorInfo.IME_ACTION_GO,
            EditorInfo.IME_ACTION_SEND,
            EditorInfo.IME_ACTION_NEXT,
            EditorInfo.IME_ACTION_DONE,
            EditorInfo.IME_ACTION_PREVIOUS,
        ).forEach { action ->
            assertEquals(email, normalize(email, action))
        }
    }

    @Test
    fun `secrets, addresses and non-text fields are never rewritten`() {
        listOf(
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD,
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD,
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI,
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_NORMAL,
            InputType.TYPE_CLASS_NUMBER,
            InputType.TYPE_CLASS_PHONE,
            InputType.TYPE_NULL,
        ).forEach { inputType ->
            assertEquals(inputType, normalize(inputType, EditorInfo.IME_ACTION_SEARCH))
        }
    }

    private fun normalize(inputType: Int, imeOptions: Int) =
        SearchFieldInputType.normalize(inputType, imeOptions)
}

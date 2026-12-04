package app.funput.funput.ime.editing.field

import android.text.InputType
import android.view.inputmethod.EditorInfo

/**
 * The input type Funput acts on, which is not always the one a field declares.
 *
 * Some apps declare their search box as an email field (issue #824, the KALA dictionary). Taken at
 * its word, Funput stops composing Vietnamese there, while other keyboards still compose, so the
 * box looks broken. A field that asks for an email address but labels its action Search is a
 * search box, and it is treated as one: the variation becomes NORMAL and every flag is kept.
 *
 * Only an explicit Search action counts. A field that sets no action gets Next or Done from
 * Android, never Search, so real email fields keep their email behavior.
 */
internal object SearchFieldInputType {
    fun normalize(inputType: Int, imeOptions: Int): Int {
        if (inputType and InputType.TYPE_MASK_CLASS != InputType.TYPE_CLASS_TEXT) return inputType
        if (inputType and InputType.TYPE_MASK_VARIATION !in EmailVariations) return inputType
        if (imeOptions and EditorInfo.IME_MASK_ACTION != EditorInfo.IME_ACTION_SEARCH) return inputType
        return inputType and InputType.TYPE_MASK_VARIATION.inv() or InputType.TYPE_TEXT_VARIATION_NORMAL
    }

    private val EmailVariations = intArrayOf(
        InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
        InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
    )
}

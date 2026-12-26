package app.funput.funput.keyboard.rendering.hint

import app.funput.funput.keyboard.layout.hints.VietnameseKeyMark

/**
 * A key's secondary label taken apart: the Vietnamese mark, drawn big, and the digit, drawn small.
 *
 * Telex `r` carries both on a page without a number row, as "mark, space, digit".
 */
internal data class KeyHintContent(val mark: VietnameseKeyMark?, val text: String?) {
    companion object {
        fun parse(secondaryLabel: String): KeyHintContent {
            val mark = VietnameseKeyMark.ofGlyph(secondaryLabel.substringBefore(' '))
                ?: return KeyHintContent(mark = null, text = secondaryLabel)
            return KeyHintContent(mark, secondaryLabel.substringAfter(' ', "").ifEmpty { null })
        }
    }
}

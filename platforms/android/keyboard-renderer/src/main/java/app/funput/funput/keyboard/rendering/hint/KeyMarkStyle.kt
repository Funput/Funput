package app.funput.funput.keyboard.rendering.hint

import app.funput.funput.keyboard.layout.hints.VietnameseKeyMark
import app.funput.funput.theme.KeyboardLabelWeight
import app.funput.funput.theme.KeyboardTheme

/**
 * The size, weight and colour a Vietnamese mark is printed in.
 *
 * [sizeDp] is in dp rather than sp: the system font scale already chose between medium and large,
 * and scaling by it again would push the marks into the key's own label.
 */
internal data class KeyMarkStyle(val sizeDp: Float, val weight: KeyboardLabelWeight, val color: Int) {
    companion object {
        fun of(mark: VietnameseKeyMark, isLarge: Boolean, theme: KeyboardTheme): KeyMarkStyle {
            val medium = theme.labelWeight.heavier()
            val (sizeDp, weight) = when (mark) {
                // As tall as letters, unlike an accent, which fills about a sixth of its size.
                VietnameseKeyMark.STROKE, VietnameseKeyMark.HORN, VietnameseKeyMark.CLEAR ->
                    (if (isLarge) 12f else 11f) to medium
                else -> if (isLarge) 20f to medium.heavier() else 16f to medium
            }
            return KeyMarkStyle(
                // Letters a theme enlarges leave less room beside them, so marks never grow with them.
                sizeDp = sizeDp * theme.labelScale.coerceAtMost(1f),
                weight = weight,
                color = if (isLarge) theme.labelColor else theme.secondaryLabelColor,
            )
        }
    }
}

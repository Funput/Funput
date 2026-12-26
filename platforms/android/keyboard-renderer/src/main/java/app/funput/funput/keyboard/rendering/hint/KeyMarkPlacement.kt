package app.funput.funput.keyboard.rendering.hint

import app.funput.funput.keyboard.layout.KeyBounds

/**
 * Where the ink of a Vietnamese mark goes on its key, in pixels.
 *
 * Every mark hangs from the same line and shares one column in the corner, so the dot below lines
 * up with the accents. [dp] is the number of pixels in one dp.
 */
internal class KeyMarkPlacement(private val dp: Float) {
    /** The line marks hang from. It rises on a short key (landscape) to stay clear of the letter. */
    fun top(key: KeyBounds): Float = key.top + minOf(TopInsetDp * dp, key.height * MaxTopInsetRatio)

    /** The middle of the marks' column, which moves left of a digit [textWidth] pixels wide. */
    fun centerX(key: KeyBounds, textWidth: Float): Float {
        val trailing = if (textWidth > 0f) (TextEndInsetDp + TextGapDp) * dp + textWidth else EndInsetDp * dp
        return key.right - trailing - ColumnWidthDp * dp / 2f
    }

    companion object {
        /** How far the digit hint ends from the key's edge. */
        const val TextEndInsetDp = 6f
        private const val TextGapDp = 2f
        private const val EndInsetDp = 3f
        private const val ColumnWidthDp = 9f
        private const val TopInsetDp = 5f
        private const val MaxTopInsetRatio = 0.12f
    }
}

package app.funput.funput.keyboard.layout.hints

/** How big the Vietnamese marks printed on the keys are, the Android side of iOS's `KeyHintSize`. */
enum class KeyHintSize {
    /** Medium, or large for someone who reads the whole system in large text. */
    AUTOMATIC,
    MEDIUM,
    LARGE,
    ;

    /** Whether marks are drawn large for a reader whose system font scale is [fontScale]. */
    fun drawsLargeMarks(fontScale: Float): Boolean = when (this) {
        AUTOMATIC -> fontScale >= LargeTextFontScale
        MEDIUM -> false
        LARGE -> true
    }

    companion object {
        val Default = AUTOMATIC

        /** About two steps above the system default, where iOS switches too. */
        private const val LargeTextFontScale = 1.25f
    }
}

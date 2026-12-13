package app.funput.funput.keyboard.sound

import kotlin.math.roundToInt

/**
 * How loud a key press sounds, as a percentage of the system volume. It applies to every style,
 * the system click included, and never touches the system volume itself.
 */
@JvmInline
value class KeyboardSoundVolume private constructor(val percent: Int) {
    /**
     * The raw scalar both the sound pool and the system click take. Squared, because the ear hears
     * loudness logarithmically: a linear gain would crowd every audible change into the lower half.
     */
    val gain: Float
        get() = (percent / FullPercent.toFloat()).let { it * it }

    /** Zero percent: the style stays chosen, but nothing plays. */
    val isSilent: Boolean
        get() = percent == 0

    companion object {
        /** The slider's increment, in percent. */
        const val Step = 5

        private const val FullPercent = 100

        val Silent = KeyboardSoundVolume(0)
        val Full = KeyboardSoundVolume(FullPercent)

        /** Gain 0.49, the 0.5 Funput clicked at before volumes could be chosen. */
        val Default = KeyboardSoundVolume(70)

        /** [percent] clamped to the slider's range and rounded to its nearest [Step]. */
        fun of(percent: Float): KeyboardSoundVolume {
            val clamped = percent.coerceIn(0f, FullPercent.toFloat())
            return KeyboardSoundVolume((clamped / Step).roundToInt() * Step)
        }

        fun of(percent: Int): KeyboardSoundVolume = of(percent.toFloat())

        /**
         * The volume stored as [percent], or, for an install from before the slider, the volume its
         * named level stood for. Each level keeps the gain it had, so nobody's keyboard sounds
         * different on update; a missing or unknown value is [Default].
         */
        fun fromStorage(percent: Int?, legacyLevel: String? = null): KeyboardSoundVolume = when {
            percent != null -> of(percent)
            else -> LegacyLevels[legacyLevel] ?: Default
        }

        private val LegacyLevels = mapOf(
            "soft" to KeyboardSoundVolume(55),
            "medium" to Default,
            "loud" to Full,
        )
    }
}

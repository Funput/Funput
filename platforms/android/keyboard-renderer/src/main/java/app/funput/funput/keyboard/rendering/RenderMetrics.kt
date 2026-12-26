package app.funput.funput.keyboard.rendering

import android.content.res.Resources

internal class RenderMetrics(private val resources: Resources) {
    private val density: Float = resources.displayMetrics.density
    private var labelScale: Float = 1f

    fun updateLabelScale(scale: Float) {
        require(scale > 0f) { "Label scale must be positive" }
        labelScale = scale
    }

    fun dp(value: Float): Float = value * density

    /** A dp length that follows the size of the keys, but not the system font scale. */
    fun keyDp(value: Float): Float = dp(value) * labelScale

    val fontScale: Float get() = resources.configuration.fontScale

    fun sp(value: Float): Float = value * density *
        resources.configuration.fontScale.coerceAtMost(MaxFontScale) * labelScale

    private companion object {
        const val MaxFontScale = 1.25f
    }
}

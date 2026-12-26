package app.funput.funput.keyboard.rendering.hint

import android.content.res.Resources
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Rect
import app.funput.funput.keyboard.layout.KeyBounds
import app.funput.funput.keyboard.layout.ResolvedKey
import app.funput.funput.keyboard.layout.hints.KeyHintSize
import app.funput.funput.keyboard.model.KeyRole
import app.funput.funput.keyboard.model.KeySpec
import app.funput.funput.keyboard.model.KeyboardEnterAction
import app.funput.funput.keyboard.model.KeyboardLanguage
import app.funput.funput.keyboard.model.ShiftState
import app.funput.funput.keyboard.rendering.KeyRenderer
import app.funput.funput.keyboard.rendering.RenderMetrics
import app.funput.funput.theme.LocalKeyboardThemeCatalog

/**
 * Finds what a label or a hint really paints, by comparing a key drawn with it against the same key
 * drawn blank. The bitmap is larger than the key, so ink that spills out is seen rather than cut.
 */
internal class KeyInk(resources: Resources, widthDp: Float, heightDp: Float) {
    private val metrics = RenderMetrics(resources)
    private val theme = LocalKeyboardThemeCatalog.defaultTheme.theme
    private val margin = metrics.dp(20f)
    val key = KeyBounds(margin, margin, margin + metrics.dp(widthDp), margin + metrics.dp(heightDp))

    fun ofLabel(label: String): Rect = difference(draw(label, hint = null), draw("", hint = null))

    fun ofHint(hint: String, size: KeyHintSize): Rect =
        difference(draw("", hint, size), draw("", hint = null, size))

    private fun draw(label: String, hint: String?, size: KeyHintSize = KeyHintSize.MEDIUM): Bitmap {
        val width = (key.right + margin).toInt()
        val height = (key.bottom + margin).toInt()
        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        val spec = KeySpec("key", label, KeyRole.VNI_MODIFIER, secondaryLabel = hint, accessibilityLabel = "key")
        KeyRenderer(metrics).apply { hintSize = size; updateTheme(theme, width, height) }.draw(
            Canvas(bitmap), ResolvedKey(spec, key), theme, isPressed = false, ShiftState.OFF,
            KeyboardLanguage.VIETNAMESE, KeyboardEnterAction.Standard.NEW_LINE,
        )
        return bitmap
    }

    private fun difference(drawn: Bitmap, blank: Bitmap): Rect {
        val bounds = Rect()
        for (y in 0 until drawn.height) for (x in 0 until drawn.width) {
            if (drawn.getPixel(x, y) != blank.getPixel(x, y)) bounds.union(Rect(x, y, x + 1, y + 1))
        }
        return bounds
    }
}

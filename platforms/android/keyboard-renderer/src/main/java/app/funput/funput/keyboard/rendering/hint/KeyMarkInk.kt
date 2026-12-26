package app.funput.funput.keyboard.rendering.hint

import android.graphics.Paint
import android.graphics.Rect
import android.graphics.Typeface
import app.funput.funput.keyboard.layout.hints.VietnameseKeyMark
import java.util.EnumMap

/** The drawn bounds of each mark, measured again only when its font changes. */
internal class KeyMarkInk {
    private class Measurement(val textSize: Float, val typeface: Typeface?, val bounds: Rect)

    private val measurements = EnumMap<VietnameseKeyMark, Measurement>(VietnameseKeyMark::class.java)

    /** The ink of [mark] in [paint]'s font, relative to where its text would be drawn. */
    fun bounds(mark: VietnameseKeyMark, paint: Paint): Rect {
        measurements[mark]
            ?.takeIf { it.textSize == paint.textSize && it.typeface == paint.typeface }
            ?.let { return it.bounds }
        val bounds = Rect().also { paint.getTextBounds(mark.glyph, 0, mark.glyph.length, it) }
        measurements[mark] = Measurement(paint.textSize, paint.typeface, bounds)
        return bounds
    }
}

package app.funput.funput.keyboard.rendering.hint

import android.graphics.Canvas
import android.graphics.Paint
import app.funput.funput.keyboard.layout.KeyBounds
import app.funput.funput.keyboard.layout.hints.KeyHintSize
import app.funput.funput.keyboard.layout.hints.VietnameseKeyMark
import app.funput.funput.keyboard.rendering.KeyLabelTypography
import app.funput.funput.keyboard.rendering.RenderMetrics
import app.funput.funput.keyboard.rendering.labelSp
import app.funput.funput.theme.KeyboardTheme

/** Draws the hint in a key's corner: a Vietnamese mark, a digit, or both side by side. */
internal class KeyHintRenderer(private val metrics: RenderMetrics) {
    var size = KeyHintSize.Default

    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.RIGHT }
    private val markPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val fontMetrics = Paint.FontMetrics()
    private val placement = KeyMarkPlacement(metrics.dp(1f))
    private val ink = KeyMarkInk()
    private val contents = HashMap<String, KeyHintContent>()

    fun draw(canvas: Canvas, key: KeyBounds, secondaryLabel: String, theme: KeyboardTheme) {
        val content = contents.getOrPut(secondaryLabel) { KeyHintContent.parse(secondaryLabel) }
        val textWidth = content.text?.let { drawText(canvas, key, it, theme) } ?: 0f
        content.mark?.let { drawMark(canvas, key, it, textWidth, theme) }
    }

    /** Returns the width of the text drawn. */
    private fun drawText(canvas: Canvas, key: KeyBounds, text: String, theme: KeyboardTheme): Float {
        textPaint.color = theme.secondaryLabelColor
        textPaint.textSize = metrics.labelSp(TextSizeSp, theme)
        textPaint.typeface = KeyLabelTypography.characterTypeface(theme)
        textPaint.getFontMetrics(fontMetrics)
        canvas.drawText(
            text,
            key.right - metrics.dp(KeyMarkPlacement.TextEndInsetDp),
            key.top + metrics.dp(TextTopInsetDp) - fontMetrics.ascent,
            textPaint,
        )
        return textPaint.measureText(text)
    }

    /**
     * Places the mark by its ink rather than its baseline: accents sit at the top of their line
     * and the dot below at its bottom, so a shared baseline would leave them at different heights.
     */
    private fun drawMark(
        canvas: Canvas,
        key: KeyBounds,
        mark: VietnameseKeyMark,
        textWidth: Float,
        theme: KeyboardTheme,
    ) {
        val style = KeyMarkStyle.of(mark, size.drawsLargeMarks(metrics.fontScale), theme)
        markPaint.color = style.color
        markPaint.textSize = metrics.keyDp(style.sizeDp)
        markPaint.typeface = KeyLabelTypography.typeface(style.weight)
        val bounds = ink.bounds(mark, markPaint)
        canvas.drawText(
            mark.glyph,
            placement.centerX(key, textWidth) - bounds.exactCenterX(),
            placement.top(key) - bounds.top,
            markPaint,
        )
    }

    private companion object {
        const val TextSizeSp = 9f
        const val TextTopInsetDp = 5f
    }
}

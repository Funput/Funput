package app.funput.funput.keyboard.rendering.hint

import app.funput.funput.keyboard.layout.hints.VietnameseKeyMark
import app.funput.funput.theme.KeyboardLabelWeight
import app.funput.funput.theme.LocalKeyboardThemeCatalog
import org.junit.Assert.assertEquals
import org.junit.Test

class KeyMarkStyleTest {
    private val theme = LocalKeyboardThemeCatalog.defaultTheme.theme

    @Test
    fun `medium marks are quiet and large ones stand out`() {
        assertEquals(
            KeyMarkStyle(16f, KeyboardLabelWeight.MEDIUM, theme.secondaryLabelColor),
            KeyMarkStyle.of(VietnameseKeyMark.ACUTE, isLarge = false, theme),
        )
        assertEquals(
            KeyMarkStyle(20f, KeyboardLabelWeight.BOLD, theme.labelColor),
            KeyMarkStyle.of(VietnameseKeyMark.ACUTE, isLarge = true, theme),
        )
    }

    @Test
    fun `marks as tall as letters stay smaller and lighter`() =
        listOf(VietnameseKeyMark.STROKE, VietnameseKeyMark.HORN, VietnameseKeyMark.CLEAR).forEach { mark ->
            val medium = KeyMarkStyle.of(mark, isLarge = false, theme)
            val large = KeyMarkStyle.of(mark, isLarge = true, theme)
            assertEquals(listOf(11f, 12f), listOf(medium.sizeDp, large.sizeDp))
            assertEquals(KeyboardLabelWeight.MEDIUM, large.weight)
        }

    @Test
    fun `a theme may shrink the marks but not grow them`() {
        val scales = listOf(0.9f to 18f, 1.2f to 20f)
        scales.forEach { (scale, size) ->
            val style = KeyMarkStyle.of(VietnameseKeyMark.ACUTE, isLarge = true, theme.copy(labelScale = scale))
            assertEquals(size, style.sizeDp, 0.001f)
        }
    }
}

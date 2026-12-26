package app.funput.funput.keyboard.rendering.hint

import android.graphics.Paint
import android.graphics.Rect
import app.funput.funput.keyboard.layout.hints.KeyHintSize
import app.funput.funput.keyboard.layout.hints.VietnameseKeyMark
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** What the marks look like once painted, on a portrait and on a landscape key. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "xxhdpi")
class KeyMarkRenderingTest {
    private val sizes = listOf(KeyHintSize.MEDIUM, KeyHintSize.LARGE)

    private fun keys(): List<KeyInk> {
        val resources = RuntimeEnvironment.getApplication().resources
        return listOf(KeyInk(resources, 33f, 46f), KeyInk(resources, 72f, 34f))
    }

    @Test
    fun `every mark, the dot below included, hangs from the same line`() = eachKeyAndSize { key, size ->
        val tops = VietnameseKeyMark.entries.associateWith { key.ofHint(it.glyph, size).top }
        val line = KeyMarkPlacement(dp = 3f).top(key.key)
        // Antialiasing may touch the row of pixels above the ink.
        tops.forEach { (mark, top) -> assertEquals("$mark", line, top.toFloat(), 1.5f) }
    }

    @Test
    fun `marks stay whole and on their key`() = eachKeyAndSize { key, size ->
        VietnameseKeyMark.entries.forEach { mark ->
            val ink = key.ofHint(mark.glyph, size)
            assertFalse("$mark is drawn", ink.isEmpty)
            assertTrue("$mark leaves the key", ink.right <= key.key.right && ink.top >= key.key.top)
        }
    }

    @Test
    fun `marks stay clear of the digit they are printed beside`() = eachKeyAndSize { key, size ->
        VietnameseKeyMark.entries.zip("1234567890".toList()).forEach { (mark, digit) ->
            val label = key.ofLabel(digit.toString())
            val ink = key.ofHint(mark.glyph, size)
            assertFalse("$mark $ink touches $digit $label", ink.intersect(label))
        }
    }

    @Test
    fun `accents are far bigger than the nine sp they used to be`() {
        val key = keys().first()
        val old = Paint().apply { textSize = 9f * 3f }

        listOf(VietnameseKeyMark.ACUTE, VietnameseKeyMark.GRAVE, VietnameseKeyMark.DOT_BELOW).forEach { mark ->
            val before = Rect().also { old.getTextBounds(mark.glyph, 0, mark.glyph.length, it) }.height()
            val medium = key.ofHint(mark.glyph, KeyHintSize.MEDIUM).height()
            val large = key.ofHint(mark.glyph, KeyHintSize.LARGE).height()
            assertTrue("$mark: $before, $medium, $large", medium >= before * 1.4f && large > medium)
        }
    }

    private fun eachKeyAndSize(check: (KeyInk, KeyHintSize) -> Unit) =
        keys().forEach { key -> sizes.forEach { size -> check(key, size) } }
}

package app.funput.funput.keyboard.rendering.hint

import app.funput.funput.keyboard.layout.hints.VietnameseKeyMark
import org.junit.Assert.assertEquals
import org.junit.Test

class KeyHintContentTest {
    @Test
    fun `a mark alone has no text`() = VietnameseKeyMark.entries.forEach { mark ->
        assertEquals(KeyHintContent(mark, text = null), KeyHintContent.parse(mark.glyph))
    }

    @Test
    fun `a digit alone has no mark`() =
        assertEquals(KeyHintContent(mark = null, text = "7"), KeyHintContent.parse("7"))

    @Test
    fun `telex r on a compact page keeps its mark and its digit apart`() =
        assertEquals(KeyHintContent(VietnameseKeyMark.HOOK_ABOVE, "4"), KeyHintContent.parse("̉ 4"))
}

package app.funput.funput.keyboard.layout.hints

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class KeyHintSizeTest {
    @Test
    fun `automatic turns large two steps above the default text size`() {
        listOf(0.85f, 1f, 1.15f).forEach { assertFalse("$it", KeyHintSize.AUTOMATIC.drawsLargeMarks(it)) }
        listOf(1.25f, 1.3f, 2f).forEach { assertTrue("$it", KeyHintSize.AUTOMATIC.drawsLargeMarks(it)) }
    }

    @Test
    fun `a chosen size ignores the system text size`() {
        assertFalse(KeyHintSize.MEDIUM.drawsLargeMarks(2f))
        assertTrue(KeyHintSize.LARGE.drawsLargeMarks(0.85f))
    }
}

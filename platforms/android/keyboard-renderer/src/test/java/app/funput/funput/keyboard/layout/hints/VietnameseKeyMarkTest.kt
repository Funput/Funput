package app.funput.funput.keyboard.layout.hints

import app.funput.funput.keyboard.layout.rows.TopNumberRowMode
import app.funput.funput.keyboard.layout.rows.topNumberRow
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class VietnameseKeyMarkTest {
    @Test
    fun `every mark is found by its glyph`() {
        VietnameseKeyMark.entries.forEach { assertEquals(it, VietnameseKeyMark.ofGlyph(it.glyph)) }
        listOf("4", "", "̉ 4").forEach { assertNull(VietnameseKeyMark.ofGlyph(it)) }
    }

    @Test
    fun `the vni row prints and reads its marks in digit order`() {
        val keys = topNumberRow(TopNumberRowMode.VNI_MODIFIERS, "letters").keys

        assertEquals(
            listOf("´", "`", "̉", "˜", "̣", "ˆ", "+", "˘", "đ", "×"),
            keys.map { it.secondaryLabel },
        )
        assertEquals(
            listOf(
                "Dấu sắc", "Dấu huyền", "Dấu hỏi", "Dấu ngã", "Dấu nặng",
                "Dấu mũ", "Dấu móc", "Dấu trăng", "Chữ đ", "Xóa dấu",
            ),
            keys.map { it.accessibilityLabel },
        )
    }
}

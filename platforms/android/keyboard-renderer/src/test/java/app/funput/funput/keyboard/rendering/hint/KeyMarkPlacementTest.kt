package app.funput.funput.keyboard.rendering.hint

import app.funput.funput.keyboard.layout.KeyBounds
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class KeyMarkPlacementTest {
    private val placement = KeyMarkPlacement(dp = 3f)
    private val portrait = KeyBounds(left = 10f, top = 20f, right = 106f, bottom = 164f)

    @Test
    fun `marks hang five dp below the top of a tall key`() =
        assertEquals(35f, placement.top(portrait), 0.001f)

    @Test
    fun `the line rises with a short landscape key`() {
        val landscape = portrait.copy(bottom = 20f + 90f)

        assertEquals(20f + 10.8f, placement.top(landscape), 0.001f)
    }

    @Test
    fun `the column sits in the corner and moves left of a digit`() {
        val alone = placement.centerX(portrait, textWidth = 0f)
        val besideDigit = placement.centerX(portrait, textWidth = 15f)

        assertEquals(106f - 9f - 13.5f, alone, 0.001f)
        // Clear of the digit, which ends 6dp from the edge.
        assertTrue(besideDigit + 13.5f < 106f - 18f - 15f)
    }
}

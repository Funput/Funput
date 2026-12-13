package app.funput.funput.keyboard.sound.pool

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SoundReadinessTest {
    @Test
    fun `a press on a sample still decoding plays once it decodes, and a source switch drops it`() {
        val readiness = SoundReadiness()

        assertNull(readiness.press(id = 1, gain = 0.3f))
        assertNull(readiness.decoded(2))
        assertEquals(0.3f, readiness.decoded(1))
        assertEquals(1f, readiness.press(id = 1, gain = 1f))
        assertNull(readiness.decoded(1))

        assertNull(readiness.press(id = 3, gain = 0.5f))
        readiness.reset()
        assertNull(readiness.decoded(3))
        assertNull(readiness.press(id = 1, gain = 0.5f))
    }
}

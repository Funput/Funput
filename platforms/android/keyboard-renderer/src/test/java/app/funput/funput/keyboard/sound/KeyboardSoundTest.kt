package app.funput.funput.keyboard.sound

import app.funput.funput.keyboard.KeyboardHapticType
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class KeyboardSoundTest {
    @Test
    fun `every press maps to a key, delete or modifier sound`() {
        val kinds = KeyboardHapticType.entries.associateWith(KeyboardSoundKind::of)

        assertEquals(KeyboardSoundKind.KEY, kinds[KeyboardHapticType.KEY_PRESS])
        assertEquals(KeyboardSoundKind.DELETE, kinds[KeyboardHapticType.DELETE])
        assertEquals(KeyboardSoundKind.DELETE, kinds[KeyboardHapticType.DELETE_REPEAT])
        assertEquals(KeyboardSoundKind.MODIFIER, kinds[KeyboardHapticType.SPACE])
        assertEquals(KeyboardSoundKind.MODIFIER, kinds[KeyboardHapticType.CONTROL])
        assertEquals(KeyboardSoundKind.MODIFIER, kinds[KeyboardHapticType.SUBMIT])
    }

    @Test
    fun `styles read back what they store, and fall back to the default`() {
        KeyboardSoundStyle.entries.forEach { assertEquals(it, KeyboardSoundStyle.fromStorage(it.storageId)) }
        assertEquals(KeyboardSoundStyle.SYSTEM, KeyboardSoundStyle.fromStorage("piano"))
    }

    @Test
    fun `a volume is clamped to the slider and rounded to its step`() {
        assertEquals(45, KeyboardSoundVolume.of(43).percent)
        assertEquals(50, KeyboardSoundVolume.of(47.5f).percent)
        assertEquals(KeyboardSoundVolume.Silent, KeyboardSoundVolume.of(-20))
        assertEquals(KeyboardSoundVolume.Full, KeyboardSoundVolume.of(140))
        assertEquals(KeyboardSoundVolume.of(35), KeyboardSoundVolume.fromStorage(35, legacyLevel = "loud"))
    }

    @Test
    fun `gain rises with the percentage, and only zero is silent`() {
        val gains = (0..100 step KeyboardSoundVolume.Step).map { KeyboardSoundVolume.of(it).gain }
        assertEquals(gains.sorted(), gains.distinct())
        assertEquals(0f, KeyboardSoundVolume.Silent.gain)
        assertEquals(1f, KeyboardSoundVolume.Full.gain)
        assertTrue(KeyboardSoundVolume.Silent.isSilent)
        assertFalse(KeyboardSoundVolume.of(5).isSilent)
    }

    @Test
    fun `installs from before the slider keep the loudness of their named level`() {
        val default = KeyboardSoundChoice(KeyboardSoundStyle.SYSTEM, KeyboardSoundVolume.Default)
        assertEquals(default, KeyboardSoundChoice.Default)
        assertEquals(0.3f, KeyboardSoundVolume.fromStorage(null, legacyLevel = "soft").gain, Tolerance)
        assertEquals(0.5f, KeyboardSoundVolume.fromStorage(null, legacyLevel = "medium").gain, Tolerance)
        assertEquals(KeyboardSoundVolume.Full, KeyboardSoundVolume.fromStorage(null, legacyLevel = "loud"))
        assertEquals(KeyboardSoundVolume.Default, KeyboardSoundVolume.fromStorage(null, legacyLevel = "max"))
        assertEquals(KeyboardSoundVolume.Default, KeyboardSoundVolume.fromStorage(null))
    }

    @Test
    fun `every bundled style has its own file for each kind, and the system style has none`() {
        KeyboardSoundKind.entries.forEach { kind -> assertNull(KeyboardSoundStyle.SYSTEM.rawResource(kind)) }
        val bundled = KeyboardSoundStyle.entries.filter { it != KeyboardSoundStyle.SYSTEM }
        val files = bundled.flatMap { style -> KeyboardSoundKind.entries.map(style::rawResource) }
        assertEquals(bundled.size * KeyboardSoundKind.entries.size, files.filterNotNull().distinct().size)
    }

    @Test
    fun `a press on a sample still decoding plays once it decodes, and a style switch drops it`() {
        val readiness = KeyboardSoundPool.Readiness()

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

    private companion object {
        const val Tolerance = 0.015f
    }
}

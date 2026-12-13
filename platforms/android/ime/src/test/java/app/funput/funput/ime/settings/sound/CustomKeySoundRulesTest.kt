package app.funput.funput.ime.settings.sound

import app.funput.funput.ime.settings.sound.CustomKeySoundImport.Reason
import app.funput.funput.ime.settings.sound.CustomKeySoundRules.AudioProbe
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class CustomKeySoundRulesTest {
    @Test
    fun `a short sound within the size limit is accepted`() {
        assertNull(CustomKeySoundRules.rejection(sizeBytes = 40_000, audio = AudioProbe(durationMillis = 80)))
        assertNull(CustomKeySoundRules.rejection(CustomKeySoundRules.MaxBytes, AudioProbe(1_000)))
    }

    @Test
    fun `a sound past one second is too long`() {
        assertEquals(Reason.TOO_LONG, CustomKeySoundRules.rejection(40_000, AudioProbe(1_001)))
    }

    @Test
    fun `a file past the size limit is too large, whatever it holds`() {
        assertEquals(Reason.TOO_LARGE, CustomKeySoundRules.rejection(CustomKeySoundRules.MaxBytes + 1, AudioProbe(80)))
        assertEquals(Reason.TOO_LARGE, CustomKeySoundRules.rejection(CustomKeySoundRules.MaxBytes + 1, audio = null))
    }

    @Test
    fun `a file with no decodable audio is not a sound`() {
        assertEquals(Reason.NOT_AUDIO, CustomKeySoundRules.rejection(40_000, audio = null))
    }
}

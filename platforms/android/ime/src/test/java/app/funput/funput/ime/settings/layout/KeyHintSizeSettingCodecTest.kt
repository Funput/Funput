package app.funput.funput.ime.settings.layout

import app.funput.funput.keyboard.layout.hints.KeyHintSize
import org.junit.Assert.assertEquals
import org.junit.Test

class KeyHintSizeSettingCodecTest {
    @Test
    fun `every size survives storage`() = KeyHintSize.entries.forEach { size ->
        assertEquals(size, KeyHintSizeSettingCodec.decode(KeyHintSizeSettingCodec.encode(size)))
    }

    @Test
    fun `an absent or unknown value follows the system`() = listOf(null, "", "enormous").forEach { value ->
        assertEquals(KeyHintSize.AUTOMATIC, KeyHintSizeSettingCodec.decode(value))
    }
}

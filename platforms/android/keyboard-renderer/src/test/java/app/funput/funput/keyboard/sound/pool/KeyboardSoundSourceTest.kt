package app.funput.funput.keyboard.sound.pool

import app.funput.funput.keyboard.sound.KeyboardSoundChoice
import app.funput.funput.keyboard.sound.KeyboardSoundKind
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.keyboard.sound.pool.KeyboardSoundSource.Sample
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNull
import org.junit.Test

class KeyboardSoundSourceTest {
    private val recording = File("/data/key-sounds/1f2e.sound")

    @Test
    fun `the system click and a custom style without a file have no source of their own`() {
        assertNull(KeyboardSoundChoice(KeyboardSoundStyle.SYSTEM).source)
        assertNull(KeyboardSoundChoice(KeyboardSoundStyle.CUSTOM).source)
    }

    @Test
    fun `a bundled style plays its own files, and ignores a custom file`() {
        val choice = KeyboardSoundChoice(KeyboardSoundStyle.WOOD, customFile = recording)

        assertEquals(KeyboardSoundSource.Bundled(KeyboardSoundStyle.WOOD), choice.source)
        assertEquals(KeyboardSoundKind.entries.toSet(), choice.source!!.samples.keys)
    }

    @Test
    fun `a recorded sound plays its one file for every kind of press`() {
        val source = KeyboardSoundChoice(KeyboardSoundStyle.CUSTOM, customFile = recording).source!!

        assertEquals(KeyboardSoundSource.Recorded(recording), source)
        assertEquals(KeyboardSoundKind.entries.toSet(), source.samples.keys)
        assertEquals(setOf(Sample.Path(recording.path)), source.samples.values.toSet())
    }

    @Test
    fun `a replaced recording is a new source, so the pool reloads it`() {
        val replaced = KeyboardSoundSource.Recorded(File("/data/key-sounds/9a0b.sound"))

        assertNotEquals(KeyboardSoundSource.Recorded(recording), replaced)
        assertEquals(KeyboardSoundSource.Recorded(recording), KeyboardSoundSource.Recorded(File(recording.path)))
    }
}

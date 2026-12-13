package app.funput.funput.ime.settings.sound

import app.funput.funput.ime.settings.sound.CustomKeySoundImport.Reason
import app.funput.funput.ime.settings.sound.CustomKeySoundRules.AudioProbe
import java.io.ByteArrayInputStream
import java.io.File
import java.io.IOException
import java.io.InputStream
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class CustomKeySoundStoreTest {
    @get:Rule
    val folder = TemporaryFolder()

    private val bytes = ByteArray(1_000) { it.toByte() }
    private var probed: AudioProbe? = AudioProbe(durationMillis = 80)

    private val directory by lazy { File(folder.root, "key-sounds") }
    private val store by lazy { CustomKeySoundStore(directory) { probed } }

    private fun import(open: () -> InputStream? = { ByteArrayInputStream(bytes) }) = store.import("click.wav", open)

    private fun storedNames() = directory.list().orEmpty().toSet()

    @Test
    fun `an accepted sound is copied under a fresh name, keeping the name it was picked as`() {
        val sound = (import() as CustomKeySoundImport.Imported).sound

        assertEquals("click.wav", sound.displayName)
        assertArrayEquals(bytes, sound.file(directory).readBytes())
        assertEquals(setOf(sound.fileName), storedNames())
    }

    @Test
    fun `importing again gives a new file, so the keyboard reloads it`() {
        val first = (import() as CustomKeySoundImport.Imported).sound
        val second = (import() as CustomKeySoundImport.Imported).sound

        assertNotEquals(first.fileName, second.fileName)
        store.removeUnreferenced(keep = second)
        assertEquals(setOf(second.fileName), storedNames())
    }

    @Test
    fun `a rejected file leaves nothing behind`() {
        probed = AudioProbe(durationMillis = 3_000)
        assertEquals(CustomKeySoundImport.Rejected(Reason.TOO_LONG), import())

        probed = null
        assertEquals(CustomKeySoundImport.Rejected(Reason.NOT_AUDIO), import())
        assertTrue(storedNames().isEmpty())
    }

    @Test
    fun `a huge file is turned down without reading it all`() {
        var served = 0L
        val endless = object : InputStream() {
            override fun read(): Int = 0.also { served++ }
        }

        assertEquals(CustomKeySoundImport.Rejected(Reason.TOO_LARGE), import { endless })
        assertTrue(served <= CustomKeySoundRules.MaxBytes + DEFAULT_BUFFER_SIZE)
        assertTrue(storedNames().isEmpty())
    }

    @Test
    fun `an unreadable file is reported as such`() {
        assertEquals(CustomKeySoundImport.Rejected(Reason.UNREADABLE), import { null })
        assertEquals(CustomKeySoundImport.Rejected(Reason.UNREADABLE), import { throw IOException("revoked") })
        assertEquals(CustomKeySoundImport.Rejected(Reason.UNREADABLE), import { throw SecurityException("no grant") })
        assertTrue(storedNames().isEmpty())
    }

    @Test
    fun `removing the sound deletes every stored file`() {
        import()
        store.removeUnreferenced(keep = null)

        assertTrue(storedNames().isEmpty())
    }

    @Test
    fun `cleaning up spares a copy another import is still writing`() {
        val kept = (import() as CustomKeySoundImport.Imported).sound
        val inFlight = File(directory, ".tmp-other").apply { writeBytes(bytes) }

        store.removeUnreferenced(keep = kept)

        assertEquals(setOf(kept.fileName, inFlight.name), storedNames())
    }
}

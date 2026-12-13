package app.funput.funput.ime.settings.sound

import android.content.Context
import android.net.Uri
import android.provider.OpenableColumns
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.util.UUID

/**
 * Keeps the user's key sound inside the app's own storage.
 *
 * A picked file arrives as a content URI, which is the wrong thing for the keyboard to play from:
 * the grant can lapse, the user can delete or move the file, and the keyboard runs long after the
 * picker closed. So the bytes are copied in, checked against [CustomKeySoundRules], and given a
 * fresh name, so a replaced sound is a different file the keyboard knows to reload.
 */
class CustomKeySoundStore(
    private val directory: File,
    private val probe: (File) -> CustomKeySoundRules.AudioProbe? = ::probeAudio,
) {
    /** Copies what [open] reads into storage as [displayName], keeping it only if it passes the rules. */
    fun import(displayName: String, open: () -> InputStream?): CustomKeySoundImport {
        if (!(directory.exists() || directory.mkdirs())) return rejected(CustomKeySoundImport.Reason.UNREADABLE)
        val temporary = File(directory, "$TemporaryPrefix${UUID.randomUUID()}")
        try {
            val size = try {
                open()?.use { input -> temporary.outputStream().use { output -> input.copyAtMost(output) } }
            } catch (_: IOException) {
                null
            } catch (_: RuntimeException) {
                // A third-party provider can refuse with SecurityException or the like; the
                // settings screen shares the keyboard's process, so this must not escape.
                null
            } ?: return rejected(CustomKeySoundImport.Reason.UNREADABLE)
            val audio = if (size > CustomKeySoundRules.MaxBytes) null else probe(temporary)
            CustomKeySoundRules.rejection(size, audio)?.let { return rejected(it) }
            val destination = File(directory, "${UUID.randomUUID()}$Extension")
            if (!temporary.renameTo(destination)) return rejected(CustomKeySoundImport.Reason.UNREADABLE)
            return CustomKeySoundImport.Imported(CustomKeySound(destination.name, displayName))
        } finally {
            temporary.delete()
        }
    }

    /**
     * Deletes every stored sound but [keep], so a replaced or removed sound leaves nothing behind.
     * Another import's temporary copy is left alone; that import deletes it when it finishes.
     */
    fun removeUnreferenced(keep: CustomKeySound?) {
        directory.listFiles()?.forEach { file ->
            if (file.isFile && file.name != keep?.fileName && !file.name.startsWith(TemporaryPrefix)) file.delete()
        }
    }

    private fun rejected(reason: CustomKeySoundImport.Reason) = CustomKeySoundImport.Rejected(reason)

    private companion object {
        const val TemporaryPrefix = ".tmp-"
        const val Extension = ".sound"
    }
}

/** Copies at most one byte past the size limit, so a huge file is turned down without reading it all. */
private fun InputStream.copyAtMost(output: OutputStream): Long {
    val buffer = ByteArray(DEFAULT_BUFFER_SIZE)
    var copied = 0L
    while (copied <= CustomKeySoundRules.MaxBytes) {
        val read = read(buffer)
        if (read < 0) break
        output.write(buffer, 0, read)
        copied += read
    }
    return copied
}

fun Context.customKeySoundStore(): CustomKeySoundStore = CustomKeySoundStore(customKeySoundDirectory())

/** Imports the file at [uri], named as the picker showed it. Reads the file, so call it off the main thread. */
fun Context.importCustomKeySound(uri: Uri): CustomKeySoundImport =
    customKeySoundStore().import(displayName(uri)) { contentResolver.openInputStream(uri) }

/** The name the picker showed, or the URI's last segment when the provider will not say. */
private fun Context.displayName(uri: Uri): String {
    val queried = try {
        contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
            cursor.takeIf { it.moveToFirst() }?.getString(0)
        }
    } catch (_: RuntimeException) {
        null
    }
    return queried ?: uri.lastPathSegment.orEmpty()
}

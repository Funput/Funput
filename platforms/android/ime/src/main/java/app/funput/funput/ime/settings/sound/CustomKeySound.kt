package app.funput.funput.ime.settings.sound

import android.content.Context
import java.io.File

/**
 * The sound the user picked for their keys: a file Funput copied into its own storage, and the
 * name it had when picked, to show in settings.
 *
 * Only the file's name is stored, never its path, so the setting keeps pointing at the right file
 * however the app's storage directory is spelled, after a restore or in a side-by-side build.
 */
data class CustomKeySound(val fileName: String, val displayName: String) {
    fun file(directory: File): File = File(directory, fileName)
}

/** Where custom key sounds live, beside the app's other private files. */
fun Context.customKeySoundDirectory(): File = File(applicationContext.filesDir, CustomKeySoundDirectoryName)

private const val CustomKeySoundDirectoryName = "key-sounds"

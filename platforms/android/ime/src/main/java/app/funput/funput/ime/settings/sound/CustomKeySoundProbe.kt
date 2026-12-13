package app.funput.funput.ime.settings.sound

import android.media.MediaExtractor
import android.media.MediaFormat
import java.io.File
import java.util.concurrent.TimeUnit

/**
 * The first audio track of [file] as the platform decoders see it, or null when there is none or
 * its length is unknown. These are the decoders the sound pool uses, so a file passing here is a
 * file the keyboard can play, whatever its extension says.
 */
internal fun probeAudio(file: File): CustomKeySoundRules.AudioProbe? {
    val extractor = MediaExtractor()
    return try {
        extractor.setDataSource(file.path)
        (0 until extractor.trackCount)
            .map(extractor::getTrackFormat)
            .firstOrNull { format -> format.getString(MediaFormat.KEY_MIME)?.startsWith(AudioMimePrefix) == true }
            ?.takeIf { format -> format.containsKey(MediaFormat.KEY_DURATION) }
            ?.let { format ->
                CustomKeySoundRules.AudioProbe(TimeUnit.MICROSECONDS.toMillis(format.getLong(MediaFormat.KEY_DURATION)))
            }
    } catch (_: java.io.IOException) {
        null
    } catch (_: RuntimeException) {
        // MediaExtractor throws IllegalArgumentException or IllegalStateException for odd files.
        null
    } finally {
        extractor.release()
    }
}

private const val AudioMimePrefix = "audio/"

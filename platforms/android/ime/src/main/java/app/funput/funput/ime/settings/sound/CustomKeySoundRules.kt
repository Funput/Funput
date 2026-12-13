package app.funput.funput.ime.settings.sound

/** What became of a file the user picked: kept as their key sound, or turned down and why. */
sealed interface CustomKeySoundImport {
    data class Imported(val sound: CustomKeySound) : CustomKeySoundImport

    data class Rejected(val reason: Reason) : CustomKeySoundImport

    enum class Reason {
        /** The file could not be opened or copied. */
        UNREADABLE,

        /** The file holds no audio track the system can decode. */
        NOT_AUDIO,

        /** Longer than [CustomKeySoundRules.MaxDurationMillis]. */
        TOO_LONG,

        /** Bigger than [CustomKeySoundRules.MaxBytes]. */
        TOO_LARGE,
    }
}

/**
 * The limits a key sound must meet. A press sound is short by nature, and the pool plays up to
 * four presses over each other, so a long file would smear fast typing into noise; the pool also
 * truncates what it decodes past about a megabyte. Turning such files down with a clear reason
 * beats playing a fragment of them.
 */
object CustomKeySoundRules {
    const val MaxDurationMillis = 1_000L
    const val MaxBytes = 2L * 1024 * 1024

    /**
     * Why a file of [sizeBytes] cannot be a key sound, or null if it can. [audio] is its first audio
     * track, null when it has none the system can decode.
     */
    fun rejection(sizeBytes: Long, audio: AudioProbe?): CustomKeySoundImport.Reason? = when {
        sizeBytes > MaxBytes -> CustomKeySoundImport.Reason.TOO_LARGE
        audio == null -> CustomKeySoundImport.Reason.NOT_AUDIO
        audio.durationMillis > MaxDurationMillis -> CustomKeySoundImport.Reason.TOO_LONG
        else -> null
    }

    /** What a decoder reports of a file's first audio track. */
    data class AudioProbe(val durationMillis: Long)
}

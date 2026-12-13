package app.funput.funput.keyboard.sound

import app.funput.funput.keyboard.sound.pool.KeyboardSoundSource
import java.io.File

/**
 * The sound key presses make: a [style] played at a [volume]. The custom style plays
 * [customFile], and without one falls back to the system click.
 */
data class KeyboardSoundChoice(
    val style: KeyboardSoundStyle = KeyboardSoundStyle.Default,
    val volume: KeyboardSoundVolume = KeyboardSoundVolume.Default,
    val customFile: File? = null,
) {
    /** Where the samples come from, or null for the system click, which has none of its own. */
    internal val source: KeyboardSoundSource?
        get() = when (style) {
            KeyboardSoundStyle.SYSTEM -> null
            KeyboardSoundStyle.CUSTOM -> customFile?.let(KeyboardSoundSource::Recorded)
            else -> KeyboardSoundSource.Bundled(style)
        }

    companion object {
        /** The system click at the default volume, as Funput sounded before the choice existed. */
        val Default = KeyboardSoundChoice()
    }
}

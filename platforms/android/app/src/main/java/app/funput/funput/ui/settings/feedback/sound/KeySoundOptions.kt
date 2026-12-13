package app.funput.funput.ui.settings.feedback.sound

import androidx.annotation.StringRes
import app.funput.funput.R
import app.funput.funput.keyboard.sound.KeyboardSoundStyle

/**
 * One choice of key sound: off, or a style, with its name and what it sounds like. The user's own
 * sound is a choice too, but [listed] false: it needs a file before it can be chosen, so it has a
 * row of its own rather than one in the list of styles.
 */
internal enum class KeySoundOption(
    val style: KeyboardSoundStyle?,
    @param:StringRes val title: Int,
    @param:StringRes val summary: Int,
    val listed: Boolean = true,
) {
    OFF(null, R.string.key_sound_off, R.string.key_sound_off_summary),
    SYSTEM(KeyboardSoundStyle.SYSTEM, R.string.key_sound_system, R.string.key_sound_system_summary),
    MECHANICAL(KeyboardSoundStyle.MECHANICAL, R.string.key_sound_mechanical, R.string.key_sound_mechanical_summary),
    WOOD(KeyboardSoundStyle.WOOD, R.string.key_sound_wood, R.string.key_sound_wood_summary),
    BUBBLE(KeyboardSoundStyle.BUBBLE, R.string.key_sound_bubble, R.string.key_sound_bubble_summary),
    TYPEWRITER(KeyboardSoundStyle.TYPEWRITER, R.string.key_sound_typewriter, R.string.key_sound_typewriter_summary),
    MARIMBA(KeyboardSoundStyle.MARIMBA, R.string.key_sound_marimba, R.string.key_sound_marimba_summary),
    CUSTOM(KeyboardSoundStyle.CUSTOM, R.string.key_sound_custom, R.string.key_sound_custom_summary, listed = false),
    ;

    companion object {
        /** The option for [style], where null is off. */
        fun of(style: KeyboardSoundStyle?): KeySoundOption = entries.first { option -> option.style == style }

        /** The options the sheet lists as rows of their own. */
        val Listed: List<KeySoundOption> = entries.filter(KeySoundOption::listed)
    }
}

package app.funput.funput.ime.settings

import app.funput.funput.ime.settings.sound.CustomKeySound
import app.funput.funput.keyboard.KeyboardHapticStrength
import app.funput.funput.keyboard.sound.KeyboardSoundChoice
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.keyboard.sound.KeyboardSoundVolume
import java.io.File

data class KeyboardFeedbackPreferences(
    val hapticsEnabled: Boolean,
    val soundsEnabled: Boolean,
    /** Kept while vibration is off, so turning it back on returns to the same strength. */
    val hapticStrength: KeyboardHapticStrength = KeyboardHapticStrength.Default,
    /** The enlarged character over a pressed key; on unless the user turns it off. */
    val keyPreviewsEnabled: Boolean = true,
    /** Kept while sound is off, so turning it back on returns to the same style. */
    val soundStyle: KeyboardSoundStyle = KeyboardSoundStyle.Default,
    /** How loud key presses sound, whatever the style. */
    val soundVolume: KeyboardSoundVolume = KeyboardSoundVolume.Default,
    /** The user's own sound, kept while another style is chosen so they can return to it. */
    val customSound: CustomKeySound? = null,
) {
    /** The strength in use, or null when vibration is off. */
    val activeHapticStrength: KeyboardHapticStrength?
        get() = hapticStrength.takeIf { hapticsEnabled }

    /**
     * The sound in use, or null when sound is off. A custom sound's file is in [soundDirectory];
     * when it has gone missing (storage cleared, a partial restore) keys fall back to the system
     * click rather than going silent.
     */
    fun activeSound(soundDirectory: File): KeyboardSoundChoice? {
        if (!soundsEnabled) return null
        val customFile = customSound?.file(soundDirectory)?.takeIf { soundStyle == KeyboardSoundStyle.CUSTOM && it.isFile }
        return KeyboardSoundChoice(soundStyle, soundVolume, customFile)
    }

    companion object {
        val Default = KeyboardFeedbackPreferences(
            hapticsEnabled = true,
            soundsEnabled = false,
        )
    }
}

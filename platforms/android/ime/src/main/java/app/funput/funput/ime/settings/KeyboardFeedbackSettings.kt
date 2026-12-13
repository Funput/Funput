package app.funput.funput.ime.settings

import android.content.Context
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import app.funput.funput.ime.settings.sound.CustomKeySound
import app.funput.funput.keyboard.KeyboardHapticStrength
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.keyboard.sound.KeyboardSoundVolume
import java.io.IOException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

/** Persists physical feedback preferences shared by Settings and the IME. */
class KeyboardFeedbackSettings(context: Context) {
    private val dataStore = context.applicationContext.funputSettingsStore

    val preferences: Flow<KeyboardFeedbackPreferences> = dataStore.data
        .catch { error ->
            if (error is IOException) emit(emptyPreferences()) else throw error
        }
        .map { values ->
            KeyboardFeedbackSettingCodec.decode(
                hapticsEnabled = values[HapticsEnabledKey],
                soundsEnabled = values[SoundsEnabledKey],
                hapticStrength = values[HapticStrengthKey],
                keyPreviewsEnabled = values[KeyPreviewsEnabledKey],
                soundStyle = values[SoundStyleKey],
                soundVolumePercent = values[SoundVolumePercentKey],
                legacySoundVolume = values[LegacySoundVolumeKey],
                customSoundFile = values[CustomSoundFileKey],
                customSoundName = values[CustomSoundNameKey],
            )
        }
        .distinctUntilChanged()

    suspend fun setHapticsEnabled(enabled: Boolean) {
        dataStore.edit { it[HapticsEnabledKey] = enabled }
    }

    /** Vibration off when [strength] is null, otherwise on at [strength], in one write. */
    suspend fun selectHaptics(strength: KeyboardHapticStrength?) {
        dataStore.edit { values ->
            values[HapticsEnabledKey] = strength != null
            if (strength != null) values[HapticStrengthKey] = strength.storageId
        }
    }

    suspend fun setKeyPreviewsEnabled(enabled: Boolean) {
        dataStore.edit { it[KeyPreviewsEnabledKey] = enabled }
    }

    /** Sound off when [style] is null, otherwise on in [style], in one write. */
    suspend fun selectSounds(style: KeyboardSoundStyle?) {
        dataStore.edit { values ->
            values[SoundsEnabledKey] = style != null
            if (style != null) values[SoundStyleKey] = style.storageId
        }
    }

    /** Makes [sound] the user's key sound and turns sound on in it, in one write. */
    suspend fun selectCustomSound(sound: CustomKeySound) {
        dataStore.edit { values ->
            values[CustomSoundFileKey] = sound.fileName
            values[CustomSoundNameKey] = sound.displayName
            values[SoundStyleKey] = KeyboardSoundStyle.CUSTOM.storageId
            values[SoundsEnabledKey] = true
        }
    }

    /** Forgets the user's key sound, returning to the default style if it was in use. */
    suspend fun removeCustomSound() {
        dataStore.edit { values ->
            values.remove(CustomSoundFileKey)
            values.remove(CustomSoundNameKey)
            if (values[SoundStyleKey] == KeyboardSoundStyle.CUSTOM.storageId) {
                values[SoundStyleKey] = KeyboardSoundStyle.Default.storageId
            }
        }
    }

    /** Stores [volume] as a percentage, retiring the named level installs from before the slider kept. */
    suspend fun setSoundVolume(volume: KeyboardSoundVolume) {
        dataStore.edit { values ->
            values[SoundVolumePercentKey] = volume.percent
            values.remove(LegacySoundVolumeKey)
        }
    }

    private companion object {
        val HapticsEnabledKey = booleanPreferencesKey("haptics_enabled")
        val SoundsEnabledKey = booleanPreferencesKey("sounds_enabled")
        val HapticStrengthKey = stringPreferencesKey("haptic_strength")
        val KeyPreviewsEnabledKey = booleanPreferencesKey("key_previews_enabled")
        val SoundStyleKey = stringPreferencesKey("sound_style")
        val SoundVolumePercentKey = intPreferencesKey("sound_volume_percent")

        /** The named level (soft, medium, loud) installs from before the slider stored. */
        val LegacySoundVolumeKey = stringPreferencesKey("sound_volume")
        val CustomSoundFileKey = stringPreferencesKey("sound_custom_file")
        val CustomSoundNameKey = stringPreferencesKey("sound_custom_name")
    }
}

internal object KeyboardFeedbackSettingCodec {
    fun decode(
        hapticsEnabled: Boolean?,
        soundsEnabled: Boolean?,
        hapticStrength: String? = null,
        keyPreviewsEnabled: Boolean? = null,
        soundStyle: String? = null,
        soundVolumePercent: Int? = null,
        legacySoundVolume: String? = null,
        customSoundFile: String? = null,
        customSoundName: String? = null,
    ): KeyboardFeedbackPreferences {
        val customSound = customSoundFile?.let { file -> CustomKeySound(file, customSoundName.orEmpty()) }
        val style = KeyboardSoundStyle.fromStorage(soundStyle)
        return KeyboardFeedbackPreferences(
            hapticsEnabled = hapticsEnabled ?: KeyboardFeedbackPreferences.Default.hapticsEnabled,
            soundsEnabled = soundsEnabled ?: KeyboardFeedbackPreferences.Default.soundsEnabled,
            hapticStrength = KeyboardHapticStrength.fromStorage(hapticStrength),
            keyPreviewsEnabled = keyPreviewsEnabled ?: true,
            // A custom style whose sound is gone falls back rather than playing nothing.
            soundStyle = style.takeUnless { it == KeyboardSoundStyle.CUSTOM && customSound == null }
                ?: KeyboardSoundStyle.Default,
            soundVolume = KeyboardSoundVolume.fromStorage(soundVolumePercent, legacySoundVolume),
            customSound = customSound,
        )
    }
}

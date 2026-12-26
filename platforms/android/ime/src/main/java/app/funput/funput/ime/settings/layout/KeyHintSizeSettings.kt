package app.funput.funput.ime.settings.layout

import android.content.Context
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.core.stringPreferencesKey
import app.funput.funput.ime.settings.funputSettingsStore
import app.funput.funput.keyboard.layout.hints.KeyHintSize
import java.io.IOException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

/** Persists how big the Vietnamese marks printed on the keys are, shared by the app and the IME. */
class KeyHintSizeSettings(context: Context) {
    private val dataStore = context.applicationContext.funputSettingsStore

    val size: Flow<KeyHintSize> = dataStore.data
        .catch { error ->
            if (error is IOException) emit(emptyPreferences()) else throw error
        }
        .map { preferences -> KeyHintSizeSettingCodec.decode(preferences[SizeKey]) }
        .distinctUntilChanged()

    suspend fun setSize(size: KeyHintSize) {
        dataStore.edit { preferences -> preferences[SizeKey] = KeyHintSizeSettingCodec.encode(size) }
    }

    companion object {
        val DefaultSize = KeyHintSize.Default

        private val SizeKey = stringPreferencesKey("key_hint_size")
    }
}

internal object KeyHintSizeSettingCodec {
    fun encode(size: KeyHintSize): String = size.name.lowercase()

    /** A value this version does not know reads as the default, as an absent one does. */
    fun decode(value: String?): KeyHintSize =
        KeyHintSize.entries.firstOrNull { encode(it) == value } ?: KeyHintSizeSettings.DefaultSize
}

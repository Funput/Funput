package app.funput.funput.ui.settings.feedback.sound

import android.net.Uri
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import app.funput.funput.ime.settings.sound.CustomKeySound
import app.funput.funput.ime.settings.sound.CustomKeySoundImport
import app.funput.funput.ime.settings.sound.customKeySoundDirectory
import app.funput.funput.ime.settings.sound.customKeySoundStore
import app.funput.funput.ime.settings.sound.importCustomKeySound
import app.funput.funput.keyboard.sound.KeyboardSoundChoice
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.keyboard.sound.KeyboardSoundVolume
import app.funput.funput.ui.FunputSettingsState
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** The key sound settings, from the quick settings tile to the sheet, and every action on them. */
@Immutable
internal class KeySoundState(
    val enabled: Boolean,
    /** Remembered while sound is off; see [activeStyle]. */
    val style: KeyboardSoundStyle = KeyboardSoundStyle.Default,
    val volume: KeyboardSoundVolume = KeyboardSoundVolume.Default,
    /** The user's own sound, or null before they pick one. */
    val custom: CustomKeySound? = null,
    /** Where [custom] is stored, to play it as a sample. */
    val customDirectory: File? = null,
    /** Why the file picked last was turned down, until the next pick. */
    val rejection: CustomKeySoundImport.Reason? = null,
    /** Sound off when null, otherwise on in the given style. */
    val onStyleSelected: (KeyboardSoundStyle?) -> Unit = {},
    val onVolumeSelected: (KeyboardSoundVolume) -> Unit = {},
    /** Imports the picked file and, once it is accepted, makes it the sound. */
    val onCustomPicked: (Uri) -> Unit = {},
    val onCustomRemoved: () -> Unit = {},
) {
    /** The style key presses sound in, or null when sound is off. */
    val activeStyle: KeyboardSoundStyle?
        get() = style.takeIf { enabled }

    /** One press of [style] at [level], for the sheet to play as the user chooses. */
    fun sample(style: KeyboardSoundStyle, level: KeyboardSoundVolume = volume): KeyboardSoundChoice {
        val customFile = custom?.takeIf { style == KeyboardSoundStyle.CUSTOM }?.let { sound ->
            customDirectory?.let(sound::file)
        }
        return KeyboardSoundChoice(style, level, customFile)
    }

    companion object {
        val Inert = KeySoundState(enabled = false)
    }
}

/**
 * Binds [KeySoundState] to the feedback store. Importing a file reads and probes it, so it runs
 * off the main thread; an accepted file becomes the sound in one write, then older files go.
 */
@Composable
internal fun rememberKeySoundState(settings: FunputSettingsState): KeySoundState {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var rejection by remember { mutableStateOf<CustomKeySoundImport.Reason?>(null) }
    val feedback = settings.feedback
    val store = settings.feedbackStore

    return KeySoundState(
        enabled = feedback.soundsEnabled,
        style = feedback.soundStyle,
        volume = feedback.soundVolume,
        custom = feedback.customSound,
        customDirectory = remember(context) { context.customKeySoundDirectory() },
        rejection = rejection,
        onStyleSelected = { style -> scope.launch { store.selectSounds(style) } },
        onVolumeSelected = { volume -> scope.launch { store.setSoundVolume(volume) } },
        onCustomPicked = { uri ->
            rejection = null
            // Finishes even if the screen goes away mid-import, so the pick is kept, not dropped.
            scope.launch {
                withContext(NonCancellable) {
                    when (val result = withContext(Dispatchers.IO) { context.importCustomKeySound(uri) }) {
                        is CustomKeySoundImport.Imported -> {
                            store.selectCustomSound(result.sound)
                            withContext(Dispatchers.IO) { context.customKeySoundStore().removeUnreferenced(result.sound) }
                        }
                        is CustomKeySoundImport.Rejected -> rejection = result.reason
                    }
                }
            }
        },
        onCustomRemoved = {
            rejection = null
            scope.launch {
                store.removeCustomSound()
                withContext(Dispatchers.IO) { context.customKeySoundStore().removeUnreferenced(keep = null) }
            }
        },
    )
}

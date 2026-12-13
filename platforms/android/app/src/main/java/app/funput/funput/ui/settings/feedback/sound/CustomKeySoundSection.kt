package app.funput.funput.ui.settings.feedback.sound

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import app.funput.funput.R
import app.funput.funput.ime.settings.sound.CustomKeySoundImport.Reason
import app.funput.funput.keyboard.KeyboardSounds
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.ui.kit.cards.FunputDivider
import app.funput.funput.ui.kit.cards.FunputSection
import app.funput.funput.ui.kit.rows.ActionRow
import app.funput.funput.ui.kit.rows.ChoiceRow
import app.funput.funput.ui.kit.rows.FunputRow
import app.funput.funput.ui.kit.theme.FunputUi

/**
 * The user's own key sound, below the bundled styles. Until a file is picked it is one action
 * opening the system file picker; afterwards it is a choice like the styles above, named after
 * the file, with actions to replace or remove it. A freshly accepted file plays once, as the
 * styles do when chosen; a refused one says why inside the card, where TalkBack announces it.
 */
@Composable
internal fun CustomKeySoundSection(state: KeySoundState) {
    val view = LocalView.current
    var awaitingSample by rememberSaveable { mutableStateOf(false) }
    val picker = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        awaitingSample = uri != null
        uri?.let(state.onCustomPicked)
    }
    val pick = { picker.launch(arrayOf(AudioMimeType)) }

    LaunchedEffect(state.custom, state.rejection) {
        if (!awaitingSample) return@LaunchedEffect
        if (state.rejection != null) awaitingSample = false
        if (state.custom != null && state.activeStyle == KeyboardSoundStyle.CUSTOM) {
            KeyboardSounds.performSample(view, state.sample(KeyboardSoundStyle.CUSTOM))
            awaitingSample = false
        }
    }

    FunputSection(
        title = stringResource(R.string.key_sound_custom),
        footer = stringResource(R.string.key_sound_custom_footer),
    ) {
        val custom = state.custom
        if (custom == null) {
            ActionRow(
                title = stringResource(R.string.key_sound_custom_pick),
                onClick = pick,
                modifier = Modifier.testTag(CustomKeySoundPickTag),
            )
        } else {
            ChoiceRow(
                title = custom.displayName.ifEmpty { stringResource(R.string.key_sound_custom) },
                summary = stringResource(R.string.key_sound_custom_summary),
                selected = state.activeStyle == KeyboardSoundStyle.CUSTOM,
                onSelect = {
                    state.onStyleSelected(KeyboardSoundStyle.CUSTOM)
                    KeyboardSounds.performSample(view, state.sample(KeyboardSoundStyle.CUSTOM))
                },
                modifier = Modifier.testTag(keySoundTag(KeySoundOption.CUSTOM)),
            )
            FunputDivider()
            ActionRow(title = stringResource(R.string.key_sound_custom_change), onClick = pick)
            FunputDivider()
            ActionRow(
                title = stringResource(R.string.key_sound_custom_remove),
                onClick = state.onCustomRemoved,
                destructive = true,
            )
        }
        state.rejection?.let { reason ->
            FunputDivider()
            FunputRow(
                title = stringResource(reason.message),
                titleColor = FunputUi.colors.destructive,
                modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
            )
        }
    }
}

/** Why a picked file was refused, in words the user can act on. */
internal val Reason.message: Int
    @StringRes get() = when (this) {
        Reason.UNREADABLE -> R.string.key_sound_custom_unreadable
        Reason.NOT_AUDIO -> R.string.key_sound_custom_not_audio
        Reason.TOO_LONG -> R.string.key_sound_custom_too_long
        Reason.TOO_LARGE -> R.string.key_sound_custom_too_large
    }

/** Test tag of the action that picks the first file. */
internal const val CustomKeySoundPickTag = "key-sound-custom-pick"

private const val AudioMimeType = "audio/*"

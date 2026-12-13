package app.funput.funput.ui.settings.feedback.sound

import android.os.SystemClock
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import app.funput.funput.R
import app.funput.funput.keyboard.KeyboardSounds
import app.funput.funput.keyboard.sound.KeyboardSoundChoice
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.keyboard.sound.KeyboardSoundVolume
import app.funput.funput.ui.kit.rows.SliderRow

/**
 * The key sound volume as a slider in [KeyboardSoundVolume.Step] increments. The drag stays local
 * and is stored once on release, but each new step plays the chosen [style] at that level, so the
 * user hears where they are while dragging. Disabled while sound is off, with [style] null.
 */
@Composable
internal fun KeySoundVolumeSlider(
    style: KeyboardSoundStyle?,
    volume: KeyboardSoundVolume,
    onVolumeSelect: (KeyboardSoundVolume) -> Unit,
    modifier: Modifier = Modifier,
) {
    val view = LocalView.current
    val sampler = remember { VolumeSampler() }
    var draft by remember(volume) { mutableFloatStateOf(volume.percent.toFloat()) }
    val shown = KeyboardSoundVolume.of(draft)

    SliderRow(
        title = stringResource(R.string.key_sound_volume_header),
        value = draft,
        onValueChange = { percent ->
            draft = percent
            val level = KeyboardSoundVolume.of(percent)
            if (style != null && sampler.shouldPlay(level)) {
                KeyboardSounds.performSample(view, KeyboardSoundChoice(style, level))
            }
        },
        onValueChangeFinished = {
            val level = KeyboardSoundVolume.of(draft)
            if (style != null && sampler.settle(level)) {
                KeyboardSounds.performSample(view, KeyboardSoundChoice(style, level))
            }
            onVolumeSelect(level)
        },
        valueLabel = stringResource(R.string.key_sound_volume_percent, shown.percent),
        valueRange = 0f..KeyboardSoundVolume.Full.percent.toFloat(),
        steps = KeyboardSoundVolume.Full.percent / KeyboardSoundVolume.Step - 1,
        rangeLabels = stringResource(R.string.key_sound_volume_min) to stringResource(R.string.key_sound_volume_max),
        enabled = style != null,
        modifier = modifier.testTag(KeySoundVolumeTag),
    )
}

/**
 * Decides which drag steps to play: a level the user has moved to, and no faster than
 * [MinIntervalMillis], so a quick fling does not stack a burst of samples. The level the drag
 * stops on always plays, even when it came too soon after the last one.
 */
private class VolumeSampler {
    private var lastLevel: KeyboardSoundVolume? = null
    private var lastPlayedAt = 0L

    fun shouldPlay(level: KeyboardSoundVolume): Boolean {
        val now = SystemClock.uptimeMillis()
        if (level == lastLevel || now - lastPlayedAt < MinIntervalMillis) return false
        lastLevel = level
        lastPlayedAt = now
        return true
    }

    /** Whether the level the drag ended on still needs playing; the next drag starts afresh. */
    fun settle(level: KeyboardSoundVolume): Boolean {
        val unheard = level != lastLevel
        lastLevel = null
        lastPlayedAt = 0L
        return unheard
    }

    private companion object {
        const val MinIntervalMillis = 90L
    }
}

/** Test tag of the volume control. */
internal const val KeySoundVolumeTag = "key-sound-volume"

package app.funput.funput.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import app.funput.funput.R
import app.funput.funput.ime.clipboard.model.ClipboardExpiry
import app.funput.funput.ime.settings.AppearanceMode
import app.funput.funput.ime.settings.ToneStyle
import app.funput.funput.keyboard.layout.hints.KeyHintSize
import app.funput.funput.keyboard.model.KeyboardInputMethod
import app.funput.funput.keyboard.placement.KeyboardPlacementMode
import app.funput.funput.keyboard.placement.OneHandedSide
import app.funput.funput.theme.KeyboardThemeId

/** One choice in a picker sheet: the stored [value], what the user reads, and an optional hint. */
internal data class PickerOption<T>(
    val value: T,
    val label: String,
    val summary: String? = null,
)

@Composable
internal fun ToneStyle.label(): String = when (this) {
    ToneStyle.TRADITIONAL -> stringResource(R.string.tone_style_traditional)
    ToneStyle.MODERN -> stringResource(R.string.tone_style_modern)
}

@Composable
internal fun KeyboardInputMethod.label(): String = when (this) {
    KeyboardInputMethod.TELEX -> stringResource(R.string.input_method_telex)
    KeyboardInputMethod.TELEX_ADVANCED -> stringResource(R.string.input_method_telex_advanced)
    KeyboardInputMethod.VNI -> stringResource(R.string.input_method_vni)
}

@Composable
internal fun KeyboardInputMethod.summary(): String = when (this) {
    KeyboardInputMethod.TELEX -> stringResource(R.string.input_method_telex_summary)
    KeyboardInputMethod.TELEX_ADVANCED -> stringResource(R.string.input_method_telex_advanced_summary)
    KeyboardInputMethod.VNI -> stringResource(R.string.input_method_vni_summary)
}

@Composable
internal fun KeyboardPlacementMode.label(): String = when (this) {
    KeyboardPlacementMode.STANDARD -> stringResource(R.string.keyboard_mode_standard)
    KeyboardPlacementMode.ELEVATED -> stringResource(R.string.keyboard_mode_elevated)
    KeyboardPlacementMode.ONE_HANDED -> stringResource(R.string.keyboard_mode_one_handed)
}

@Composable
internal fun OneHandedSide.label(): String = when (this) {
    OneHandedSide.LEFT -> stringResource(R.string.keyboard_side_left)
    OneHandedSide.RIGHT -> stringResource(R.string.keyboard_side_right)
}

@Composable
internal fun AppearanceMode.label(): String = when (this) {
    AppearanceMode.SYSTEM -> stringResource(R.string.settings_theme_system)
    AppearanceMode.LIGHT -> stringResource(R.string.settings_theme_light)
    AppearanceMode.DARK -> stringResource(R.string.settings_theme_dark)
}

@Composable
internal fun KeyboardThemeId.label(): String = when (this) {
    KeyboardThemeId.Light -> stringResource(R.string.settings_keyboard_theme_light)
    else -> stringResource(R.string.settings_keyboard_theme_dark)
}

@Composable
internal fun inputMethodOptions() = KeyboardInputMethod.entries.map {
    PickerOption(it, it.label(), it.summary())
}

@Composable
internal fun keyboardPlacementOptions() = KeyboardPlacementMode.entries.map {
    PickerOption(it, it.label())
}

@Composable
internal fun toneStyleOptions() = ToneStyle.entries.map { PickerOption(it, it.label()) }

@Composable
internal fun ClipboardExpiry.label(): String = when (this) {
    ClipboardExpiry.HOUR -> stringResource(R.string.settings_clipboard_expiry_hour)
    ClipboardExpiry.DAY -> stringResource(R.string.settings_clipboard_expiry_day)
    ClipboardExpiry.WEEK -> stringResource(R.string.settings_clipboard_expiry_week)
}

@Composable
private fun ClipboardExpiry.summary(): String = when (this) {
    ClipboardExpiry.HOUR -> stringResource(R.string.settings_clipboard_expiry_hour_summary)
    ClipboardExpiry.DAY -> stringResource(R.string.settings_clipboard_expiry_day_summary)
    ClipboardExpiry.WEEK -> stringResource(R.string.settings_clipboard_expiry_week_summary)
}

@Composable
internal fun clipboardExpiryOptions() = ClipboardExpiry.entries.map {
    PickerOption(it, it.label(), it.summary())
}

@Composable
internal fun KeyHintSize.label(): String = when (this) {
    KeyHintSize.AUTOMATIC -> stringResource(R.string.key_hint_size_automatic)
    KeyHintSize.MEDIUM -> stringResource(R.string.key_hint_size_medium)
    KeyHintSize.LARGE -> stringResource(R.string.key_hint_size_large)
}

@Composable
private fun KeyHintSize.summary(): String = when (this) {
    KeyHintSize.AUTOMATIC -> stringResource(R.string.key_hint_size_automatic_summary)
    KeyHintSize.MEDIUM -> stringResource(R.string.key_hint_size_medium_summary)
    KeyHintSize.LARGE -> stringResource(R.string.key_hint_size_large_summary)
}

@Composable
internal fun keyHintSizeOptions() = KeyHintSize.entries.map {
    PickerOption(it, it.label(), it.summary())
}

package app.funput.funput.ui.settings.quick

import androidx.annotation.DrawableRes
import androidx.annotation.StringRes
import app.funput.funput.R
import app.funput.funput.ui.kit.icons.FunputIcons
import app.funput.funput.ui.settings.SettingsPicker
import app.funput.funput.ui.settings.SettingsScreenState
import app.funput.funput.ui.settings.feedback.HapticStrengthOption
import app.funput.funput.ui.settings.feedback.sound.KeySoundOption

/**
 * The tiles of the hub's quick settings, in grid order: the switches people flip by taste rather
 * than set once. [title] is the short name on the tile, [accessibilityTitle] the setting's full
 * name, which TalkBack reads and the settings pages use.
 *
 * The same six tiles as iOS, in the same order.
 */
internal enum class QuickSetting(
    @param:StringRes val title: Int,
    @param:StringRes val accessibilityTitle: Int,
    @param:DrawableRes val icon: Int,
    private val read: (SettingsScreenState) -> Boolean,
    private val write: (SettingsScreenState) -> (Boolean) -> Unit,
) {
    // Back on at the remembered strength and style, as on iOS; tapping the tile opens their sheet instead.
    HAPTICS(
        R.string.quick_haptics, R.string.settings_haptics_title, FunputIcons.Haptics,
        { it.hapticsEnabled },
        { state -> { on -> state.onHapticStrengthSelected(state.hapticStrength.takeIf { on }) } },
    ),
    SOUNDS(
        R.string.quick_sounds, R.string.settings_sounds_title, FunputIcons.Sound,
        { it.keySound.enabled },
        { state -> { on -> state.keySound.onStyleSelected(state.keySound.style.takeIf { on }) } },
    ),
    AUTO_CAPITALIZE(
        R.string.quick_capitalize, R.string.settings_auto_capitalize_title, FunputIcons.Capitalize,
        { it.smartComposition.autoCapitalizeEnabled }, { it.onAutoCapitalizeChanged },
    ),
    SUGGESTIONS(
        R.string.quick_suggestions, R.string.settings_personal_suggestions_title, FunputIcons.Suggestions,
        { it.personalSuggestionsEnabled }, { it.onPersonalSuggestionsChanged },
    ),
    NUMBER_ROW(
        R.string.quick_number_row, R.string.settings_number_row_title, FunputIcons.NumberRow,
        { it.showsNumberRow }, { it.onShowsNumberRowChanged },
    ),
    KEY_PREVIEWS(
        R.string.quick_key_previews, R.string.settings_key_previews_title, FunputIcons.KeyPreview,
        { it.keyPreviewsEnabled }, { it.onKeyPreviewsChanged },
    ),
    ;

    /**
     * Whether this tile cannot be changed in [state]. VNI types tones with the digits, so for it
     * the number row is always on.
     */
    fun isLocked(state: SettingsScreenState): Boolean = this == NUMBER_ROW && !state.inputMethod.isTelexFamily

    /** Whether the tile shows as on: a locked number row always is. */
    fun isOn(state: SettingsScreenState): Boolean = isLocked(state) || read(state)

    /**
     * The sheet tapping the tile opens rather than flipping it, or null: vibration has strengths and
     * sound has styles and volumes.
     */
    val choice: SettingsPicker?
        get() = when (this) {
            HAPTICS -> SettingsPicker.HAPTIC_STRENGTH
            SOUNDS -> SettingsPicker.KEY_SOUND
            else -> null
        }

    /** What TalkBack says tapping the tile does when it opens [choice], or null when it has none. */
    @get:StringRes
    val choiceLabel: Int?
        get() = when (choice) {
            SettingsPicker.HAPTIC_STRENGTH -> R.string.quick_haptics_choose
            SettingsPicker.KEY_SOUND -> R.string.quick_sounds_choose
            else -> null
        }

    /** The tile's state line: "Bật", "Tắt", "Luôn bật" when locked, the vibration strength or the sound style. */
    @StringRes
    fun stateLabel(state: SettingsScreenState): Int = when {
        isLocked(state) -> R.string.quick_locked
        this == HAPTICS -> HapticStrengthOption.of(state.activeHapticStrength).title
        this == SOUNDS -> KeySoundOption.of(state.keySound.activeStyle).title
        isOn(state) -> R.string.quick_on
        else -> R.string.quick_off
    }

    /** Flips the setting through [state]; a locked tile ignores the tap. */
    fun toggle(state: SettingsScreenState) {
        if (!isLocked(state)) write(state)(!read(state))
    }
}

package app.funput.funput.ui.settings.feedback.sound

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performSemanticsAction
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.keyboard.sound.KeyboardSoundVolume
import app.funput.funput.ui.kit.theme.FunputUiTheme
import app.funput.funput.uitesting.SCREENSHOT_SDK
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The sound sheet marks the current style, stays open while the user tries each one, and sets the volume. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [SCREENSHOT_SDK], qualifiers = "vi")
class KeySoundSheetTest {
    @get:Rule
    val compose = createComposeRule()

    private val styles = mutableListOf<KeyboardSoundStyle?>()
    private val volumes = mutableListOf<KeyboardSoundVolume>()
    private var dismissed = 0

    private fun show(initial: KeyboardSoundStyle?) = compose.setContent {
        var selected by remember { mutableStateOf(initial) }
        var volume by remember { mutableStateOf(KeyboardSoundVolume.Default) }
        val state = KeySoundState(
            enabled = selected != null,
            style = selected ?: KeyboardSoundStyle.Default,
            volume = volume,
            onStyleSelected = { styles += it; selected = it },
            onVolumeSelected = { volumes += it; volume = it },
        )
        FunputUiTheme(isDark = false) {
            KeySoundSheet(state = state, onDismiss = { dismissed += 1 })
        }
    }

    private fun tap(option: KeySoundOption) =
        compose.onNodeWithTag(keySoundTag(option)).performScrollTo().performClick()

    @Test
    fun `choosing styles in turn keeps the sheet open, and off is a choice too`() {
        show(KeyboardSoundStyle.SYSTEM)

        compose.onNodeWithTag(keySoundTag(KeySoundOption.SYSTEM)).assertIsSelected()
        tap(KeySoundOption.WOOD)
        tap(KeySoundOption.MARIMBA)
        tap(KeySoundOption.OFF)

        compose.onNodeWithTag(keySoundTag(KeySoundOption.OFF)).performScrollTo().assertIsSelected()
        assertEquals(listOf(KeyboardSoundStyle.WOOD, KeyboardSoundStyle.MARIMBA, null), styles)
        assertEquals(0, dismissed)
    }

    private fun slideVolume(percent: Float) =
        compose.onNodeWithContentDescription("Âm lượng").performSemanticsAction(SemanticsActions.SetProgress) {
            it(percent)
        }

    @Test
    fun `the slider stores the level in steps of five, and stays in place once sound is off`() {
        show(KeyboardSoundStyle.BUBBLE)

        slideVolume(43f)
        tap(KeySoundOption.OFF)

        compose.onNodeWithTag(KeySoundVolumeTag).assertIsDisplayed()
        compose.onNodeWithText("45%").assertIsDisplayed()
        compose.onNodeWithContentDescription("Âm lượng").assertIsNotEnabled()
        assertEquals(listOf(KeyboardSoundVolume.of(45)), volumes)
    }

    @Test
    fun `the volume cannot be changed while sound is off`() {
        show(null)

        compose.onNodeWithContentDescription("Âm lượng").assertIsNotEnabled()
        compose.onNodeWithText("70%").assertIsDisplayed()
        assertEquals(emptyList<KeyboardSoundVolume>(), volumes)
    }

    @Test
    fun `every option maps back to itself, every style has one, and only the custom one is unlisted`() {
        KeySoundOption.entries.forEach { option -> assertEquals(option, KeySoundOption.of(option.style)) }
        assertEquals(KeyboardSoundStyle.entries.toSet(), KeySoundOption.entries.mapNotNull { it.style }.toSet())
        assertEquals(KeySoundOption.entries - KeySoundOption.CUSTOM, KeySoundOption.Listed)
    }
}

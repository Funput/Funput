package app.funput.funput.ui.settings.feedback.sound

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotSelected
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import app.funput.funput.ime.settings.sound.CustomKeySound
import app.funput.funput.ime.settings.sound.CustomKeySoundImport.Reason
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.ui.kit.theme.FunputUiTheme
import app.funput.funput.uitesting.SCREENSHOT_SDK
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The user's own sound: picked first, then chosen, replaced or removed, and refusals explained. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [SCREENSHOT_SDK], qualifiers = "vi")
class CustomKeySoundSectionTest {
    @get:Rule
    val compose = createComposeRule()

    private val click = CustomKeySound("a1.sound", "click.wav")
    private val styles = mutableListOf<KeyboardSoundStyle?>()

    private fun show(custom: CustomKeySound?, style: KeyboardSoundStyle, rejection: Reason? = null) =
        compose.setContent {
            var current by remember { mutableStateOf(custom) }
            val state = KeySoundState(
                enabled = true,
                style = style,
                custom = current,
                customDirectory = File("/data/key-sounds"),
                rejection = rejection,
                onStyleSelected = { styles += it },
                onCustomRemoved = { current = null },
            )
            FunputUiTheme(isDark = false) { CustomKeySoundSection(state) }
        }

    @Test
    fun `before a file is picked the section only offers to pick one`() {
        show(custom = null, style = KeyboardSoundStyle.WOOD)

        compose.onNodeWithTag(CustomKeySoundPickTag).assertIsDisplayed()
        compose.onNodeWithText("Xoá âm này").assertDoesNotExist()
    }

    @Test
    fun `a picked sound is a choice named after its file, and choosing it selects the custom style`() {
        show(custom = click, style = KeyboardSoundStyle.WOOD)

        compose.onNodeWithTag(keySoundTag(KeySoundOption.CUSTOM)).assertIsNotSelected().performClick()

        compose.onNodeWithText("click.wav").assertIsDisplayed()
        assertEquals(listOf(KeyboardSoundStyle.CUSTOM), styles)
    }

    @Test
    fun `removing the sound returns the section to picking one`() {
        show(custom = click, style = KeyboardSoundStyle.CUSTOM)

        compose.onNodeWithTag(keySoundTag(KeySoundOption.CUSTOM)).assertIsSelected()
        compose.onNodeWithText("Xoá âm này").performClick()

        compose.onNodeWithTag(CustomKeySoundPickTag).assertIsDisplayed()
    }

    @Test
    fun `a refused file says why`() {
        show(custom = null, style = KeyboardSoundStyle.WOOD, rejection = Reason.TOO_LONG)

        compose.onNodeWithText("Âm này dài hơn 1 giây. Hãy chọn một âm ngắn hơn.").assertIsDisplayed()
    }

    @Test
    fun `the custom sample plays the stored file, and other styles carry none`() {
        val state = KeySoundState(enabled = true, custom = click, customDirectory = File("/data/key-sounds"))

        assertEquals(File("/data/key-sounds/a1.sound"), state.sample(KeyboardSoundStyle.CUSTOM).customFile)
        assertNull(state.sample(KeyboardSoundStyle.WOOD).customFile)
    }
}

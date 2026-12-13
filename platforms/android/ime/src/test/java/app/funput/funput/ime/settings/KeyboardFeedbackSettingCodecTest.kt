package app.funput.funput.ime.settings

import app.funput.funput.ime.settings.sound.CustomKeySound
import app.funput.funput.keyboard.KeyboardHapticStrength
import app.funput.funput.keyboard.sound.KeyboardSoundChoice
import app.funput.funput.keyboard.sound.KeyboardSoundStyle
import app.funput.funput.keyboard.sound.KeyboardSoundVolume
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class KeyboardFeedbackSettingCodecTest {
    @get:Rule
    val folder = TemporaryFolder()

    @Test
    fun `defaults to haptics on and sounds off`() {
        assertEquals(
            KeyboardFeedbackPreferences.Default,
            KeyboardFeedbackSettingCodec.decode(null, null),
        )
    }

    @Test
    fun `restores persisted feedback choices independently`() {
        assertEquals(
            KeyboardFeedbackPreferences(hapticsEnabled = false, soundsEnabled = true),
            KeyboardFeedbackSettingCodec.decode(false, true),
        )
    }

    @Test
    fun `restores the vibration strength, and keeps it while vibration is off`() {
        val off = KeyboardFeedbackSettingCodec.decode(false, false, hapticStrength = "strong")

        assertEquals(KeyboardHapticStrength.STRONG, off.hapticStrength)
        assertEquals(null, off.activeHapticStrength)
        assertEquals(
            KeyboardHapticStrength.STRONG,
            KeyboardFeedbackSettingCodec.decode(true, false, hapticStrength = "strong").activeHapticStrength,
        )
    }

    @Test
    fun `installs from before strengths keep the medium feel`() {
        assertEquals(KeyboardHapticStrength.MEDIUM, KeyboardFeedbackSettingCodec.decode(true, false).hapticStrength)
        assertEquals(
            KeyboardHapticStrength.MEDIUM,
            KeyboardFeedbackSettingCodec.decode(true, false, hapticStrength = "unknown").hapticStrength,
        )
    }

    @Test
    fun `installs from before sound styles keep the system click at its old level`() {
        val upgraded = KeyboardFeedbackSettingCodec.decode(true, true)

        val systemClick = KeyboardSoundChoice(KeyboardSoundStyle.SYSTEM, KeyboardSoundVolume.Default)
        assertEquals(systemClick, upgraded.activeSound(Sounds))
        val unknown = KeyboardFeedbackSettingCodec.decode(true, true, soundStyle = "piano", legacySoundVolume = "max")
        assertEquals(upgraded.activeSound(Sounds), unknown.activeSound(Sounds))
    }

    @Test
    fun `restores the sound style and volume, and keeps them while sound is off`() {
        val off = KeyboardFeedbackSettingCodec.decode(true, false, soundStyle = "marimba", soundVolumePercent = 35)

        assertEquals(null, off.activeSound(Sounds))
        assertEquals(KeyboardSoundStyle.MARIMBA, off.soundStyle)
        val on = KeyboardFeedbackSettingCodec.decode(true, true, soundStyle = "marimba", soundVolumePercent = 35)
        val marimba = KeyboardSoundChoice(KeyboardSoundStyle.MARIMBA, KeyboardSoundVolume.of(35))
        assertEquals(marimba, on.activeSound(Sounds))
    }

    @Test
    fun `a stored percentage wins over the named level installs from before the slider kept`() {
        val upgraded = KeyboardFeedbackSettingCodec.decode(true, true, legacySoundVolume = "loud")
        val moved = KeyboardFeedbackSettingCodec.decode(true, true, soundVolumePercent = 20, legacySoundVolume = "loud")

        assertEquals(KeyboardSoundVolume.Full, upgraded.soundVolume)
        assertEquals(KeyboardSoundVolume.of(20), moved.soundVolume)
    }

    @Test
    fun `key previews stay on until turned off`() {
        assertEquals(true, KeyboardFeedbackSettingCodec.decode(true, false).keyPreviewsEnabled)
        val off = KeyboardFeedbackSettingCodec.decode(true, false, keyPreviewsEnabled = false)
        assertEquals(false, off.keyPreviewsEnabled)
    }

    @Test
    fun `a custom sound plays its file, and stays remembered while another style is chosen`() {
        val custom = KeyboardFeedbackSettingCodec.decode(
            true, true, soundStyle = "custom", customSoundFile = "a1.sound", customSoundName = "click.wav",
        )
        val wood = KeyboardFeedbackSettingCodec.decode(
            true, true, soundStyle = "wood", customSoundFile = "a1.sound", customSoundName = "click.wav",
        )

        val sounds = folder.newFolder("key-sounds").apply { resolve("a1.sound").writeBytes(byteArrayOf(1)) }

        assertEquals(CustomKeySound("a1.sound", "click.wav"), custom.customSound)
        assertEquals(File(sounds, "a1.sound"), custom.activeSound(sounds)?.customFile)
        assertEquals(custom.customSound, wood.customSound)
        assertEquals(null, wood.activeSound(sounds)?.customFile)
    }

    @Test
    fun `a custom sound whose file went missing plays the system click`() {
        val custom = KeyboardFeedbackSettingCodec.decode(
            true, true, soundStyle = "custom", customSoundFile = "a1.sound", customSoundName = "click.wav",
        )

        val missing = custom.activeSound(folder.newFolder("key-sounds"))

        assertEquals(KeyboardSoundStyle.CUSTOM, missing?.style)
        assertEquals(null, missing?.customFile)
    }

    @Test
    fun `a custom style whose sound is gone falls back to the default style`() {
        val orphan = KeyboardFeedbackSettingCodec.decode(true, true, soundStyle = "custom")

        assertEquals(KeyboardSoundStyle.Default, orphan.soundStyle)
        assertEquals(null, orphan.customSound)
    }

    private companion object {
        val Sounds = File("/data/key-sounds")
    }
}

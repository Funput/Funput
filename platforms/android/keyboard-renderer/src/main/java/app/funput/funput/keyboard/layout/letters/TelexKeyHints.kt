package app.funput.funput.keyboard.layout.letters

import app.funput.funput.keyboard.layout.hints.VietnameseKeyMark

/** Tone and clear-key secondary hints for Telex-family letter keys (iOS parity). */
internal object TelexKeyHints {
    private val ByCharacter = mapOf(
        's' to VietnameseKeyMark.ACUTE,
        'f' to VietnameseKeyMark.GRAVE,
        'r' to VietnameseKeyMark.HOOK_ABOVE,
        'x' to VietnameseKeyMark.TILDE,
        'j' to VietnameseKeyMark.DOT_BELOW,
        'z' to VietnameseKeyMark.CLEAR,
    )

    fun hint(character: Char): VietnameseKeyMark? = ByCharacter[character.lowercaseChar()]

    fun accessibilityLabel(character: Char): String? {
        val hint = hint(character) ?: return null
        return "${character.uppercaseChar()}, ${hint.description}"
    }
}

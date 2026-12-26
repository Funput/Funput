package app.funput.funput.keyboard.layout.hints

/**
 * A Vietnamese mark printed in the corner of the key that types it.
 *
 * [glyph] is what the key's secondary label holds; [description] is what TalkBack reads.
 */
internal enum class VietnameseKeyMark(val glyph: String, val description: String) {
    ACUTE("´", "dấu sắc"),
    GRAVE("`", "dấu huyền"),
    HOOK_ABOVE("\u0309", "dấu hỏi"),
    TILDE("˜", "dấu ngã"),
    DOT_BELOW("\u0323", "dấu nặng"),
    CIRCUMFLEX("ˆ", "dấu mũ"),
    HORN("+", "dấu móc"),
    BREVE("˘", "dấu trăng"),
    STROKE("đ", "chữ đ"),
    CLEAR("×", "xóa dấu"),
    ;

    companion object {
        private val ByGlyph = entries.associateBy(VietnameseKeyMark::glyph)

        fun ofGlyph(glyph: String): VietnameseKeyMark? = ByGlyph[glyph]
    }
}

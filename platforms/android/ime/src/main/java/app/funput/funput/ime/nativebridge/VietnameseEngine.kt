package app.funput.funput.ime.nativebridge

import app.funput.funput.ime.nativebridge.configuration.nativeMask
import app.funput.funput.ime.nativebridge.correction.NativeTypoCorrection
import app.funput.funput.ime.nativebridge.correction.TypoCorrectionEngine
import app.funput.funput.ime.shortcuts.undo.IdleShortcutUndo
import app.funput.funput.ime.shortcuts.undo.NativeShortcutUndo
import app.funput.funput.ime.shortcuts.undo.ShortcutUndoEngine
import app.funput.funput.ime.settings.ToneStyle
import app.funput.funput.ime.settings.extraonsets.ExtraOnsetLetters
import app.funput.funput.keyboard.model.KeyboardInputMethod
import app.funput.funput.shortcuts.model.ShortcutLibrary

/**
 * The engine's durable options, applied as one batch by [VietnameseEngine.configure].
 *
 * [autoCapitalize] stays off on Android. The engine's own auto-capitalize keeps
 * running state that only sees keys passing through it, and an Android caret moves
 * for reasons it never hears about — a paste, a tap elsewhere, a field that opened
 * with text in it. `AutoCapitalizationController` asks `funput_core::sentence` about
 * the real document instead, and raises the visible Shift key, which the engine has
 * no way to do.
 */
internal data class EngineConfiguration(
    val inputMethod: KeyboardInputMethod,
    val toneStyle: ToneStyle,
    val smartRestore: Boolean,
    val eagerRestore: Boolean,
    val spellCheck: Boolean,
    val autoCapitalize: Boolean = false,
    val extraOnsets: ExtraOnsetLetters = ExtraOnsetLetters.None,
    val typoCorrection: Boolean = false,
)

/** Platform-independent contract consumed by Android's composition adapter. */
internal interface VietnameseEngine : AutoCloseable {
    /** Method currently active in the engine, used by the Android boundary adapter. */
    val inputMethod: KeyboardInputMethod
        get() = KeyboardInputMethod.TELEX

    /** The typo-correction handshake on this engine; inert unless the engine has one. */
    val correction: TypoCorrectionEngine
        get() = TypoCorrectionEngine.Off

    val shortcutUndo: ShortcutUndoEngine get() = IdleShortcutUndo

    /** Single writer for durable configuration; see [EngineConfiguration]. */
    fun configure(configuration: EngineConfiguration)
    fun setEnabled(enabled: Boolean)
    fun installShortcuts(library: ShortcutLibrary) = Unit
    fun clearShortcuts() = Unit

    /**
     * Re-opens an already-committed [word] as the live composition so the next
     * keystroke edits it. While Vietnamese is on, any word is taken except a space,
     * punctuation, or a leading digit. The caller leaves the document alone on false.
     */
    fun adopt(word: String): Boolean
    fun process(codePoint: Int): String
    fun processBoundary(codePoint: Int): String?
    fun backspace(): String
    fun clear()
}

/** Owns one safe Rust engine handle: the document's, or a panel field's of its own. */
internal class NativeVietnameseEngine : VietnameseEngine {
    private var handle = FunputNative.nativeCreate().also {
        check(it != InvalidHandle) { "Unable to create Funput native engine" }
    }
    override var inputMethod = KeyboardInputMethod.TELEX
        private set
    override val correction: TypoCorrectionEngine = NativeTypoCorrection { withHandle { it } }
    override val shortcutUndo: ShortcutUndoEngine = NativeShortcutUndo { withHandle { it } }
    /** The options last applied, so a panel field can compose the same way. */
    var configuration: EngineConfiguration? = null
        private set

    override fun configure(configuration: EngineConfiguration) = withHandle { value ->
        FunputNative.nativeConfigure(
            value,
            configuration.inputMethod.nativeValue,
            configuration.toneStyle.nativeValue,
            configuration.smartRestore,
            configuration.eagerRestore,
            configuration.spellCheck,
            configuration.autoCapitalize,
        )
        FunputNative.nativeSetExtraOnsets(value, configuration.extraOnsets.nativeMask)
        FunputNative.nativeSetTypoCorrection(value, configuration.typoCorrection)
        inputMethod = configuration.inputMethod
        this.configuration = configuration
    }

    override fun setEnabled(enabled: Boolean) = withHandle { value ->
        FunputNative.nativeSetEnabled(value, enabled)
    }

    override fun installShortcuts(library: ShortcutLibrary) = withHandle { value ->
        FunputNative.nativeClearShortcuts(value)
        library.entries.forEach { entry ->
            FunputNative.nativeAddShortcut(value, entry.trigger, entry.expansion)
        }
        FunputNative.nativeSetShortcutSmartCase(value, library.smartCase)
        FunputNative.nativeSetShortcutsInEnglish(value, library.inEnglish)
        FunputNative.nativeSetShortcutsEnabled(value, library.isEnabled)
    }

    override fun clearShortcuts() = withHandle { value ->
        FunputNative.nativeSetShortcutsEnabled(value, false)
        FunputNative.nativeClearShortcuts(value)
    }

    override fun adopt(word: String): Boolean = withHandle { value ->
        FunputNative.nativeAdopt(value, word)
    }

    override fun process(codePoint: Int): String = withHandle { value ->
        FunputNative.nativeProcess(value, codePoint)
    }

    override fun processBoundary(codePoint: Int): String? = withHandle { value ->
        FunputNative.nativeBoundary(value, codePoint).ifEmpty { null }
    }

    override fun backspace(): String = withHandle(FunputNative::nativeBackspace)

    override fun clear() = withHandle(FunputNative::nativeClear)

    override fun close() {
        if (handle == InvalidHandle) return
        FunputNative.nativeDestroy(handle)
        handle = InvalidHandle
    }

    private inline fun <T> withHandle(operation: (Long) -> T): T {
        check(handle != InvalidHandle) { "Funput native engine is closed" }
        return operation(handle)
    }

    private companion object {
        const val InvalidHandle = 0L
    }
}

internal val KeyboardInputMethod.nativeValue: Int
    get() = when (this) {
        KeyboardInputMethod.TELEX -> 0
        KeyboardInputMethod.VNI -> 1
        KeyboardInputMethod.TELEX_ADVANCED -> 2
    }

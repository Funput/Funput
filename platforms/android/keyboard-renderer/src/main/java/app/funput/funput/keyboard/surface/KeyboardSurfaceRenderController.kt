package app.funput.funput.keyboard.surface

import app.funput.funput.keyboard.suggestion.SuggestionChip
import android.content.Context
import android.content.res.Resources
import android.graphics.Canvas
import app.funput.funput.keyboard.interaction.PressedKeyState
import app.funput.funput.keyboard.KeyboardClipboardHint
import app.funput.funput.keyboard.isPhoneLandscape
import app.funput.funput.keyboard.layout.KeyboardSizingProfile
import app.funput.funput.keyboard.layout.ResolvedKeyboard
import app.funput.funput.keyboard.model.KeyboardEditorMode
import app.funput.funput.keyboard.model.KeyboardEnterAction
import app.funput.funput.keyboard.model.KeyboardLanguage
import app.funput.funput.keyboard.model.ShiftState
import app.funput.funput.keyboard.popover.rendering.KeyPopupLayout
import app.funput.funput.keyboard.rendering.KeyboardCanvasRenderer

internal class KeyboardSurfaceRenderController(
    context: Context,
    private val resources: Resources,
    private val invalidate: () -> Unit,
    private val requestLayout: () -> Unit,
    private val resolveGeometry: () -> Unit,
) {
    private val renderer = KeyboardCanvasRenderer(resources)
    private val background = KeyboardSurfaceBackgroundState(context, invalidate)
    private var width = 0
    private var height = 0
    private val presentation = KeyboardSurfacePresentationState(
        onThemeChanged = { renderer.updateTheme(it, width, height); invalidate() },
        onSizingChanged = { renderer.updateSizing(it); requestLayout(); resolveGeometry(); invalidate() },
        onKeyHintSizeChanged = { renderer.keyHintSize = it; invalidate() },
        onBackgroundImageChanged = background::update,
        onSuggestionsChanged = invalidate,
        onClipboardHintChanged = invalidate,
        onEnterActionChanged = invalidate,
    )

    var keyboardTheme by presentation::keyboardTheme
    var keyboardThemeBackgroundImage by presentation::keyboardThemeBackgroundImage
    val isBackgroundImageSettled: Boolean get() = background.isSettled

    // A landscape phone gets a lower ceiling than the profile itself carries — see
    // KeyboardSizingProfile.constrainedForLandscape. Capping here, the one place a profile is
    // ever handed to presentation state, keeps measurement, geometry, and label scale all
    // reading the same clamped value instead of three copies of the same orientation check.
    var sizingProfile: KeyboardSizingProfile
        get() = presentation.sizingProfile
        set(value) {
            presentation.sizingProfile = value.constrainedForLandscape(resources.configuration.isPhoneLandscape)
        }
    var keyHintSize by presentation::keyHintSize
    var suggestions: List<SuggestionChip> by presentation::suggestions
    var clipboardHint: KeyboardClipboardHint? by presentation::clipboardHint
    var enterAction by presentation::enterAction

    /** The user's "Xem trước phím"; the next press draws with it, so nothing needs redrawing now. */
    var keyPreviewsEnabled = true

    init {
        renderer.updateSizing(sizingProfile)
    }

    fun updateSize(width: Int, height: Int) {
        this.width = width
        this.height = height
        renderer.updateTheme(keyboardTheme, width, height)
    }

    fun draw(
        canvas: Canvas,
        keyboard: ResolvedKeyboard,
        pressedKeys: PressedKeyState,
        shiftState: ShiftState,
        language: KeyboardLanguage,
        editorMode: KeyboardEditorMode,
    ) = renderer.draw(
        canvas,
        width,
        height,
        keyboard,
        background.image,
        background.bitmap,
        suggestions,
        clipboardHint,
        pressedKeys,
        shiftState,
        language,
        enterAction,
        KeyPopupLayout.showsPreviews(secure = editorMode.isPassword, enabled = keyPreviewsEnabled),
    )

    fun clear() {
        background.clear()
    }
}

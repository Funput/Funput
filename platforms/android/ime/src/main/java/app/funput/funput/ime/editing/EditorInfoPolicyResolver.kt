package app.funput.funput.ime.editing

import android.text.InputType
import android.text.TextUtils
import android.view.inputmethod.EditorInfo
import app.funput.funput.ime.editing.correction.policy.CorrectionFieldPolicy
import app.funput.funput.ime.editing.field.SearchFieldInputType

/** Converts Android editor flags into one immutable runtime policy. */
internal object EditorInfoPolicyResolver {
    fun resolve(info: EditorInfo): EditorInfoPolicy = resolve(
        declaredInputType = info.inputType,
        imeOptions = info.imeOptions,
        actionLabel = info.actionLabel,
        actionId = info.actionId,
        packageName = info.packageName,
    )

    internal fun resolve(
        declaredInputType: Int,
        imeOptions: Int,
        actionLabel: CharSequence? = null,
        actionId: Int = 0,
        packageName: String? = null,
    ): EditorInfoPolicy {
        val inputType = SearchFieldInputType.normalize(declaredInputType, imeOptions)
        val editorMode = EditorInfoKeyboardModeResolver.resolve(inputType)
        val isText = inputType and InputType.TYPE_MASK_CLASS == InputType.TYPE_CLASS_TEXT
        val variation = inputType and InputType.TYPE_MASK_VARIATION
        val source = suggestionSource(editorMode.isPassword)
        val learningAllowed = !editorMode.isPassword &&
            !(imeOptions has EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING)
        return EditorInfoPolicy(
            editorMode = editorMode,
            editorAction = EditorInfoActionResolver.resolve(imeOptions, actionLabel, actionId),
            capitalizationModes = capitalizationModes(inputType, isText, editorMode.isPassword),
            allowsAutoCapitalization = isText &&
                !editorMode.isPassword &&
                variation !in UncapitalizedVariations,
            capitalizesUnasked = !(inputType has InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS),
            isMultiline = isText && inputType has InputType.TYPE_TEXT_FLAG_MULTI_LINE,
            suggestionSource = source,
            allowsPersonalizedLearning = learningAllowed,
            allowsPersonalSuggestions = source == ImeSuggestionSource.FUNPUT,
            // URI fields reuse SEARCH so omnibars still compose Vietnamese; they must not expand.
            allowsShortcuts = editorMode.supportsVietnameseComposition &&
                variation != InputType.TYPE_TEXT_VARIATION_URI,
            compositionRenderMode = CompositionCompatibilityPolicy.renderMode(packageName),
            allowsCorrection = CorrectionFieldPolicy.allows(inputType, editorMode),
            isRawKeyEditor = inputType and InputType.TYPE_MASK_CLASS == InputType.TYPE_NULL,
        )
    }

    private fun capitalizationModes(inputType: Int, isText: Boolean, isPassword: Boolean): Int {
        if (!isText || isPassword) return 0
        var modes = 0
        if (inputType has InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS) modes = modes or TextUtils.CAP_MODE_CHARACTERS
        if (inputType has InputType.TYPE_TEXT_FLAG_CAP_WORDS) modes = modes or TextUtils.CAP_MODE_WORDS
        if (inputType has InputType.TYPE_TEXT_FLAG_CAP_SENTENCES) modes = modes or TextUtils.CAP_MODE_SENTENCES
        return modes
    }

    private fun suggestionSource(isPassword: Boolean) =
        if (isPassword) ImeSuggestionSource.NONE else ImeSuggestionSource.FUNPUT

    private infix fun Int.has(flag: Int): Boolean = this and flag != 0

    /**
     * Addresses, not prose. An email or a URI is lower case by convention, and
     * these fields rarely set a CAP flag — under the old rule that silence was
     * enough to keep Funput out, so it now has to be said.
     */
    private val UncapitalizedVariations = intArrayOf(
        InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
        InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
        InputType.TYPE_TEXT_VARIATION_URI,
    )
}

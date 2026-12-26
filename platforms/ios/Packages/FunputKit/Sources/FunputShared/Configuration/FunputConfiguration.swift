import Foundation
import KeyboardLayout

/// The durable, user-facing settings shared between the containing app and the
/// keyboard extension through the App Group.
///
/// Only preferences that must outlive a single keyboard session live here.
/// Values derived from the focused text field (editor mode, layout page,
/// autocapitalization) are resolved live and are intentionally absent.
public struct FunputConfiguration: Codable, Hashable, Sendable {
    public var inputMethod: KeyboardInputMethod
    public var language: KeyboardLanguage
    public var toneStyle: ToneStyleOption
    public var spellCheck: Bool
    public var smartRestore: Bool
    public var eagerRestore: Bool
    /// Additional initial consonants admitted when composing Vietnamese.
    public var extraOnsets: ExtraOnsetLetters
    public var autoCapitalize: Bool
    public var selectedThemeID: String
    public var isHapticFeedbackEnabled: Bool
    public var hapticFeedbackStrength: HapticFeedbackStrength
    public var isKeySoundEnabled: Bool
    public var keySoundStyle: KeySoundStyle
    public var keySoundVolume: KeySoundVolume
    public var keySoundVolumeSource: KeySoundVolumeSource
    public var customKeySound: CustomKeySound?
    public var showsKeyPreviews: Bool
    /// Double-tap space, spacebar cursor panning and swipe-to-delete-word, as one switch.
    public var smartGesturesEnabled: Bool
    /// Whether a space typed after punctuation on a symbol page brings back the letters.
    public var returnsToLettersAfterPunctuation: Bool
    public var showsNumberRow: Bool
    public var layoutPreset: KeyboardLayoutPreset
    public var keySizing: KeyboardKeySizing
    public var keyHintSize: KeyHintSize
    /// Overrides the light/dark appearance the host app would otherwise impose.
    public var keyboardAppearance: KeyboardAppearanceOption
    public var heightScale: Double
    /// Whether the space bar carries the Vietnamese/English switch.
    ///
    /// Off, the keyboard composes Vietnamese and the space bar is just a space bar — no
    /// swipe, no language name, no chevrons.
    public var languageToggleEnabled: Bool
    public var personalSuggestionsEnabled: Bool
    /// Repair a mistyped neighbouring key at the end of a word ("Tự sửa lỗi gõ nhầm
    /// phím"). Needs a word store to weigh candidates against, and does nothing in a
    /// field that has asked for autocorrect to be off.
    public var typoCorrection: Bool
    public var clipboardEnabled: Bool
    public var clipboardExpiry: ClipboardExpiry
    public var personalSuggestionResetToken: UUID?
    public var schemaVersion: Int

    enum CodingKeys: String, CodingKey {
        case inputMethod, language, toneStyle, spellCheck, smartRestore
        case eagerRestore, autoCapitalize, selectedThemeID, extraOnsets
        case isHapticFeedbackEnabled, isKeySoundEnabled, showsKeyPreviews
        case hapticFeedbackStrength, keySoundStyle, keySoundVolume, keySoundVolumeSource, customKeySound
        case smartGesturesEnabled, returnsToLettersAfterPunctuation
        case showsNumberRow, layoutPreset, keySizing, keyHintSize, heightScale, keyboardAppearance
        case personalSuggestionsEnabled, personalSuggestionResetToken, languageToggleEnabled
        case typoCorrection
        case clipboardEnabled, clipboardExpiry, schemaVersion
    }

    public init(
        inputMethod: KeyboardInputMethod = .vni,
        language: KeyboardLanguage = .vietnamese,
        toneStyle: ToneStyleOption = .modern,
        spellCheck: Bool = false,
        smartRestore: Bool = true,
        eagerRestore: Bool = true,
        autoCapitalize: Bool = true,
        selectedThemeID: String = FunputConfiguration.defaultThemeID,
        isHapticFeedbackEnabled: Bool = false,
        hapticFeedbackStrength: HapticFeedbackStrength = .light,
        isKeySoundEnabled: Bool = false,
        keySoundStyle: KeySoundStyle = .system,
        keySoundVolume: KeySoundVolume = .default,
        keySoundVolumeSource: KeySoundVolumeSource = .media,
        customKeySound: CustomKeySound? = nil,
        showsKeyPreviews: Bool = true,
        smartGesturesEnabled: Bool = true,
        returnsToLettersAfterPunctuation: Bool = true,
        showsNumberRow: Bool = false,
        layoutPreset: KeyboardLayoutPreset = .funput,
        keySizing: KeyboardKeySizing = .funput,
        keyHintSize: KeyHintSize = .automatic,
        keyboardAppearance: KeyboardAppearanceOption = .system,
        heightScale: Double = 1,
        languageToggleEnabled: Bool = true,
        personalSuggestionsEnabled: Bool = true,
        typoCorrection: Bool = true,
        clipboardEnabled: Bool = true,
        clipboardExpiry: ClipboardExpiry = .hour,
        personalSuggestionResetToken: UUID? = nil,
        schemaVersion: Int = FunputConfiguration.currentSchemaVersion,
        extraOnsets: ExtraOnsetLetters = []
    ) {
        self.inputMethod = inputMethod
        self.language = language
        self.toneStyle = toneStyle
        self.spellCheck = spellCheck
        self.smartRestore = smartRestore
        self.eagerRestore = eagerRestore
        self.extraOnsets = extraOnsets
        self.autoCapitalize = autoCapitalize
        self.selectedThemeID = selectedThemeID
        self.isHapticFeedbackEnabled = isHapticFeedbackEnabled
        self.hapticFeedbackStrength = hapticFeedbackStrength
        self.isKeySoundEnabled = isKeySoundEnabled
        self.keySoundStyle = keySoundStyle
        self.keySoundVolume = keySoundVolume
        self.keySoundVolumeSource = keySoundVolumeSource
        self.customKeySound = customKeySound
        self.showsKeyPreviews = showsKeyPreviews
        self.smartGesturesEnabled = smartGesturesEnabled
        self.returnsToLettersAfterPunctuation = returnsToLettersAfterPunctuation
        self.showsNumberRow = showsNumberRow
        self.layoutPreset = layoutPreset
        self.keySizing = keySizing
        self.keyHintSize = keyHintSize
        self.keyboardAppearance = keyboardAppearance
        self.heightScale = heightScale
        self.languageToggleEnabled = languageToggleEnabled
        self.personalSuggestionsEnabled = personalSuggestionsEnabled
        self.typoCorrection = typoCorrection
        self.clipboardEnabled = clipboardEnabled
        self.clipboardExpiry = clipboardExpiry
        self.personalSuggestionResetToken = personalSuggestionResetToken
        self.schemaVersion = schemaVersion
    }

    /// Whether the keyboard carries its toolbar band.
    ///
    /// The band holds the suggestions, the clipboard key and the emoji key, so either
    /// feature is reason enough to keep it: tying it to the suggestions alone took the
    /// paste offer away from anyone who wanted the clipboard without them. Secure
    /// layouts arrive with no toolbar of their own and are unaffected.
    public var showsToolbar: Bool { personalSuggestionsEnabled || clipboardEnabled }

    /// Identifier of the bundled default theme. Must equal the default bundled
    /// theme's `id`; a cross-module test guards that equality.
    public static let defaultThemeID = "app.funput.theme.glass"

    /// Schema version emitted by this build. Bump when the stored shape changes.
    public static let currentSchemaVersion = 22
}

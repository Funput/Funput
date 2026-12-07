import Foundation

/// A value snapshot of every preference consumed by the input-method composer.
/// Keeping the mapping centralized makes settings synchronization atomic.
struct ComposerConfiguration: Equatable {
    let inputMethod: InputMethod
    let toneStyle: ToneStyle
    let enabled: Bool
    let smartEnglishRestore: Bool
    let eagerRestore: Bool
    let spellCheckEnabled: Bool
    let autoCapitalizeEnabled: Bool
    let extraOnsets: ExtraOnsetLetters
    let shortcutsEnabled: Bool
    let shortcutSmartCase: Bool
    let shortcutsInEnglish: Bool
    let bracketVowels: Bool

    init(settings: AppSettings) {
        inputMethod = settings.inputMethod
        toneStyle = settings.toneStyle
        enabled = settings.vietnameseEnabled
        smartEnglishRestore = settings.smartEnglishRestore
        eagerRestore = settings.eagerRestore
        spellCheckEnabled = settings.spellCheckEnabled
        autoCapitalizeEnabled = settings.autoCapitalizeEnabled
        extraOnsets = settings.extraOnsets
        shortcutsEnabled = settings.shortcutsEnabled
        shortcutSmartCase = settings.shortcutSmartCase
        shortcutsInEnglish = settings.shortcutsInEnglish
        bracketVowels = settings.bracketVowels
    }

    init(
        inputMethod: InputMethod = .telex,
        toneStyle: ToneStyle = .modern,
        enabled: Bool = true,
        smartEnglishRestore: Bool = true,
        eagerRestore: Bool = true,
        spellCheckEnabled: Bool = false,
        autoCapitalizeEnabled: Bool = false,
        extraOnsets: ExtraOnsetLetters = [],
        shortcutsEnabled: Bool = true,
        shortcutSmartCase: Bool = true,
        shortcutsInEnglish: Bool = true,
        bracketVowels: Bool = true
    ) {
        self.inputMethod = inputMethod
        self.toneStyle = toneStyle
        self.enabled = enabled
        self.smartEnglishRestore = smartEnglishRestore
        self.eagerRestore = eagerRestore
        self.spellCheckEnabled = spellCheckEnabled
        self.autoCapitalizeEnabled = autoCapitalizeEnabled
        self.extraOnsets = extraOnsets
        self.shortcutsEnabled = shortcutsEnabled
        self.shortcutSmartCase = shortcutSmartCase
        self.shortcutsInEnglish = shortcutsInEnglish
        self.bracketVowels = bracketVowels
    }
}

extension FunputComposer {
    func apply(_ configuration: ComposerConfiguration) {
        configure(
            FunputConfig(
                method: configuration.inputMethod.ffiValue,
                tone_style: UInt8(configuration.toneStyle.rawValue),
                smart_restore: configuration.smartEnglishRestore,
                eager_restore: configuration.eagerRestore,
                spell_check: configuration.spellCheckEnabled,
                auto_capitalize: configuration.autoCapitalizeEnabled
            )
        )
        // None of these ride the by-value `FunputConfig`: `enabled` is a runtime
        // toggle, and the gõ tắt switches, extra onsets and bracket vowels are kept off
        // the C struct for ABI stability.
        // Order does not matter — `configure` edits the engine config, never replaces it.
        setShortcutsEnabled(configuration.shortcutsEnabled)
        setShortcutSmartCase(configuration.shortcutSmartCase)
        setShortcutsInEnglish(configuration.shortcutsInEnglish)
        setExtraOnsets(configuration.extraOnsets)
        setBracketVowels(configuration.bracketVowels)
        setEnabled(configuration.enabled)
    }
}

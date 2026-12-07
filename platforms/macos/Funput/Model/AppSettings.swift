import Foundation
import Observation

/// User preferences for Funput, persisted in `UserDefaults`. The Settings UI and
/// `IMKInputController` live in the same process, so they share this
/// store directly. `@Observable` drives live SwiftUI updates.
@Observable
final class AppSettings {
    static let shared = AppSettings()

    var inputMethod: InputMethod {
        didSet { defaults.set(inputMethod.rawValue, forKey: Keys.inputMethod) }
    }
    /// Tone-mark placement style (traditional `hòa` vs modern `hoà`). Read live by
    /// `FunputInputController` and pushed to the engine.
    var toneStyle: ToneStyle {
        didSet { defaults.set(toneStyle.rawValue, forKey: Keys.toneStyle) }
    }
    /// Whether Vietnamese composition is active (vs. English pass-through). Flipped by
    /// the toggle shortcut and the menu bar; read live by `FunputInputController`.
    var vietnameseEnabled: Bool {
        didSet { defaults.set(vietnameseEnabled, forKey: Keys.vietnameseEnabled) }
    }
    /// Auto-restore words that aren't valid Vietnamese (English typing).
    var smartEnglishRestore: Bool {
        didSet { defaults.set(smartEnglishRestore, forKey: Keys.smartEnglishRestore) }
    }
    /// Restore the instant a word becomes non-Vietnamese, without waiting for Space.
    var eagerRestore: Bool {
        didSet { defaults.set(eagerRestore, forKey: Keys.eagerRestore) }
    }
    /// Spell-check ("Kiểm tra chính tả"): only place a diacritic when it forms a valid
    /// Vietnamese syllable, otherwise keep the modifier key literal. Off by default.
    var spellCheckEnabled: Bool {
        didSet { defaults.set(spellCheckEnabled, forKey: Keys.spellCheckEnabled) }
    }
    /// Auto-capitalize ("Tự động viết hoa"): uppercase the first letter at the start of
    /// a sentence. Off by default.
    var autoCapitalizeEnabled: Bool {
        didSet { defaults.set(autoCapitalizeEnabled, forKey: Keys.autoCapitalizeEnabled) }
    }
    /// Letters admitted as initial consonants beyond Vietnamese spelling (`zô`, `fải`,
    /// `wá`, `jờ`), chosen one by one. Empty — the default — admits none.
    var extraOnsets: ExtraOnsetLetters {
        didSet { defaults.set(Int(extraOnsets.rawValue), forKey: Keys.extraOnsets) }
    }
    /// Advanced Telex's `[` → `ơ` and `]` → `ư`. On by default; off, both stay brackets.
    var bracketVowels: Bool {
        didSet { defaults.set(bracketVowels, forKey: Keys.bracketVowels) }
    }
    /// Re-open the previous word on Backspace so the next keystroke retones it
    /// (`chào` + Space + ⌫ + `s` → `cháo`). On by default and deliberately without UI —
    /// Windows and Android just do it too. It exists as an escape hatch for an app whose
    /// text-input bridge misreports the document:
    /// `defaults write app.funput.inputmethod.Funput retoneAfterBackspace -bool false`.
    var retoneAfterBackspace: Bool {
        didSet { defaults.set(retoneAfterBackspace, forKey: Keys.retoneAfterBackspace) }
    }
    /// "Gõ không gạch chân": write the word being composed straight into the document
    /// wherever the app allows it, instead of underlined marked text. On by default; see
    /// `CompositionSession`.
    var directComposition: Bool {
        didSet { defaults.set(directComposition, forKey: Keys.directComposition) }
    }
    /// User-recorded VI/EN toggle hotkey. Defaults to `⌃\`. Read live by
    /// `FunputInputController`.
    var toggleShortcut: KeyCombo {
        didSet { defaults.set(try? JSONEncoder().encode(toggleShortcut), forKey: Keys.toggleShortcut) }
    }
    /// User-recorded hotkey to flip the word being composed VN↔raw. `nil` = off.
    /// Read live by `FunputInputController`.
    var flipShortcut: KeyCombo? {
        didSet { defaults.setJSON(flipShortcut, forKey: Keys.flipShortcut) }
    }
    var launchAtLogin: Bool {
        didSet { defaults.set(launchAtLogin, forKey: Keys.launchAtLogin) }
    }
    var showMenuBarIcon: Bool {
        didSet { defaults.set(showMenuBarIcon, forKey: Keys.showMenuBarIcon) }
    }
    var hasCompletedOnboarding: Bool {
        didSet { defaults.set(hasCompletedOnboarding, forKey: Keys.hasCompletedOnboarding) }
    }
    /// Text-expansion shortcuts (gõ tắt). Persisted as JSON and pushed to the engine by
    /// `FunputInputController`, which re-syncs whenever `shortcutsRevision` changes.
    var shortcuts: [TextShortcut] {
        didSet {
            defaults.set(try? JSONEncoder().encode(shortcuts), forKey: Keys.shortcuts)
            shortcutsRevision &+= 1
        }
    }
    /// Master gõ tắt switch ("Bật gõ tắt"). Off, nothing expands; the table stays
    /// loaded, so flipping it back costs nothing. On by default.
    var shortcutsEnabled: Bool {
        didSet { defaults.set(shortcutsEnabled, forKey: Keys.shortcutsEnabled) }
    }
    var shortcutsInEnglish: Bool {
        didSet { defaults.set(shortcutsInEnglish, forKey: Keys.shortcutsInEnglish) }
    }
    /// Smart-case gõ tắt ("Tự nhận diện hoa/thường"): a trigger matches however it was
    /// capitalized and the expansion is re-cased to match. On by default.
    var shortcutSmartCase: Bool {
        didSet { defaults.set(shortcutSmartCase, forKey: Keys.shortcutSmartCase) }
    }
    /// Bumped on every `shortcuts` mutation so the controller knows when to re-marshal
    /// the table to the engine (instead of doing it on every keystroke). Not persisted.
    @ObservationIgnored private(set) var shortcutsRevision = 0

    /// Persisted per-app VI/EN memory, backed by `funput-ffi`.
    @ObservationIgnored let appLanguageMemory: AppLanguageMemory

    /// Bumped when an external `funput://settings` request arrives (the /Applications
    /// launcher, opened from Spotlight). Observed by the menu bar label, which opens
    /// the Settings window. Not persisted.
    var openSettingsRequest = 0

    @ObservationIgnored private let defaults: UserDefaults

    /// Injectable defaults keep the preference mapping testable without touching
    /// the user's real Funput configuration. Production uses `.standard` above.
    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        let hasExistingSettings = defaults.object(forKey: Keys.inputMethod) != nil
        defaults.register(defaults: Self.registeredDefaults)
        inputMethod = InputMethod.persisted(defaults.object(forKey: Keys.inputMethod))
        toneStyle = .persisted(defaults.object(forKey: Keys.toneStyle), existingInstall: hasExistingSettings)
        vietnameseEnabled = defaults.bool(forKey: Keys.vietnameseEnabled)
        smartEnglishRestore = defaults.bool(forKey: Keys.smartEnglishRestore)
        eagerRestore = defaults.bool(forKey: Keys.eagerRestore)
        spellCheckEnabled = defaults.bool(forKey: Keys.spellCheckEnabled)
        autoCapitalizeEnabled = defaults.bool(forKey: Keys.autoCapitalizeEnabled)
        extraOnsets = .init(rawValue: UInt8(clamping: defaults.integer(forKey: Keys.extraOnsets)))
        bracketVowels = defaults.bool(forKey: Keys.bracketVowels)
        retoneAfterBackspace = defaults.bool(forKey: Keys.retoneAfterBackspace)
        directComposition = defaults.bool(forKey: Keys.directComposition)
        shortcutsEnabled = defaults.bool(forKey: Keys.shortcutsEnabled)
        shortcutsInEnglish = defaults.bool(forKey: Keys.shortcutsInEnglish)
        shortcutSmartCase = defaults.bool(forKey: Keys.shortcutSmartCase)
        toggleShortcut = defaults.json(KeyCombo.self, forKey: Keys.toggleShortcut) ?? .defaultToggle
        flipShortcut = defaults.json(KeyCombo.self, forKey: Keys.flipShortcut)
        launchAtLogin = defaults.bool(forKey: Keys.launchAtLogin)
        showMenuBarIcon = defaults.bool(forKey: Keys.showMenuBarIcon)
        hasCompletedOnboarding = defaults.bool(forKey: Keys.hasCompletedOnboarding)
        appLanguageMemory = AppLanguageMemory(defaults: defaults)
        shortcuts = defaults.json([TextShortcut].self, forKey: Keys.shortcuts) ?? []
        defaults.set(inputMethod.rawValue, forKey: Keys.inputMethod)
        if !hasExistingSettings { defaults.set(toneStyle.rawValue, forKey: Keys.toneStyle) }
    }
}

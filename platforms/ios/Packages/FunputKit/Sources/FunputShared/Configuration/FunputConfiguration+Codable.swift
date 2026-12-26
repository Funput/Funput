import Foundation
import KeyboardLayout

extension FunputConfiguration {
    /// Decodes tolerantly: any missing key keeps its default so adding a field
    /// in a later build never discards a user's other settings.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        var config = FunputConfiguration()
        config.inputMethod = try container.decodeIfPresent(KeyboardInputMethod.self, forKey: .inputMethod) ?? config.inputMethod
        config.language = try container.decodeIfPresent(KeyboardLanguage.self, forKey: .language) ?? config.language
        // Unlike every other line here, an absent key does not fall back to the
        // product default: this one flipped to modern, and a payload written before
        // that belongs to someone already typing traditional placement. Storage that
        // is empty rather than old is not this function's call — see
        // ``FunputConfigurationStore`` and ``ToneStyleInstallCohort``.
        config.toneStyle = try container.decodeIfPresent(ToneStyleOption.self, forKey: .toneStyle) ?? .traditional
        config.spellCheck = try container.decodeIfPresent(Bool.self, forKey: .spellCheck) ?? config.spellCheck
        config.smartRestore = try container.decodeIfPresent(Bool.self, forKey: .smartRestore) ?? config.smartRestore
        config.eagerRestore = try container.decodeIfPresent(Bool.self, forKey: .eagerRestore) ?? config.eagerRestore
        config.extraOnsets = try container.decodeIfPresent(ExtraOnsetLetters.self, forKey: .extraOnsets) ?? config.extraOnsets
        config.autoCapitalize = try container.decodeIfPresent(Bool.self, forKey: .autoCapitalize) ?? config.autoCapitalize
        config.selectedThemeID = try container.decodeIfPresent(String.self, forKey: .selectedThemeID) ?? config.selectedThemeID
        config.isHapticFeedbackEnabled = try container.decodeIfPresent(Bool.self, forKey: .isHapticFeedbackEnabled) ?? config.isHapticFeedbackEnabled
        // Lenient: a strength written by a newer build must not throw away every other setting.
        config.hapticFeedbackStrength = (try? container.decodeIfPresent(HapticFeedbackStrength.self, forKey: .hapticFeedbackStrength)) ?? config.hapticFeedbackStrength
        config.isKeySoundEnabled = try container.decodeIfPresent(Bool.self, forKey: .isKeySoundEnabled) ?? config.isKeySoundEnabled
        // Lenient like the haptic strength: a sound added by a newer build must not throw away every other setting.
        config.keySoundStyle = (try? container.decodeIfPresent(KeySoundStyle.self, forKey: .keySoundStyle)) ?? config.keySoundStyle
        config.keySoundVolume = (try? container.decodeIfPresent(KeySoundVolume.self, forKey: .keySoundVolume)) ?? config.keySoundVolume
        config.keySoundVolumeSource = (try? container.decodeIfPresent(KeySoundVolumeSource.self, forKey: .keySoundVolumeSource)) ?? config.keySoundVolumeSource
        config.customKeySound = (try? container.decodeIfPresent(CustomKeySound.self, forKey: .customKeySound)) ?? nil
        // A custom style with no file to play has nothing to fall back on but the default.
        if config.keySoundStyle == .custom, config.customKeySound == nil { config.keySoundStyle = .system }
        config.showsKeyPreviews = try container.decodeIfPresent(Bool.self, forKey: .showsKeyPreviews) ?? config.showsKeyPreviews
        config.smartGesturesEnabled = try container.decodeIfPresent(Bool.self, forKey: .smartGesturesEnabled) ?? config.smartGesturesEnabled
        config.returnsToLettersAfterPunctuation = try container.decodeIfPresent(Bool.self, forKey: .returnsToLettersAfterPunctuation) ?? config.returnsToLettersAfterPunctuation
        config.showsNumberRow = try container.decodeIfPresent(Bool.self, forKey: .showsNumberRow) ?? config.showsNumberRow
        config.layoutPreset = try container.decodeIfPresent(KeyboardLayoutPreset.self, forKey: .layoutPreset) ?? config.layoutPreset
        config.keySizing = try container.decodeIfPresent(KeyboardKeySizing.self, forKey: .keySizing) ?? config.keySizing
        config.keyHintSize = (try? container.decodeIfPresent(KeyHintSize.self, forKey: .keyHintSize)) ?? config.keyHintSize
        config.heightScale = try container.decodeIfPresent(Double.self, forKey: .heightScale) ?? config.heightScale
        config.keyboardAppearance = try container.decodeIfPresent(KeyboardAppearanceOption.self, forKey: .keyboardAppearance) ?? config.keyboardAppearance
        config.personalSuggestionsEnabled = try container.decodeIfPresent(Bool.self, forKey: .personalSuggestionsEnabled) ?? config.personalSuggestionsEnabled
        config.typoCorrection = try container.decodeIfPresent(Bool.self, forKey: .typoCorrection) ?? config.typoCorrection
        config.personalSuggestionResetToken = try container.decodeIfPresent(UUID.self, forKey: .personalSuggestionResetToken)
        config.languageToggleEnabled = try container.decodeIfPresent(Bool.self, forKey: .languageToggleEnabled) ?? config.languageToggleEnabled
        config.clipboardEnabled = try container.decodeIfPresent(Bool.self, forKey: .clipboardEnabled) ?? config.clipboardEnabled
        config.clipboardExpiry = try container.decodeIfPresent(ClipboardExpiry.self, forKey: .clipboardExpiry) ?? config.clipboardExpiry
        config.schemaVersion = try container.decodeIfPresent(Int.self, forKey: .schemaVersion) ?? config.schemaVersion
        if config.schemaVersion < 2 {
            config.isHapticFeedbackEnabled = false
        }
        if config.schemaVersion < 3 {
            config.isKeySoundEnabled = false
            config.schemaVersion = 3
        }
        if config.schemaVersion < 4 {
            config.showsNumberRow = false
            config.schemaVersion = 4
        }
        if config.schemaVersion < 5 {
            config.schemaVersion = 5
        }
        if config.schemaVersion < 6 {
            config.schemaVersion = 6
        }
        if config.schemaVersion < 7 {
            config.schemaVersion = 7
        }
        // v8 dropped `showsGlobeKey`: iOS draws its own globe below a custom
        // keyboard, so Funput's copy was a duplicate that never shipped visible.
        if config.schemaVersion < 8 {
            config.schemaVersion = 8
        }
        // v9 added the clipboard settings; a payload without them takes the defaults,
        // which is exactly what `decodeIfPresent` above already did.
        if config.schemaVersion < 9 {
            config.schemaVersion = 9
        }
        // v10 added `layoutPreset`. It defaults to `.funput`, which is exactly how every
        // pre-v10 build rendered, so there is nothing to fix up — unlike the `< 4` rung,
        // which stomps a value because that field's default flipped.
        if config.schemaVersion < 10 {
            config.schemaVersion = 10
        }
        // v11 added `smartGesturesEnabled`, defaulting to on for everyone: the gestures
        // it covers are what iOS users already expect from the system keyboard.
        if config.schemaVersion < 11 {
            config.schemaVersion = 11
        }
        // v12 added `keyboardAppearance`. `.system` is the trait-following behaviour every
        // earlier build had, so like the `< 10` rung there is nothing to fix up.
        if config.schemaVersion < 12 {
            config.schemaVersion = 12
        }
        // v13 added `keySizing`. `.funput` is the only sizing earlier builds had.
        if config.schemaVersion < 13 {
            config.schemaVersion = 13
        }
        // v14 added `languageToggleEnabled`. On is the space bar every earlier build drew,
        // so like the `< 10` rung there is nothing to fix up.
        if config.schemaVersion < 14 {
            config.schemaVersion = 14
        }
        // v15 added `returnsToLettersAfterPunctuation`, defaulting to on for everyone like
        // the `< 11` rung: finishing a sentence on the symbol page should not strand the
        // next Vietnamese word there.
        if config.schemaVersion < 15 {
            config.schemaVersion = 15
        }
        // v16 remembers the strength even when feedback is off. Older payloads keep
        // their on/off choice and receive the light profile above.
        if config.schemaVersion < 16 {
            config.schemaVersion = 16
        }
        // v17 added `typoCorrection`, on for everyone. It cannot act until the keyboard
        // also reports where each touch landed, so an older build's stored configuration
        // needs nothing fixed up — it simply gains a switch.
        if config.schemaVersion < 17 {
            config.schemaVersion = 17
        }
        // v18 added `keySoundStyle` and `keySoundVolume`. Earlier builds only played the
        // system click, which `.system` keeps, so like the `< 10` rung nothing needs fixing up.
        if config.schemaVersion < 18 {
            config.schemaVersion = 18
        }
        // v19 added `keySoundVolumeSource`. `.media` is the only volume earlier builds'
        // bundled sounds followed, so like the `< 10` rung nothing needs fixing up.
        if config.schemaVersion < 19 {
            config.schemaVersion = 19
        }
        // v20 stores `keySoundVolume` as a percentage. `KeySoundVolume` itself still reads
        // the three levels earlier builds wrote, at the same loudness, so nothing needs fixing up.
        if config.schemaVersion < 20 {
            config.schemaVersion = 20
        }
        // v21 added `customKeySound` and the `.custom` style. Neither existed before, so nothing needs fixing up.
        if config.schemaVersion < 21 {
            config.schemaVersion = 21
        }
        // v22 added `keyHintSize`. `.automatic` is for everyone, so nothing needs fixing up.
        if config.schemaVersion < 22 {
            config.schemaVersion = 22
        }
        self = config
    }
}

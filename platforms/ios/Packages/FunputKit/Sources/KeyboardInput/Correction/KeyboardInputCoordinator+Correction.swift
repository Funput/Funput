#if os(iOS) && canImport(FunputCore)
import FunputEngine

extension KeyboardInputCoordinator {
    /// What typo correction has done this session. Counts only — never a word.
    public var correctionCounts: FunputCorrectionCounts {
        composer.correctionMetrics
    }

    /// Answer the correction the word boundary just parked, into the same transaction
    /// the boundary key is still building.
    ///
    /// It has to be the same one. A second transaction would close the echo epoch
    /// between the two edits, expose the intermediate document to `textDidChange`,
    /// and let the suggestion tracker learn the typo before the repair replaced it.
    ///
    /// Not every "no" is an answer. When the engine will not pick on its own, the
    /// correction is left parked: the engine keeps it until the next key, and the bar
    /// offers its candidates over the committed word meanwhile.
    ///
    /// `composed` is the syllable the screen showed before the boundary key — the
    /// word the bar named, which can differ from the raw keys the boundary restores.
    func applyPendingCorrection(
        context: inout String?, composed: String, builder: inout InputTransactionBuilder
    ) {
        guard usesEngine, composer.hasPendingCorrection else { return }
        let shown = pendingWord(context: context)
        let choice = chooseCorrection(shown: shown, composed: composed)
        if case let .park(candidates) = choice {
            parkedCorrection = ParkedCorrection(shown: shown ?? composed, candidates: candidates)
            return
        }
        let result = composer.applyCorrection(choice.index)
        switch choice {
        case .apply:
            appliedCorrection = AppliedCorrection(shown: shown ?? composed, composed: composed)
        case .accept:
            composer.dismissCorrectionUndo()
        case .decline, .park:
            break
        }
        guard result.action != .none else { return }
        guard let count = KeyboardReplacement.deletionCount(
            scalars: result.deleteCount, context: context
        ) else {
            abandonUnsafeReplacement()
            return
        }
        builder.deleteBackward(count: count)
        if let current = context { context = String(current.dropLast(count)) }
        builder.insert(result.text)
        context = (context ?? "") + result.text
    }

    /// What the boundary does with the correction it parked.
    enum CorrectionChoice: Equatable {
        /// Apply the candidate at this index, with the one-tap undo behind it.
        case apply(Int)
        /// The user tapped this candidate: apply it, and leave Backspace nothing to
        /// take back, since a choice is not a slip.
        case accept(Int)
        /// Answer "no", and nothing is worth showing either.
        case decline
        /// Leave it parked: the engine would not pick, but these are worth a tap.
        case park(candidates: [String])

        /// The candidate the engine is told to apply; nil answers "no".
        var index: Int? {
            switch self {
            case let .apply(index), let .accept(index): index
            case .decline, .park: nil
            }
        }
    }

    private func chooseCorrection(shown: String?, composed: String) -> CorrectionChoice {
        let candidates = composer.correctionCandidates()
        // The user tapped this word on the bar: no dictionary and no margin stands
        // between them and the word they asked for.
        if let forced = forcedCorrection {
            return candidates.firstIndex { $0.text == forced }.map(CorrectionChoice.accept) ?? .decline
        }
        guard allowsAutocorrect else {
            correctionDeclines.fieldRefused += 1
            return .decline
        }
        // No dictionary, no corrections. The engine offers any structurally valid
        // syllable the touches can reach, and without something to weigh them
        // against, applying one would be a guess.
        guard let dictionary = correctionDictionary else { return .decline }
        // A word that is already a word is what the user meant, however odd it looks
        // to an engine that only knows Vietnamese spelling. Both shapes are asked:
        // the keys the boundary left on screen, and the syllable the user watched
        // while typing — the one the bar names, and the one they keep from it.
        if shown.map(dictionary.recognizes) == true
            || (!composed.isEmpty && dictionary.recognizes(composed)) {
            correctionDeclines.recognized += 1
            #if DEBUG
            logCorrection(shown: shown, decision: "known word")
            #endif
            return .decline
        }
        #if DEBUG
        let before = composer.correctionMetrics
        #endif
        // Every candidate is allowed to win. Filtering to words the dictionary knows
        // is measured to cost nine tenths of the repairs until the list is far larger
        // than the one shipped today — see `docs/features/typo-correction.md` §12.1.
        let uses = candidates.map { dictionary.weight($0.text) }
        let chosen = composer.chooseCorrection(
            uses: uses, allowed: Array(repeating: true, count: candidates.count)
        )
        #if DEBUG
        logCorrection(
            shown: shown,
            decision: chosen.map { "applied \(candidates[$0].text)" }
                ?? declineReason(before: before)
        )
        #endif
        if let chosen { return .apply(chosen) }
        return rankedTexts(candidates: candidates, uses: uses).map { .park(candidates: $0) } ?? .decline
    }

    /// The word the app is showing for the correction being answered, read back out of
    /// the document rather than out of the engine: the boundary character sits after
    /// it, and the engine already counts both together.
    private func pendingWord(context: String?) -> String? {
        guard let context else { return nil }
        let scalars = composer.pendingCorrectionBackspace
        guard scalars > 1 else { return nil }
        let view = context.unicodeScalars
        guard let start = view.index(view.endIndex, offsetBy: -scalars, limitedBy: view.startIndex)
        else { return nil }
        let end = view.index(view.endIndex, offsetBy: -1)
        return String(String.UnicodeScalarView(view[start..<end]))
    }
}
#endif

#if canImport(UIKit)
import KeyboardLayout
import UIKit

extension KeyboardSurfaceView {
    func presentationDidChange(
        from oldValue: KeyboardPresentation,
        backgroundChanged: Bool = false
    ) {
        interactionController.updateFeedback(presentation)
        let layoutChanged = oldValue.layout != presentation.layout
        let sizingChanged = oldValue.sizing != presentation.sizing
        let styleChanged = oldValue.theme != presentation.theme || oldValue.keyHintSize != presentation.keyHintSize
        let edgeBlendChanged = oldValue.blendsSystemEdge != presentation.blendsSystemEdge
        if layoutChanged {
            // Contacts outlive a layout swap. The surface and the document both stay alive,
            // and the pipeline keeps a geometry snapshot per contact, so a finger already
            // down still commits a key from the layout it landed on. Tearing the contacts
            // down here is what used to swallow the press of every finger resting on the
            // keyboard while another one hit `?123`.
            interactionController.suspendPresentation()
            rebuildKeys()
        }
        if layoutChanged || sizingChanged { geometryCache = nil }
        if layoutChanged || styleChanged {
            applyPresentation()
        } else {
            if edgeBlendChanged || backgroundChanged { applyBackdropPresentation() }
            var roles = Set<KeyRole>()
            if oldValue.shiftState != presentation.shiftState {
                roles.formUnion([.character, .shift, .capsLock, .vniModifier])
            }
            if oldValue.language != presentation.language { roles.insert(.space) }
            if oldValue.enterAction != presentation.enterAction { roles.insert(.enter) }
            applyPresentation(to: roles)
            if oldValue.showsKeyPreviews, !presentation.showsKeyPreviews {
                updatePreview(nil, sourceFrame: nil)
            }
        }
        if layoutChanged || sizingChanged {
            invalidateIntrinsicContentSize()
            setNeedsLayout()
        }
    }

    func rebuildKeys() {
#if DEBUG
        keyRebuildCount += 1
#endif
        // Reuses the controls the surface has: see `KeyboardKeyControlPool`.
        let assignment = keyPool.assign(presentation.layout.rows.flatMap(\.keys)) { spec in
            let control = KeyboardKeyControl(spec: spec)
            control.onEvent = { [weak self, weak control] event in
                self?.route(event, from: control)
            }
            return control
        }
        keyControls = assignment.byID
        keysHost.add(assignment.created)
    }

    func applyPresentation() {
#if DEBUG
        presentationApplyCount += 1
#endif
        applyBackdropPresentation()
        previewView.apply(theme: presentation.theme, traits: traitCollection)
        keysHost.apply(presentation: presentation)
        toolbarView.apply(
            spec: presentation.layout.toolbar,
            theme: presentation.theme,
            traits: traitCollection
        )
        // A layout that puts an emoji key in its rows does not want a second one in the
        // toolbar. Deriving this from the layout rather than the preset keeps the rule
        // true for any future layout that makes the same choice.
        toolbarView.updateEmojiKeyVisible(
            !presentation.layout.rows.contains { row in
                row.keys.contains { $0.role == .emoji }
            }
        )
        keyControls.values.forEach {
            $0.apply(presentation: presentation, traits: traitCollection)
        }
    }

    func applyBackdropPresentation() {
        backdropView.apply(
            theme: presentation.theme, traits: traitCollection, image: backgroundImage,
            blendsSystemEdge: presentation.blendsSystemEdge,
            pinsAppearance: presentation.pinsAppearance
        )
    }

    func applyPresentation(to roles: Set<KeyRole>) {
        guard !roles.isEmpty else { return }
        keyControls.values.lazy.filter { roles.contains($0.role) }.forEach {
            $0.apply(presentation: presentation, traits: traitCollection)
        }
    }

    func configureTouchOverlay() {
        touchOverlay.onBegin = { [weak self] token, hit, point in
            guard let self else { return }
            interactionController.beginTouch(
                token: token,
                key: hit.key,
                point: point,
                sourceFrame: hit.frame,
                containerBounds: keyboardBounds,
                presentation: presentation
            )
        }
        touchOverlay.onMove = { [weak self] token, hit, point in
            guard let self else { return }
            interactionController.moveTouch(
                token: token,
                key: hit?.key,
                point: point,
                sourceFrame: hit?.frame,
                presentation: presentation
            )
        }
        touchOverlay.onEnd = { [weak self] token in
            self?.interactionController.endTouch(token: token)
            self?.touchCoordinator.finishUIKitContact(token)
        }
        touchOverlay.onCancel = { [weak self] token in
            self?.interactionController.cancelTouch(token: token)
            self?.touchCoordinator.finishUIKitContact(token)
        }
    }

    func resolvedGeometry() -> ResolvedKeyboard {
        if let cache = geometryCache,
           cache.size == keyboardSize,
           cache.layout == presentation.layout,
           cache.sizing == layoutSizing {
            return cache.value
        }
        let value = KeyboardGeometry.resolve(
            layout: presentation.layout,
            size: keyboardSize,
            sizing: layoutSizing
        )
        geometryCache = (keyboardSize, presentation.layout, layoutSizing, value)
        return value
    }
}
#endif

import FunputShared
import SwiftUI

/// The key sound volume, 0 to 100% in steps of 5.
///
/// A drag plays a sample at each new step and saves once, on release. VoiceOver adjusts
/// without a drag, so a change outside one saves straight away.
struct KeySoundVolumeSlider: View {
    private static let sampleInterval: TimeInterval = 0.09

    let volume: KeySoundVolume
    let enabled: Bool
    let sample: (KeySoundVolume) -> Void
    let commit: (KeySoundVolume) -> Void
    @State private var draft: Double?
    @State private var isDragging = false
    @State private var lastSample: (volume: KeySoundVolume, time: Date)?

    private var shown: KeySoundVolume {
        draft.map(KeySoundVolume.of) ?? volume
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text("Âm lượng")
                    .font(.subheadline.weight(.semibold))
                Spacer()
                Text(Self.label(shown))
                    .font(.subheadline.monospacedDigit())
                    .foregroundStyle(.secondary)
            }
            .foregroundStyle(enabled ? .primary : .secondary)
            .accessibilityHidden(true)
            slider
                .tint(.accentColor)
                .disabled(!enabled)
                .accessibilityLabel("Âm lượng")
                .accessibilityValue(Self.label(shown))
                .accessibilityIdentifier("settings.sound.volume")
        }
    }

    /// iOS 26 draws a stepped slider in Liquid Glass with a dot at every step, as it does
    /// the keyboard height slider; earlier systems draw the plain one.
    private var slider: some View {
        Slider(
            value: value,
            in: 0...100,
            step: Double(KeySoundVolume.step),
            label: { Text("Âm lượng") },
            minimumValueLabel: { quiet },
            maximumValueLabel: { loud },
            onEditingChanged: editingChanged
        )
    }

    private var quiet: Image { Image(systemName: "speaker.fill") }
    private var loud: Image { Image(systemName: "speaker.wave.3.fill") }

    private var value: Binding<Double> {
        Binding(
            get: { draft ?? Double(volume.percent) },
            set: { newValue in
                let stepped = KeySoundVolume.of(newValue)
                if isDragging {
                    draft = newValue
                } else {
                    commit(stepped)
                }
                playSample(stepped)
            }
        )
    }

    /// On release the level the drag stopped on plays if the throttle skipped it, so the
    /// saved volume is always one the user heard.
    private func editingChanged(_ editing: Bool) {
        isDragging = editing
        guard !editing, let draft else { return }
        let stepped = KeySoundVolume.of(draft)
        if lastSample?.volume != stepped { sample(stepped) }
        lastSample = nil
        commit(stepped)
        self.draft = nil
    }

    /// One sample per new step, and never closer together than a fast typist's presses.
    private func playSample(_ stepped: KeySoundVolume) {
        let now = Date()
        if let lastSample, lastSample.volume == stepped
            || now.timeIntervalSince(lastSample.time) < Self.sampleInterval {
            return
        }
        lastSample = (stepped, now)
        sample(stepped)
    }

    static func label(_ volume: KeySoundVolume) -> String {
        "\(volume.percent)%"
    }
}

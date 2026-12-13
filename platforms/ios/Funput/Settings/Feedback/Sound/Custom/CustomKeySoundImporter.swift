import AVFoundation
import Foundation
import FunputShared

/// Copies a picked audio file into the App Group as the custom key sound.
///
/// Every file is decoded and written again as 16-bit PCM WAV. System sounds, which the
/// ringer path plays, only take WAV, AIFF or CAF, and the keyboard's quieter copies
/// scale PCM samples. Decoding is also the check that the file is audio at all, so
/// nothing is judged by its extension.
///
/// Opted out of the app's main-actor default: the work is file and decoder I/O.
nonisolated struct CustomKeySoundImporter: Sendable {
    enum Outcome: Equatable, Sendable {
        case imported(CustomKeySound)
        case rejected(CustomKeySoundRules.Rejection)
    }

    let directory: URL

    /// Blocks on file and decoder work, so callers run it off the main thread.
    func importSound(from source: URL) -> Outcome {
        let scoped = source.startAccessingSecurityScopedResource()
        defer { if scoped { source.stopAccessingSecurityScopedResource() } }
        // Refuse a large file before reading it, when its size is already known.
        if let size = Self.size(of: source), size > CustomKeySoundRules.maxBytes {
            return .rejected(.tooLarge)
        }
        // A cloud file may still be a placeholder; coordination downloads it first.
        var outcome = Outcome.rejected(.unreadable)
        var coordinationError: NSError?
        NSFileCoordinator().coordinate(readingItemAt: source, options: [], error: &coordinationError) { url in
            outcome = convert(url, displayName: source.lastPathComponent)
        }
        return outcome
    }

    /// Deletes every copy but the one in use, including a replaced file and the leftovers
    /// of an import that was cut short.
    func removeUnreferenced(keeping sound: CustomKeySound?) {
        let files = (try? FileManager.default.contentsOfDirectory(at: directory, includingPropertiesForKeys: nil)) ?? []
        for file in files where file.lastPathComponent != sound?.fileName {
            try? FileManager.default.removeItem(at: file)
        }
    }

    private func convert(_ url: URL, displayName: String) -> Outcome {
        let input = try? AVAudioFile(forReading: url)
        let duration = input.map { Double($0.length) / $0.fileFormat.sampleRate }
        if let rejection = CustomKeySoundRules.rejection(sizeBytes: Self.size(of: url), duration: duration) {
            return .rejected(rejection)
        }
        guard let input else { return .rejected(.notAudio) }
        let sound = CustomKeySound(fileName: "\(UUID().uuidString).wav", displayName: displayName)
        do {
            try Self.writeWAV(from: input, to: sound.url(in: directory))
            return .imported(sound)
        } catch {
            return .rejected(.notAudio)
        }
    }

    private static func size(of url: URL) -> Int? {
        try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize
    }

    /// Writes beside the target first, so a copy cut short never takes its name.
    private static func writeWAV(from input: AVAudioFile, to target: URL) throws {
        let format = input.processingFormat
        guard let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(input.length)) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        try input.read(into: buffer)
        // AVAudioFile picks the container from the extension, so `.wav` must stay last.
        let partial = target.deletingPathExtension().appendingPathExtension("partial.wav")
        try? FileManager.default.removeItem(at: partial)
        try write(buffer, to: partial)
        try FileManager.default.moveItem(at: partial, to: target)
    }

    /// The file is finished when `output` goes out of scope, before the caller moves it.
    private static func write(_ buffer: AVAudioPCMBuffer, to url: URL) throws {
        let settings: [String: Any] = [
            AVFormatIDKey: kAudioFormatLinearPCM,
            AVSampleRateKey: buffer.format.sampleRate,
            AVNumberOfChannelsKey: buffer.format.channelCount,
            AVLinearPCMBitDepthKey: 16,
            AVLinearPCMIsFloatKey: false,
            AVLinearPCMIsBigEndianKey: false,
        ]
        let output = try AVAudioFile(
            forWriting: url,
            settings: settings,
            commonFormat: buffer.format.commonFormat,
            interleaved: buffer.format.isInterleaved
        )
        try output.write(from: buffer)
    }
}

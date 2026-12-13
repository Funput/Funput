import AVFoundation
import Foundation
import FunputShared
import Testing
@testable import Funput

/// The import runs on real files: a test bundle has no App Group, so each test uses a
/// temporary directory for the copies.
struct CustomKeySoundImportTests {
    private let root = FileManager.default.temporaryDirectory
        .appendingPathComponent("CustomKeySoundImportTests-\(UUID().uuidString)", isDirectory: true)

    private var sounds: URL { root.appendingPathComponent("KeySounds", isDirectory: true) }

    init() throws {
        try FileManager.default.createDirectory(at: sounds, withIntermediateDirectories: true)
    }

    @Test("A short file is accepted and stored as PCM WAV under a new name", arguments: ["wav", "m4a"])
    func shortFileIsConverted(format: String) throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let source = try tone(seconds: 0.08, format: format)
        let outcome = CustomKeySoundImporter(directory: sounds).importSound(from: source)
        guard case .imported(let sound) = outcome else {
            Issue.record("Expected an import, got \(outcome)")
            return
        }
        #expect(sound.displayName == "tone.\(format)")
        #expect(sound.fileName.hasSuffix(".wav"))
        let copy = try AVAudioFile(forReading: sound.url(in: sounds))
        #expect(copy.fileFormat.settings[AVFormatIDKey] as? AudioFormatID == kAudioFormatLinearPCM)
        #expect(abs(Double(copy.length) / copy.fileFormat.sampleRate - 0.08) < 0.03)
    }

    @Test("A file longer than one second is refused and leaves nothing behind")
    func longFileIsRefused() throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let source = try tone(seconds: 3, format: "wav")
        #expect(CustomKeySoundImporter(directory: sounds).importSound(from: source) == .rejected(.tooLong))
        #expect(try FileManager.default.contentsOfDirectory(atPath: sounds.path).isEmpty)
    }

    @Test("A file that is not audio, or not there, says why")
    func unusableFiles() throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let text = root.appendingPathComponent("notes.mp3")
        try Data("not a sound".utf8).write(to: text)
        let importer = CustomKeySoundImporter(directory: sounds)
        #expect(importer.importSound(from: text) == .rejected(.notAudio))
        #expect(importer.importSound(from: root.appendingPathComponent("missing.wav")) == .rejected(.unreadable))
    }

    @Test("Only the sound in use survives a cleanup")
    func cleanupKeepsTheSoundInUse() throws {
        defer { try? FileManager.default.removeItem(at: root) }
        let importer = CustomKeySoundImporter(directory: sounds)
        guard case .imported(let first) = importer.importSound(from: try tone(seconds: 0.1, format: "wav")),
              case .imported(let second) = importer.importSound(from: try tone(seconds: 0.1, format: "wav"))
        else {
            Issue.record("Expected two imports")
            return
        }
        importer.removeUnreferenced(keeping: second)
        #expect(try FileManager.default.contentsOfDirectory(atPath: sounds.path) == [second.fileName])
        #expect(!FileManager.default.fileExists(atPath: first.url(in: sounds).path))
        importer.removeUnreferenced(keeping: nil)
        #expect(try FileManager.default.contentsOfDirectory(atPath: sounds.path).isEmpty)
    }

    /// A 440 Hz tone in the given container: `wav` is PCM, `m4a` is AAC.
    private func tone(seconds: Double, format: String) throws -> URL {
        let url = root.appendingPathComponent("tone.\(format)")
        try? FileManager.default.removeItem(at: url)
        let rate = 44_100.0
        let pcm = try #require(AVAudioFormat(standardFormatWithSampleRate: rate, channels: 1))
        let frames = AVAudioFrameCount(seconds * rate)
        let buffer = try #require(AVAudioPCMBuffer(pcmFormat: pcm, frameCapacity: frames))
        buffer.frameLength = frames
        let samples = try #require(buffer.floatChannelData?[0])
        for index in 0..<Int(frames) { samples[index] = 0.5 * sin(2 * .pi * 440 * Float(index) / Float(rate)) }
        let settings: [String: Any] = format == "m4a"
            ? [AVFormatIDKey: kAudioFormatMPEG4AAC, AVSampleRateKey: rate, AVNumberOfChannelsKey: 1]
            : pcm.settings
        try writeFile(buffer, settings: settings, to: url)
        return url
    }

    private func writeFile(_ buffer: AVAudioPCMBuffer, settings: [String: Any], to url: URL) throws {
        let file = try AVAudioFile(forWriting: url, settings: settings)
        try file.write(from: buffer)
    }
}

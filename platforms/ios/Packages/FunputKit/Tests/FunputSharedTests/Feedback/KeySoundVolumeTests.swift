import Foundation
import FunputShared
import Testing

struct KeySoundVolumeTests {
    @Test("Values clamp to 0...100 and round to the slider's step", arguments: [
        (-20.0, 0), (0.0, 0), (2.4, 0), (2.6, 5), (43.0, 45), (71.0, 70), (100.0, 100), (140.0, 100),
    ])
    func stepping(input: Double, percent: Int) {
        #expect(KeySoundVolume.of(input).percent == percent)
    }

    @Test("Gain rises with every step, stays within the system volume, and is zero only at 0%")
    func gainCurve() {
        let gains = stride(from: 0, through: 100, by: KeySoundVolume.step).map { KeySoundVolume.of($0).gain }
        #expect(gains == gains.sorted())
        #expect(Set(gains).count == gains.count)
        #expect(gains.first == 0)
        #expect(gains.last == 1)
        #expect(KeySoundVolume.silent.isSilent)
        #expect(!KeySoundVolume.of(5).isSilent)
    }

    @Test("The three earlier levels keep their loudness", arguments: [
        ("soft", 60, Float(0.35)), ("medium", 80, Float(0.65)), ("loud", 100, Float(1)),
    ])
    func legacyLevels(level: String, percent: Int, oldGain: Float) throws {
        let decoded = try JSONDecoder().decode(KeySoundVolume.self, from: Data("\"\(level)\"".utf8))
        #expect(decoded.percent == percent)
        #expect(abs(decoded.gain - oldGain) < 0.02)
    }

    @Test("A percentage survives a round-trip as a plain number")
    func roundTrip() throws {
        let data = try JSONEncoder().encode(KeySoundVolume.of(45))
        #expect(String(decoding: data, as: UTF8.self) == "45")
        #expect(try JSONDecoder().decode(KeySoundVolume.self, from: data) == .of(45))
    }

    @Test("A stored number off the step snaps to it")
    func offStepNumber() throws {
        #expect(try JSONDecoder().decode(KeySoundVolume.self, from: Data("73".utf8)) == .of(75))
    }
}

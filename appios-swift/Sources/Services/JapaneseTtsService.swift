import AVFoundation
import Foundation

/// Offline Japanese speech synthesizer using Apple's built-in `AVSpeechSynthesizer` (`ja-JP`).
@MainActor
final class JapaneseTtsService: NSObject, ObservableObject {
    @Published private(set) var isSpeaking: Bool = false

    private let synthesizer = AVSpeechSynthesizer()
    private var audioSessionConfigured = false
    private var activeUtterance: AVSpeechUtterance?

    override init() {
        super.init()
        synthesizer.delegate = self
    }

    func speak(_ text: String, slow: Bool = false, rateMultiplier: Double = 1.0) {
        let trimmed = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }

        configureAudioSessionIfNeeded()
        if synthesizer.isSpeaking {
            synthesizer.stopSpeaking(at: .immediate)
        }

        let baseRate: Float = slow ? 0.32 : 0.48
        let clampedMultiplier = Float(min(max(rateMultiplier, 0.5), 1.5))
        let finalRate = min(max(baseRate * clampedMultiplier, AVSpeechUtteranceMinimumSpeechRate), AVSpeechUtteranceMaximumSpeechRate)

        let utterance = AVSpeechUtterance(string: trimmed)
        utterance.voice = preferredJapaneseVoice()
        utterance.rate = finalRate
        utterance.pitchMultiplier = 1.0
        utterance.preUtteranceDelay = 0.0
        utterance.postUtteranceDelay = 0.05

        activeUtterance = utterance
        isSpeaking = true
        synthesizer.speak(utterance)
    }

    func stop() {
        activeUtterance = nil
        if synthesizer.isSpeaking {
            synthesizer.stopSpeaking(at: .immediate)
        }
        isSpeaking = false
        deactivateAudioSession()
    }

    private func preferredJapaneseVoice() -> AVSpeechSynthesisVoice? {
        let voices = AVSpeechSynthesisVoice.speechVoices().filter {
            $0.language.lowercased().hasPrefix("ja")
        }
        if let enhanced = voices.first(where: { $0.quality == .enhanced }) {
            return enhanced
        }
        return voices.first ?? AVSpeechSynthesisVoice(language: "ja-JP")
    }

    private func configureAudioSessionIfNeeded() {
        do {
            let session = AVAudioSession.sharedInstance()
            if !audioSessionConfigured {
                try session.setCategory(.playback, mode: .spokenAudio, options: [.duckOthers])
                audioSessionConfigured = true
            }
            try session.setActive(true, options: [])
        } catch {
            // Best-effort audio session configuration; AVSpeechSynthesizer still speaks cleanly.
        }
    }

    private func deactivateAudioSession() {
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
}

extension JapaneseTtsService: AVSpeechSynthesizerDelegate {
    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didFinish utterance: AVSpeechUtterance) {
        Task { @MainActor in
            guard self.activeUtterance === utterance else { return }
            self.activeUtterance = nil
            self.isSpeaking = false
            if !synthesizer.isSpeaking {
                self.deactivateAudioSession()
            }
        }
    }

    nonisolated func speechSynthesizer(_ synthesizer: AVSpeechSynthesizer, didCancel utterance: AVSpeechUtterance) {
        Task { @MainActor in
            guard self.activeUtterance === utterance else { return }
            self.activeUtterance = nil
            self.isSpeaking = false
            if !synthesizer.isSpeaking {
                self.deactivateAudioSession()
            }
        }
    }
}

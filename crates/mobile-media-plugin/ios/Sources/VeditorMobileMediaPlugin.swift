import AVFoundation
import ffmpegkit
import SwiftRs
import Tauri

class ExecuteArgs: Decodable {
    var arguments: [String] = []
}

class SynthesizeSpeechArgs: Decodable {
    var text: String
    var outputPath: String
    var voice: String?
}

class VeditorMobileMediaPlugin: Plugin {
    @objc public func executeFfmpeg(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(ExecuteArgs.self)
        FFmpegKit.executeWithArgumentsAsync(args.arguments) { session in
            invoke.resolve([
                "returnCode": session?.getReturnCode()?.getValue() ?? -1,
                "output": session?.getOutput() ?? ""
            ])
        }
    }

    @objc public func executeFfprobe(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(ExecuteArgs.self)
        FFprobeKit.executeWithArgumentsAsync(args.arguments) { session in
            invoke.resolve([
                "returnCode": session?.getReturnCode()?.getValue() ?? -1,
                "output": session?.getOutput() ?? ""
            ])
        }
    }

    @objc public func cancel(_ invoke: Invoke) throws {
        FFmpegKit.cancel()
        invoke.resolve([:])
    }

    @objc public func listTtsVoices(_ invoke: Invoke) throws {
        let voices = AVSpeechSynthesisVoice.speechVoices().map {
            ["id": $0.identifier, "name": "\($0.name) (\($0.language))"]
        }
        invoke.resolve(["voices": voices])
    }

    @objc public func synthesizeSpeech(_ invoke: Invoke) throws {
        let args = try invoke.parseArgs(SynthesizeSpeechArgs.self)
        guard !args.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            invoke.reject("Speech text cannot be empty")
            return
        }
        let output = URL(fileURLWithPath: args.outputPath)
        do {
            try FileManager.default.createDirectory(
                at: output.deletingLastPathComponent(),
                withIntermediateDirectories: true
            )
        } catch {
            invoke.reject("Unable to create speech output directory: \(error.localizedDescription)")
            return
        }

        let utterance = AVSpeechUtterance(string: args.text)
        if let voice = args.voice {
            guard let selected = AVSpeechSynthesisVoice.speechVoices().first(where: {
                $0.identifier == voice
            }) else {
                invoke.reject("Selected text-to-speech voice is unavailable")
                return
            }
            utterance.voice = selected
        }
        let synthesizer = AVSpeechSynthesizer()
        var audioFile: AVAudioFile?
        let completionLock = NSLock()
        var completed = false
        func finish(error: String? = nil) {
            completionLock.lock()
            guard !completed else {
                completionLock.unlock()
                return
            }
            completed = true
            completionLock.unlock()
            if let error {
                invoke.reject(error)
            } else {
                invoke.resolve(["path": output.path])
            }
        }
        synthesizer.write(utterance) { buffer in
            guard let pcmBuffer = buffer as? AVAudioPCMBuffer else {
                finish(error: "iOS text-to-speech returned an unsupported audio buffer")
                synthesizer.stopSpeaking(at: .immediate)
                return
            }
            if pcmBuffer.frameLength == 0 {
                audioFile = nil
                guard
                    let attributes = try? FileManager.default.attributesOfItem(atPath: output.path),
                    let fileSize = attributes[.size] as? NSNumber,
                    fileSize.intValue > 44
                else {
                    finish(error: "Text-to-speech produced no audio")
                    return
                }
                finish()
                return
            }
            do {
                if audioFile == nil {
                    audioFile = try AVAudioFile(
                        forWriting: output,
                        settings: pcmBuffer.format.settings
                    )
                }
                try audioFile?.write(from: pcmBuffer)
            } catch {
                finish(error: "Unable to write synthesized speech: \(error.localizedDescription)")
                synthesizer.stopSpeaking(at: .immediate)
            }
        }
    }
}

@_cdecl("init_plugin_veditor_mobile_media")
func initPlugin() -> Plugin {
    VeditorMobileMediaPlugin()
}

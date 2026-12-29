// Streams the microphone to stdout as 16 kHz mono 16-bit PCM. Nothing is written to disk.
// `mic` uses Apple's voice processing (echo and noise removal); `mic --raw` does not. `mic --file x.wav` converts a file, for tests.
// Adapted from Jason's freefall-listener/mic.swift.
import AVFoundation
import Foundation

setvbuf(stdout, nil, _IONBF, 0)
signal(SIGPIPE, SIG_DFL)
func fail(_ s: String, _ code: Int32) -> Never { FileHandle.standardError.write((s + "\n").data(using: .utf8)!); exit(code) }
let outFormat = AVAudioFormat(commonFormat: .pcmFormatInt16, sampleRate: 16000, channels: 1, interleaved: true)!
func emit(_ buf: AVAudioPCMBuffer, _ conv: AVAudioConverter) {
    let cap = AVAudioFrameCount(Double(buf.frameLength) * 16000 / buf.format.sampleRate) + 64
    guard let out = AVAudioPCMBuffer(pcmFormat: outFormat, frameCapacity: cap) else { return }
    var used = false; var err: NSError?
    conv.convert(to: out, error: &err) { _, status in
        if used { status.pointee = .noDataNow; return nil }
        used = true; status.pointee = .haveData; return buf
    }
    if err == nil, out.frameLength > 0 { fwrite(out.int16ChannelData![0], 2, Int(out.frameLength), stdout) }
}
let args = CommandLine.arguments
if args.count == 3, args[1] == "--file" {
    guard let f = try? AVAudioFile(forReading: URL(fileURLWithPath: args[2])), let conv = AVAudioConverter(from: f.processingFormat, to: outFormat) else { fail("cannot read file", 4) }
    while f.framePosition < f.length { let b = AVAudioPCMBuffer(pcmFormat: f.processingFormat, frameCapacity: 1024)!; do { try f.read(into: b) } catch { break }; if b.frameLength == 0 { break }; emit(b, conv) }
    exit(0)
}
let sem = DispatchSemaphore(value: 0); var allowed = false
AVCaptureDevice.requestAccess(for: .audio) { ok in allowed = ok; sem.signal() }
sem.wait()
if !allowed { fail("microphone access denied: allow it in System Settings > Privacy & Security > Microphone", 2) }
let engine = AVAudioEngine(); let input = engine.inputNode
if !args.contains("--raw") {
    do { try input.setVoiceProcessingEnabled(true) } catch { fail("voice processing unavailable: \(error.localizedDescription)", 5) }
    // keep the game's sound at its normal volume
    input.voiceProcessingOtherAudioDuckingConfiguration = .init(enableAdvancedDucking: false, duckingLevel: .min)
}
let format = input.outputFormat(forBus: 0)
// voice processing reports several channels; the first is the cleaned voice
guard format.sampleRate > 0, format.channelCount > 0, let mono = AVAudioFormat(commonFormat: .pcmFormatFloat32, sampleRate: format.sampleRate, channels: 1, interleaved: false), let conv = AVAudioConverter(from: mono, to: outFormat) else { fail("no microphone found", 4) }
FileHandle.standardError.write("mic: \(Int(format.sampleRate)) Hz, \(format.channelCount) ch, voice processing \(input.isVoiceProcessingEnabled)\n".data(using: .utf8)!)
input.installTap(onBus: 0, bufferSize: 1024, format: format) { buf, _ in
    guard let one = AVAudioPCMBuffer(pcmFormat: mono, frameCapacity: buf.frameLength), let src = buf.floatChannelData else { return }
    one.frameLength = buf.frameLength; memcpy(one.floatChannelData![0], src[0], Int(buf.frameLength) * 4); emit(one, conv)
}
NotificationCenter.default.addObserver(forName: .AVAudioEngineConfigurationChange, object: engine, queue: nil) { _ in exit(3) }
do { try engine.start() } catch { fail("microphone did not start: \(error.localizedDescription)", 4) }
RunLoop.main.run()

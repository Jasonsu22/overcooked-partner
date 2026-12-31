// Overcooked Partner: starts the chef and the voice for the mod, and ends them when the game ends.
// It is an app of its own because macOS asks for the microphone per app, and the game has no text for that question.
// Everything it needs lies next to it in the game folder. partner.json holds the settings the mod writes.
import AVFoundation
import Foundation

let root = Bundle.main.bundleURL.deletingLastPathComponent()
let home = FileManager.default.homeDirectoryForCurrentUser
let log = root.appendingPathComponent("partner.log")
FileManager.default.createFile(atPath: log.path, contents: nil)
let out = try? FileHandle(forWritingTo: log)
func say(_ s: String) { out?.write((s + "\n").data(using: .utf8)!) }
let settings = ((try? Data(contentsOf: root.appendingPathComponent("partner.json"))).flatMap { try? JSONSerialization.jsonObject(with: $0) } as? [String: Any]) ?? [:]
func on(_ k: String, _ normal: Bool) -> Bool { settings[k] as? Bool ?? normal }
func exists(_ u: URL) -> Bool { FileManager.default.fileExists(atPath: u.path) }

/// Is something listening on this port of this Mac?
func open(_ port: UInt16) -> Bool {
    let s = socket(AF_INET, SOCK_STREAM, 0); defer { close(s) }
    var a = sockaddr_in(); a.sin_family = sa_family_t(AF_INET); a.sin_port = port.bigEndian; a.sin_addr.s_addr = inet_addr("127.0.0.1")
    return withUnsafePointer(to: &a) { $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { connect(s, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) } } == 0
}
func start(_ exe: URL, _ args: [String], in dir: URL, _ more: [String: String]) -> Process? {
    let p = Process(); p.executableURL = exe; p.arguments = args; p.currentDirectoryURL = dir
    p.environment = ProcessInfo.processInfo.environment.merging(more) { $1 }
    p.standardOutput = out; p.standardError = out; p.standardInput = FileHandle.nullDevice
    do { try p.run(); say("started \(exe.lastPathComponent) \(args.joined(separator: " "))"); return p } catch { say("could not start \(exe.path): \(error.localizedDescription)"); return nil }
}
var children: [Process] = []
var keep: [DispatchSourceSignal] = []
func finish() -> Never { for p in children where p.isRunning { p.terminate() }; Thread.sleep(forTimeInterval: 1.5); for p in children where p.isRunning { kill(p.processIdentifier, SIGKILL) }; say("ended"); exit(0) }
for s in [SIGTERM, SIGINT] { signal(s, SIG_IGN); let d = DispatchSource.makeSignalSource(signal: s, queue: .main); d.setEventHandler { finish() }; d.resume(); keep.append(d) }

// the chef
if open(48921) { say("a chef is already running") } else {
    var env = ["CHEF_HOME": root.path]; let brain = settings["brain"] as? String ?? "builtin"; if brain != "rules" { env["CHEF_LLM"] = "1"; env["CHEF_MODEL"] = brain }
    if let p = start(root.appendingPathComponent("agent/target/release/chef-agent"), ["remote"], in: root, env) { children.append(p) }
}
// the voice
let voice = [root.appendingPathComponent("voice-app"), home.appendingPathComponent("Games/py-xiaozhi")].first { exists($0.appendingPathComponent("main.py")) }
var speaker: Process?
func startVoice() {
    guard on("voice", true), let v = voice, !open(48922) else { say("no voice this time"); return }
    let data = v.deletingLastPathComponent() == root ? root.appendingPathComponent("voice-data") : home.appendingPathComponent("Games/py-xiaozhi-data"); try? FileManager.default.createDirectory(at: root.appendingPathComponent("dash"), withIntermediateDirectories: true); let file = data.appendingPathComponent("config/config.json")
    if !exists(file) { // first time here: no global hotkeys, no control over apps, no camera, no screenshots
        try? FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        let off = ["self.application.kill", "self.application.launch", "self.application.list_running", "self.application.scan_installed", "take_photo", "take_screenshot", "get_weather", "get_forecast"]
        try? JSONSerialization.data(withJSONObject: ["SHORTCUTS": ["ENABLED": false], "MCP_TOOLS": ["DISABLED": off]], options: .prettyPrinted).write(to: file); say("wrote first voice settings")
    }
    speaker = start(v.appendingPathComponent(".venv/bin/python"), ["main.py", "--mode", "game"], in: v, ["XIAOZHI_DATA_DIR": data.path, "XIAOZHI_GAME": "1", "XIAOZHI_TALK": on("listen", true) ? "1" : "0", "PARTNER_FILE": root.appendingPathComponent("partner.json").path, "XIAOZHI_DEGRADED_AUDIO": "1", "KITCHEN_TRACE": root.appendingPathComponent("dash/voice.jsonl").path])
    if let p = speaker { children.append(p) }
}
if on("voice", true) && voice != nil && !open(48922) { AVCaptureDevice.requestAccess(for: .audio) { ok in say(ok ? "microphone allowed" : "microphone not allowed"); DispatchQueue.main.async { startVoice() } } } else { startVoice() }

// the end: the game is gone, or both programs are
var gone = 0
let watch = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { _ in
    let now = ((try? Data(contentsOf: root.appendingPathComponent("partner.json"))).flatMap { try? JSONSerialization.jsonObject(with: $0) } as? [String: Any]) ?? [:]
    if now["active"] as? Bool == false { say("switched off in the game"); finish() }
    gone = open(48920) ? 0 : gone + 1; if gone >= 5 { say("the game is closed"); finish() }
    if let p = speaker, !p.isRunning { say("the voice has ended"); finish() }
    if !children.isEmpty && children.allSatisfy({ !$0.isRunning }) { finish() }
}
RunLoop.main.run()

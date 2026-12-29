// How the cooking partner works. Everything on screen is drawn here, except the clip of the real game.
//   ./video still SECONDS OUT.png     ./video render OUT.mov [FROM TO]
import AppKit
import AVFoundation
import SceneKit

let W = 1920.0, H = 1080.0, FPS = 30.0
let here = URL(fileURLWithPath: CommandLine.arguments[0]).deletingLastPathComponent()
let round = try! JSONDecoder().decode(Round.self, from: Data(contentsOf: here.appendingPathComponent("round.json")))
let clipURL = URL(fileURLWithPath: ProcessInfo.processInfo.environment["CLIP"] ?? NSHomeDirectory() + "/Desktop/Overcooked round 2026-12-29 (from 3-53).mov")
let kitchen = Kitchen(round)
let gpu = SCNRenderer(device: MTLCreateSystemDefaultDevice(), options: nil); gpu.scene = kitchen.scene; gpu.pointOfView = kitchen.camera

// ---- timeline
func spoken(_ k: String) -> Double { (try? AVAudioFile(forReading: here.appendingPathComponent("voice/ryan/\(k).wav"))).map { Double($0.length) / $0.fileFormat.sampleRate } ?? 5.5 }
let lengths = (1...6).map { max(5.5, spoken("s\($0)") + 0.75) }, starts = lengths.indices.map { lengths[..<$0].reduce(0, +) }, stepsLong = lengths.reduce(0, +)
let title = 0.0..<max(5.5, spoken("title") + 0.9), clip = (title.upperBound - 0.5)..<(title.upperBound + 15.1), system = (clip.upperBound - 0.5)..<(clip.upperBound + 0.7 + stepsLong), replay = (system.upperBound - 0.5)..<(system.upperBound + 20.3), end = (replay.upperBound - 0.5)..<(replay.upperBound + spoken("end") + 1.6)
let total = end.upperBound, clipFrom = 58.4
/// When each line of the narration starts.
let voice: [(String, Double)] = [("title", 0.4)] + (0..<6).map { ("s\($0 + 1)", system.lowerBound + 0.95 + starts[$0]) } + [("replay", replay.lowerBound + 1.0), ("end", end.lowerBound + 0.7)]
func ease(_ x: Double) -> Double { let u = max(0, min(1, x)); return u * u * (3 - 2 * u) }
func out(_ x: Double) -> Double { 1 - pow(1 - max(0, min(1, x)), 3) }
func mix(_ a: Double, _ b: Double, _ u: Double) -> Double { a + (b - a) * u }

// ---- drawing helpers (origin top left)
var ctx: CGContext!
func font(_ size: Double, _ w: NSFont.Weight = .bold) -> NSFont {
    let name = w == .heavy ? "AvenirNext-Heavy" : w == .bold ? "AvenirNext-Bold" : w == .medium ? "AvenirNext-Medium" : "AvenirNext-DemiBold"
    let f = NSFont(name: name, size: size)!; let cn = NSFontDescriptor(name: w == .medium ? "PingFangSC-Regular" : "PingFangSC-Semibold", size: size); return NSFont(descriptor: f.fontDescriptor.addingAttributes([.cascadeList: [cn]]), size: size) ?? f
}
enum Side { case left, center, right }
@discardableResult func text(_ s: String, _ x: Double, _ y: Double, _ size: Double, _ c: NSColor, _ w: NSFont.Weight = .bold, _ side: Side = .left, width: Double? = nil, alpha: Double = 1) -> CGSize {
    let p = NSMutableParagraphStyle(); p.alignment = side == .left ? .left : side == .center ? .center : .right; p.lineHeightMultiple = 1.02
    let a = NSAttributedString(string: s, attributes: [.font: font(size, w), .foregroundColor: c.withAlphaComponent(c.alphaComponent * alpha), .paragraphStyle: p])
    let b = a.boundingRect(with: CGSize(width: width ?? 4000, height: 2000), options: [.usesLineFragmentOrigin, .usesFontLeading]).size
    let w0 = width ?? ceil(b.width) + 2; let x0 = side == .left ? x : side == .center ? x - w0 / 2 : x - w0
    a.draw(with: CGRect(x: x0, y: y, width: w0, height: ceil(b.height) + 4), options: [.usesLineFragmentOrigin, .usesFontLeading]); return b
}
func rect(_ r: CGRect, _ radius: Double, fill: NSColor? = nil, stroke: NSColor? = nil, line: Double = 2) { let p = NSBezierPath(roundedRect: r, xRadius: radius, yRadius: radius); if let fill { fill.setFill(); p.fill() }; if let stroke { stroke.setStroke(); p.lineWidth = line; p.stroke() } }
func dot(_ x: Double, _ y: Double, _ r: Double, _ c: NSColor) { c.setFill(); NSBezierPath(ovalIn: CGRect(x: x - r, y: y - r, width: 2 * r, height: 2 * r)).fill() }
func wash(_ y0: Double, _ y1: Double, _ a0: Double, _ a1: Double) { NSGradient(starting: C.deep.withAlphaComponent(a0), ending: C.deep.withAlphaComponent(a1))!.draw(from: CGPoint(x: 0, y: y0), to: CGPoint(x: 0, y: y1), options: []) }
func scene3D(_ w: Double = W, _ h: Double = H) -> NSImage { gpu.snapshot(atTime: 0, with: CGSize(width: w, height: h), antialiasingMode: .multisampling4X) }
/// Blender's frame of this moment if there is one, else our own.
let frames = ProcessInfo.processInfo.environment["FRAMES"].map { URL(fileURLWithPath: $0) }
func picture(_ part: String, _ t: Double) -> NSImage { if let f = frames, let i = NSImage(contentsOf: f.appendingPathComponent(String(format: "%@/%04d.jpg", part, Int((t * FPS).rounded())))) { return i }; return scene3D() }
func place(_ i: NSImage, _ r: CGRect) { i.draw(in: r, from: .zero, operation: .sourceOver, fraction: 1, respectFlipped: true, hints: [.interpolation: NSImageInterpolation.high.rawValue]) }
func project(_ p: SCNVector3) -> CGPoint { // same camera as the picture, without asking the renderer
    let c = kitchen.camera.convertPosition(p, from: nil); let f = 1 / tan(Double(kitchen.camera.camera!.fieldOfView) * .pi / 360); return CGPoint(x: W / 2 + Double(c.x) / -Double(c.z) * f * H / 2, y: H / 2 - Double(c.y) / -Double(c.z) * f * H / 2)
}

// ---- 1: title
func viewTitle(_ t: Double) -> Double { let u = ease(t / 6.2); kitchen.look(from: SCNVector3(mix(6.5, 9.0, u), mix(8.5, 10.5, u), mix(10.5, 11.5, u)), to: SCNVector3(mix(9.4, 9.0, u), 0.6, -5.2), fov: 36); return t + 0.3 }
func drawTitle(_ t: Double) {
    kitchen.pose(viewTitle(t)); place(picture("title", t), CGRect(x: 0, y: 0, width: W, height: H))
    NSGradient(colors: [C.deep.withAlphaComponent(0.94), C.deep.withAlphaComponent(0.72), C.deep.withAlphaComponent(0)], atLocations: [0, 0.38, 0.72], colorSpace: .sRGB)!.draw(in: CGRect(x: 0, y: 0, width: W, height: H), angle: 0)
    let a = out((t - 0.3) / 0.8), b = out((t - 0.8) / 0.8)
    text("A kitchen partner\nyou can talk to", 110, 300 + 30 * (1 - a), 104, C.rice, .heavy, alpha: a)
    text("How he sees, decides, cooks and answers\nin Overcooked! 2", 124, 628 + 24 * (1 - b), 40, C.gold, .semibold, alpha: b)
}
// ---- 2: the real game
struct Line { let from: Double, to: Double, me: Bool, cn: String, en: String }
let lines = [Line(from: 58.9, to: 61.1, me: true, cn: "没事没事，我已经帮你救到了。", en: "Don't worry, I already saved the pot for you."), Line(from: 61.2, to: 63.2, me: false, cn: "漂亮！", en: "Beautiful!"),
             Line(from: 64.4, to: 66.8, me: true, cn: "我来上菜，我要上菜。", en: "I'll serve. Let me serve."), Line(from: 67.0, to: 69.2, me: false, cn: "行，上菜归你！", en: "All right, serving is yours!"), Line(from: 69.3, to: 71.0, me: false, cn: "我这边继续切鱼备料，", en: "I'll keep chopping fish."), Line(from: 71.1, to: 73.4, me: false, cn: "缺什么喊我。", en: "Shout if you need anything.")]
func drawClip(_ t: Double, _ frame: CGImage?) {
    if let frame { place(NSImage(cgImage: frame, size: CGSize(width: W, height: H)), CGRect(x: 0, y: 0, width: W, height: H)) } else { C.deep.setFill(); CGRect(x: 0, y: 0, width: W, height: H).fill() }
    let a = out((t - 0.7) / 0.5) * (1 - ease((t - 14.6) / 0.6))
    rect(CGRect(x: W - 640, y: 40, width: 600, height: 118), 18, fill: C.deep.withAlphaComponent(0.86 * a)); text("The real game", W - 610, 54, 36, C.rice, .heavy, alpha: a); dot(W - 598, 126, 9, C.blue.withAlphaComponent(a)); text("the player", W - 578, 108, 26, C.rice, .semibold, alpha: a); dot(W - 398, 126, 9, C.red.withAlphaComponent(a)); text("his computer partner", W - 378, 108, 26, C.rice, .semibold, alpha: a)
    let s = clipFrom + t; if let l = lines.first(where: { $0.from <= s && s < $0.to }) {
        let k = out((s - l.from) / 0.2) * (1 - ease((s - l.to + 0.15) / 0.15)); let color = l.me ? C.blue : C.red; let r = CGRect(x: W / 2 - 480, y: 862, width: 960, height: 160)
        rect(r, 22, fill: C.deep.withAlphaComponent(0.9 * k)); let tag = l.me ? "Player" : "小智"; rect(CGRect(x: r.minX + 28, y: r.minY + 28, width: 128, height: 46), 23, fill: color.withAlphaComponent(k)); text(tag, r.minX + 92, r.minY + 33, 27, .white, .bold, .center, alpha: k)
        text(l.cn, r.minX + 180, r.minY + 22, 40, C.rice, .bold, alpha: k); text(l.en, r.minX + 182, r.minY + 88, 32, C.gold, .semibold, alpha: k) }
}
// ---- 3: how it works
struct Box { let r: CGRect, name: String, sub: String, c: NSColor }
let you = Box(r: CGRect(x: 90, y: 92, width: 330, height: 170), name: "You", sub: "talk and play chef 1", c: C.blue), zhi = Box(r: CGRect(x: 1310, y: 92, width: 500, height: 170), name: "小智", sub: "listens and talks, online", c: C.gold)
let game = Box(r: CGRect(x: 90, y: 446, width: 470, height: 300), name: "The game", sub: "", c: C.leaf), rules = Box(r: CGRect(x: 690, y: 446, width: 400, height: 300), name: "Rules", sub: "what is possible", c: C.red)
let qwen = Box(r: CGRect(x: 1180, y: 446, width: 290, height: 300), name: "Qwen", sub: "which is best", c: rgb(0xB58BF0)), hand = Box(r: CGRect(x: 1560, y: 446, width: 250, height: 300), name: "Hands", sub: "walk and press", c: C.fish)
struct Step { let head: String, body: String, on: Set<String> }
let steps = [Step(head: "The game itself tells him what is going on", body: "A small mod reads every chef, pot, plate and order about 30 times a second. He never needs to look at the screen.", on: ["game", "rules"]),
             Step(head: "Rules list the moves that make sense", body: "Chop, cook, plate up, serve, wash. A fire or a pot about to burn always comes first.", on: ["rules"]),
             Step(head: "Qwen chooses between the close ones", body: "It is a small language model on the Mac. While he does one move, it already thinks about the next.", on: ["rules", "qwen"]),
             Step(head: "He walks there and presses the button", body: "Then he looks at the kitchen again. Nothing is planned far ahead, so he can react to whatever you do.", on: ["hand", "game"]),
             Step(head: "Your words take two paths at once", body: "Straight to the chef, who starts about 0.4 seconds after understanding you. And to 小智, who answers out loud.", on: ["you", "zhi", "rules"]),
             Step(head: "小智 talks as if he were the one cooking", body: "He is told what the chef is doing, so he can cheer, warn you, joke, and ask you for a hand.", on: ["zhi", "rules", "you"])]
struct Wire { let a: CGPoint, b: CGPoint, c1: CGPoint, c2: CGPoint
    func at(_ u: Double) -> CGPoint { let v = 1 - u; func f(_ p: CGFloat, _ q: CGFloat, _ r: CGFloat, _ s: CGFloat) -> Double { v * v * v * p + 3 * v * v * u * q + 3 * v * u * u * r + u * u * u * s }; return CGPoint(x: f(a.x, c1.x, c2.x, b.x), y: f(a.y, c1.y, c2.y, b.y)) }
    func draw(_ c: NSColor, _ w: Double) { let p = NSBezierPath(); p.move(to: a); p.curve(to: b, controlPoint1: c1, controlPoint2: c2); p.lineWidth = w; p.lineCapStyle = .round; c.setStroke(); p.stroke() } }
func straight(_ x0: Double, _ y0: Double, _ x1: Double, _ y1: Double) -> Wire { Wire(a: CGPoint(x: x0, y: y0), b: CGPoint(x: x1, y: y1), c1: CGPoint(x: mix(x0, x1, 0.33), y: mix(y0, y1, 0.33)), c2: CGPoint(x: mix(x0, x1, 0.67), y: mix(y0, y1, 0.67))) }
let wires: [String: Wire] = ["state": straight(560, 596, 690, 596), "moves": straight(1090, 596, 1180, 596), "pick": straight(1470, 596, 1560, 596),
    "keys": Wire(a: CGPoint(x: 1685, y: 746), b: CGPoint(x: 325, y: 746), c1: CGPoint(x: 1685, y: 850), c2: CGPoint(x: 325, y: 850)), "voice": straight(420, 152, 1310, 152), "reply": straight(1310, 208, 420, 208),
    "order": Wire(a: CGPoint(x: 330, y: 262), b: CGPoint(x: 800, y: 446), c1: CGPoint(x: 330, y: 372), c2: CGPoint(x: 800, y: 330)), "news": Wire(a: CGPoint(x: 980, y: 446), b: CGPoint(x: 1480, y: 262), c1: CGPoint(x: 980, y: 340), c2: CGPoint(x: 1480, y: 370))]
let traffic: [[(String, NSColor)]] = [[("state", C.leaf)], [("state", C.leaf)], [("moves", C.red), ("pick", rgb(0xB58BF0))], [("pick", rgb(0xB58BF0)), ("keys", C.fish)], [("voice", C.blue), ("order", C.blue), ("reply", C.gold)], [("news", C.red), ("reply", C.gold)]]
let options = [("Serve the finished sushi", 100), ("Put rice on the stove", 77), ("Chop the next fish", 74), ("Get a clean plate", 55)]
func drawSystem(_ t: Double) {
    C.ink.setFill(); CGRect(x: 0, y: 0, width: W, height: H).fill()
    let i = starts.lastIndex { $0 <= t - 0.8 } ?? 0, s = max(0, t - 0.8 - starts[i]), each = lengths[i], intro = out((t - 0.1) / 0.9), step = steps[i]
    let mac = CGRect(x: 50, y: 392, width: 1820, height: 460); rect(mac, 34, fill: rgb(0x143945, intro), stroke: rgb(0x2B5A68, intro), line: 2); text("On the Mac", 84, 404 - 2, 24, C.mist, .semibold, alpha: intro)
    // wires, then what travels on them
    for (n, w) in wires { let on = traffic[i].contains { $0.0 == n }; w.draw((on ? traffic[i].first { $0.0 == n }!.1 : rgb(0x3B6A78)).withAlphaComponent(intro * (on ? 0.95 : 0.8)), on ? 6 : 3) }
    for (k, f) in traffic[i].enumerated() { let w = wires[f.0]!; let long = ["keys", "voice", "reply", "order", "news"].contains(f.0); let n = long ? 3 : 2; for j in 0..<n { let u = (s * (long ? 0.42 : 0.75) + Double(j) / Double(n) + Double(k) * 0.13).truncatingRemainder(dividingBy: 1); let p = w.at(u); let a = min(1, min(u, 1 - u) * 8) * intro; dot(p.x, p.y, 19, f.1.withAlphaComponent(0.25 * a)); dot(p.x, p.y, 10, C.rice.withAlphaComponent(a)) } }
    for (key, b) in [("you", you), ("zhi", zhi), ("game", game), ("rules", rules), ("qwen", qwen), ("hand", hand)] {
        let on = step.on.contains(key), k = on ? ease(s / 0.35) : 0; rect(b.r, 26, fill: rgb(0x0C2229, intro), stroke: b.c.withAlphaComponent(intro * (0.6 + 0.4 * k)), line: 3 + 4 * k)
        let a = intro * (0.82 + 0.18 * k)
        if key == "game" { ctx.saveGState(); NSBezierPath(roundedRect: b.r.insetBy(dx: 5, dy: 5), xRadius: 22, yRadius: 22).addClip(); let gt = (t * 0.9).truncatingRemainder(dividingBy: 20.6); if frames == nil { kitchen.pose(gt); _ = viewReplay(gt) }; let im = picture("replay", gt), z = im.size; im.draw(in: b.r.insetBy(dx: 5, dy: 5), from: CGRect(x: z.width * 0.12, y: z.height * 0.09, width: z.width * 0.76, height: z.height * 0.76 * (16.0 / 9) / (460.0 / 290)), operation: .sourceOver, fraction: a, respectFlipped: true, hints: nil); C.deep.withAlphaComponent(0.78 * a).setFill(); CGRect(x: b.r.minX, y: b.r.maxY - 66, width: b.r.width, height: 66).fill(); ctx.restoreGState(); text(b.name, b.r.minX + 28, b.r.maxY - 58, 36, C.rice, .heavy, alpha: a); continue }
        text(b.name, b.r.minX + 28, b.r.minY + 20, 46, on ? b.c.blended(withFraction: 0.25, of: .white)! : C.rice, .heavy, alpha: a); text(b.sub, b.r.minX + 30, b.r.minY + (key == "you" || key == "zhi" ? 100 : 82), 27, C.mist, .semibold, alpha: a)
        if key == "rules" { for (j, o) in options.enumerated() { let show = i == 0 ? 0 : i == 1 ? out((s - 0.4 - Double(j) * 0.35) / 0.4) : 1; let y = b.r.minY + 134 + Double(j) * 39; let first = j == 0 && i == 1; rect(CGRect(x: b.r.minX + 24, y: y, width: b.r.width - 48, height: 34), 9, fill: (first ? C.red : rgb(0x1C4754)).withAlphaComponent(show * a)); text(o.0, b.r.minX + 38, y + 0, 24, C.rice, .semibold, alpha: show * a) } }
        if key == "qwen" { let pick = i == 2 ? out((s - 1.8) / 0.4) : i > 2 ? 1 : 0; rect(CGRect(x: b.r.minX + 24, y: b.r.minY + 134, width: b.r.width - 48, height: 74), 12, fill: b.c.withAlphaComponent(0.9 * pick * a)); text("Chop the\nnext fish", b.r.minX + 40, b.r.minY + 137, 25, C.deep, .bold, alpha: pick * a); text("in under 0.1 seconds", b.r.minX + 26, b.r.minY + 226, 23, C.mist, .semibold, alpha: pick * a) }
        if key == "hand" { let go = i == 3 ? s : 0; let cx = b.r.midX, cy = b.r.minY + 212; rgb(0x1C4754, a).setFill(); for (dx, dy) in [(0.0, -48.0), (0.0, 48.0), (-48.0, 0.0), (48.0, 0.0)] { let on2 = i == 3 && Int(go * 3) % 4 == [0: 0, 1: 1][dy < 0 ? 0 : dy > 0 ? 1 : 2] ?? (dx < 0 ? 2 : 3); rect(CGRect(x: cx + dx - 23, y: cy + dy - 23, width: 46, height: 46), 11, fill: on2 ? C.fish : rgb(0x1C4754, a)) } }
    }
    if i == 4 { bubble("你去切黄瓜，我去洗", "You chop the cucumber, I'll wash up", 470, 24, C.blue, out((s - 0.3) / 0.35) * (1 - ease((s - 3.0) / 0.3))); bubble("行行行，你欠我一顿夜宵", "Fine, fine, you owe me a snack", 760, 226, C.gold, out((s - 3.1) / 0.35)) }
    if i == 5 { bubble("锅快糊了！你先把饭装盘！", "The pot's about to burn! Plate the rice!", 620, 226, C.gold, out((s - 0.6) / 0.35)) }
    // the sentence below
    let a = out((s - 0.05) / 0.45) * (i == steps.count - 1 ? 1 : 1 - ease((s - each + 0.3) / 0.3)) * intro
    text(step.head, 90, 872 + 14 * (1 - a), 52, C.rice, .heavy, alpha: a); text(step.body, 92, 948 + 14 * (1 - a), 31, C.mist, .semibold, width: 1760, alpha: a)
    for j in 0..<steps.count { rect(CGRect(x: 1640 + Double(j) * 40, y: 900, width: 28, height: 8), 4, fill: (j == i ? C.gold : rgb(0x3B6A78)).withAlphaComponent(intro)) }
}
let icons = Dictionary(uniqueKeysWithValues: ["sushi", "nori", "rice", "fish"].compactMap { n in NSImage(contentsOf: here.appendingPathComponent("icons/\(n).png")).map { (n, $0) } })
/// An order as the game shows it: the dish, and below it what goes in and what has to be cooked.
func orderCard(_ x: Double, _ n: Double, alpha: Double) {
    if alpha <= 0.01 { return }; ctx.saveGState(); ctx.setAlpha(alpha); ctx.beginTransparencyLayer(auxiliaryInfo: nil)
    rect(CGRect(x: x, y: -14, width: 200, height: 118), 10, fill: rgb(0xF4F1EE)); rgb(0xC3CEDD).setFill(); CGRect(x: x + 9, y: 0, width: 182, height: 96).fill()
    for j in 0..<3 { (Double(j) < 3 - n * 0 ? rgb(0x3C9A2C) : rgb(0x8AA0B4)).setFill(); CGRect(x: x + 9 + Double(j) * 62, y: 0, width: 58, height: 14).fill() }
    icons["sushi"].map { place($0, CGRect(x: x + 47, y: 4, width: 106, height: 106)) }
    for (j, k) in ["nori", "rice", "fish"].enumerated() { let q = CGRect(x: x + 8 + Double(j) * 63, y: 106, width: 59, height: j == 1 ? 96 : 58); rect(q, 5, fill: rgb(0xA9D3EC)); dot(q.midX, q.minY + 29, 25, .white); icons[k].map { place($0, CGRect(x: q.midX - 27, y: q.minY + 1, width: 54, height: 54)) }
        if j == 1 { rect(CGRect(x: q.midX - 15, y: q.minY + 68, width: 30, height: 18), 3, fill: .black); rect(CGRect(x: q.midX - 20, y: q.minY + 64, width: 40, height: 5), 2, fill: .black) } }
    ctx.endTransparencyLayer(); ctx.restoreGState()
}
func bubble(_ cn: String, _ en: String, _ x: Double, _ y: Double, _ c: NSColor, _ a: Double) { if a <= 0.01 { return }; let r = CGRect(x: x, y: y + 10 * (1 - a), width: 510, height: 106); rect(r, 22, fill: c.withAlphaComponent(a)); let ink = c == C.gold ? C.deep : NSColor.white; text(cn, r.minX + 24, r.minY + 9, 32, ink, .bold, alpha: a); text(en, r.minX + 25, r.minY + 59, 25, ink, .semibold, alpha: a) }
// ---- 4: a round, rebuilt
func viewReplay(_ t: Double) -> Double { let u = ease(t / 20.8), sw = sin(u * .pi)
    kitchen.look(from: SCNVector3(mix(12.0, 12.6, u), mix(18.6, 16.4, sw), mix(5.6, 5.9, sw)), to: SCNVector3(mix(12.0, 12.6, u), 0, mix(-5.4, -5.2, sw)), fov: mix(42.5, 40, sw)); return min(20.4, t * 0.995) }
func drawReplay(_ t: Double) {
    let rt = viewReplay(t); kitchen.pose(rt); place(picture("replay", t), CGRect(x: 0, y: 0, width: W, height: H)); if frames == nil { wash(0, 300, 1.0, 0) }; wash(H - 210, H, 0, 0.75)
    let a = out((t - 0.4) / 0.6), hd = a * (1 - ease((t - 9) / 0.8)); rect(CGRect(x: W - 790, y: 34, width: 756, height: 124), 20, fill: C.deep.withAlphaComponent(0.86 * hd)); text("A real round, rebuilt in 3D", W - 762, 42, 46, C.rice, .heavy, alpha: hd); text("Everyone moves as they did in the recording.", W - 760, 106, 28, C.gold, .semibold, alpha: hd)
    let fi = round.frames.lastIndex { $0.t <= rt } ?? 0; for j in 0..<min(5, round.frames[fi].orders) { orderCard(26 + Double(j) * 212, Double(j), alpha: a) }
    for (p, c) in kitchen.pots(rt) { let q = project(p); let r = CGRect(x: q.x - 44, y: q.y - 8, width: 88, height: 16); rect(r, 8, fill: C.deep.withAlphaComponent(0.8)); let hot = c > 1.35; rect(CGRect(x: r.minX + 3, y: r.minY + 3, width: 82 * min(1, c), height: 10), 5, fill: hot ? C.red : c >= 1 ? C.gold : C.leaf) }
    var tags: [(CGPoint, String, NSColor, Bool)] = []
    for (n, c) in [("One", C.blue), ("Two", C.red)] { if let m = round.moves[n]!.last(where: { $0.t <= rt + 0.4 }) { tags.append((project(kitchen.chefHead(n)), m.w, c, m.q)) } }
    if tags.count == 2, abs(tags[0].0.x - tags[1].0.x) < 380, abs(tags[0].0.y - tags[1].0.y) < 62 { let up = tags[0].0.y < tags[1].0.y ? 0 : 1; tags[up].0.y = tags[1 - up].0.y - 64 }
    for g in tags { let w = Double(NSAttributedString(string: g.1, attributes: [.font: font(28, .bold)]).size().width) + (g.3 ? 118 : 40); let r = CGRect(x: g.0.x - w / 2, y: g.0.y - 52, width: w, height: 50); rect(r, 25, fill: g.2); text(g.1, r.minX + 20, r.minY + 6, 28, .white, .bold); if g.3 { rect(CGRect(x: r.maxX - 88, y: r.minY + 8, width: 76, height: 34), 17, fill: .white); text("Qwen", r.maxX - 50, r.minY + 10, 22, rgb(0x6A3FC0), .bold, .center) } }
    let sc = kitchen.score(rt); var pop = 0.0; for (f, g) in zip(round.frames.dropFirst(), round.frames) where f.score > g.score && rt >= f.t && rt < f.t + 0.6 { pop = 1 - (rt - f.t) / 0.6 }
    dot(122, H - 92, 34 + 8 * pop, C.gold); dot(122, H - 92, 24 + 6 * pop, rgb(0xF2A93B)); text("\(sc.formatted(.number.locale(Locale(identifier: "en_US"))))", 176, H - 140 - 6 * pop, 68 + 10 * pop, C.rice, .heavy, alpha: a)
    rect(CGRect(x: 1296, y: H - 112, width: 592, height: 72), 20, fill: C.deep.withAlphaComponent(0.82 * a))
    dot(1330, H - 76, 10, C.blue.withAlphaComponent(a)); text("chef 1, rules only", 1352, H - 96, 28, C.rice, .semibold, alpha: a); dot(1610, H - 76, 10, C.red.withAlphaComponent(a)); text("chef 2, with Qwen", 1632, H - 96, 28, C.rice, .semibold, alpha: a)
}
// ---- 5: end
func drawEnd(_ t: Double) {
    if frames == nil { kitchen.pose(20.3); _ = viewReplay(20.6) }; let u = ease(t / 9); place(picture("replay", 20.7), CGRect(x: 0, y: 0, width: W, height: H).insetBy(dx: -40 * u, dy: -22 * u)); C.deep.withAlphaComponent(0.8).setFill(); CGRect(x: 0, y: 0, width: W, height: H).fill(using: .sourceOver)
    let a = out((t - 0.4) / 0.7), b = out((t - 0.9) / 0.7), c = out((t - 1.5) / 0.7)
    text("1,020 points together", W / 2, 350 + 24 * (1 - a), 112, C.gold, .heavy, .center, alpha: a); text("Best round so far with a real player and 小智, sushi kitchen 1-2", W / 2, 506 + 20 * (1 - b), 40, C.rice, .semibold, .center, alpha: b)
    text("Game mod in C#. Chef in Rust. Qwen on the Mac. 小智 online. Video in Swift and Blender.", W / 2, 640 + 16 * (1 - c), 32, C.mist, .semibold, .center, alpha: c)
}

// ---- the clip, read frame by frame and cropped to the game window
final class Clip {
    let asset = AVURLAsset(url: clipURL); private var reader: AVAssetReader?, track: AVAssetReaderTrackOutput?, now: CGImage?, next: (Double, CGImage)?; private let ci = CIContext()
    private func pull() -> (Double, CGImage)? { guard let b = track?.copyNextSampleBuffer(), let p = CMSampleBufferGetImageBuffer(b) else { return nil }; let im = CIImage(cvPixelBuffer: p); let h = im.extent.height; let r = CGRect(x: 420, y: h - 324 - 1614, width: 2870, height: 1614)
        let k = W / 2870; let small = im.cropped(to: r).transformed(by: CGAffineTransform(translationX: -r.minX, y: -r.minY).concatenating(CGAffineTransform(scaleX: k, y: H / 1614))); return (CMSampleBufferGetPresentationTimeStamp(b).seconds, ci.createCGImage(small, from: CGRect(x: 0, y: 0, width: W, height: H))!) }
    func frame(_ s: Double) -> CGImage? {
        if reader == nil { reader = try? AVAssetReader(asset: asset); let v = asset.tracks(withMediaType: .video)[0]; track = AVAssetReaderTrackOutput(track: v, outputSettings: [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA]); reader!.add(track!); reader!.timeRange = CMTimeRange(start: CMTime(seconds: max(0, s - 0.05), preferredTimescale: 600), duration: CMTime(seconds: 30, preferredTimescale: 600)); reader!.startReading(); next = pull(); now = next?.1 }
        while let n = next, n.0 <= s { now = n.1; next = pull() }; return now }
}
let film = Clip()

func draw(_ t: Double, _ c: CGContext) {
    ctx = c; c.saveGState(); c.translateBy(x: 0, y: H); c.scaleBy(x: 1, y: -1); NSGraphicsContext.saveGraphicsState(); NSGraphicsContext.current = NSGraphicsContext(cgContext: c, flipped: true)
    C.deep.setFill(); CGRect(x: 0, y: 0, width: W, height: H).fill()
    let parts: [(Range<Double>, (Double) -> Void)] = [(title, drawTitle), (clip, { drawClip($0, film.frame(clipFrom + $0)) }), (system, drawSystem), (replay, drawReplay), (end, drawEnd)]
    for (r, f) in parts where r.contains(t) { let a = r.lowerBound == 0 ? ease(t / 0.4) : ease((t - r.lowerBound) / 0.5); c.saveGState(); c.setAlpha(a); c.beginTransparencyLayer(auxiliaryInfo: nil); f(t - r.lowerBound); c.endTransparencyLayer(); c.restoreGState() }
    let close = ease((t - total + 0.7) / 0.7); if close > 0 { NSColor.black.withAlphaComponent(close).setFill(); CGRect(x: 0, y: 0, width: W, height: H).fill(using: .sourceOver) }
    NSGraphicsContext.restoreGraphicsState(); c.restoreGState()
}
let args = CommandLine.arguments
if args.count >= 4, args[1] == "still" {
    let c = CGContext(data: nil, width: Int(W), height: Int(H), bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)!
    draw(Double(args[2])!, c); try! NSBitmapImageRep(cgImage: c.makeImage()!).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[3]))
} else if args.count >= 3, args[1] == "dump" { // every 3D frame as numbers
    var d: [String: Any] = ["stations": round.stations.map { ["id": $0.id, "k": $0.k, "x": $0.x, "z": $0.z, "g": $0.g ?? ""] }]
    for (n, r, v) in [("title", title, viewTitle), ("replay", replay, viewReplay)] { d[n] = (0..<Int(((r.upperBound - r.lowerBound) * FPS).rounded())).map { i -> [String: Any] in let t = Double(i) / FPS; return kitchen.dump(v(t)) } }
    try! JSONSerialization.data(withJSONObject: d).write(to: URL(fileURLWithPath: args[2]))
} else if args.count >= 3, args[1] == "render" { try! render(URL(fileURLWithPath: args[2]), args.count >= 5 ? Double(args[3])!..<Double(args[4])! : 0..<total) } else { print("video still SECONDS OUT.png | video render OUT.mov [FROM TO]") }

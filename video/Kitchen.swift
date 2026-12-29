// The 3D kitchen: built in code, moved by a recorded round.
import AppKit
import SceneKit

struct Thing: Decodable { let k: String; let p: [String]; var s: Int?; var c: Double?; var ch: Double? }
struct Chef: Decodable { let p: [Double]; let f: [Double]; let c: Thing? }
struct Frame: Decodable { let t: Double; let score: Double; let orders: Int; let chefs: [String: Chef]; let items: [Thing] }
struct Station: Decodable { let id: Int; let k: String; let x: Double; let z: Double; let g: String? }
struct Move: Decodable { let t: Double; let w: String; let q: Bool }
struct Round: Decodable { let stations: [Station]; let frames: [Frame]; let moves: [String: [Move]] }

func rgb(_ h: Int, _ a: CGFloat = 1) -> NSColor { NSColor(srgbRed: CGFloat(h >> 16 & 255) / 255, green: CGFloat(h >> 8 & 255) / 255, blue: CGFloat(h & 255) / 255, alpha: a) }
enum C { static let ink = rgb(0x0E2A33), deep = rgb(0x0A1F27), wood = rgb(0xE2A551), red = rgb(0xD9473D), blue = rgb(0x2F86E8), rice = rgb(0xFFF7E8), leaf = rgb(0x3FA66B), fish = rgb(0xF47B5C), gold = rgb(0xFFC94A), mist = rgb(0x9FC3C9) }

final class Kitchen {
    let round: Round, scene = SCNScene(), camera = SCNNode()
    private var chefs: [String: SCNNode] = [:], hands: [String: SCNNode] = [:], legs: [String: [SCNNode]] = [:], held: [Int: SCNNode] = [:], shown: [String: String] = [:], steam: [Int: [SCNNode]] = [:]
    let mid = SCNVector3(12, 0, -5.2)

    init(_ r: Round) { round = r; build() }

    private func mat(_ c: NSColor, _ rough: CGFloat = 0.75, _ metal: CGFloat = 0) -> SCNMaterial { let m = SCNMaterial(); m.lightingModel = .physicallyBased; m.diffuse.contents = c; m.roughness.contents = rough; m.metalness.contents = metal; return m }
    private func node(_ g: SCNGeometry, _ c: NSColor, _ x: Double, _ y: Double, _ z: Double, rough: CGFloat = 0.75, metal: CGFloat = 0) -> SCNNode { g.materials = [mat(c, rough, metal)]; let n = SCNNode(geometry: g); n.position = SCNVector3(x, y, z); return n }
    private func box(_ w: Double, _ h: Double, _ l: Double, _ c: NSColor, _ x: Double, _ y: Double, _ z: Double, r: Double = 0.05) -> SCNNode { node(SCNBox(width: w, height: h, length: l, chamferRadius: r), c, x, y, z) }
    private func cyl(_ r: Double, _ h: Double, _ c: NSColor, _ x: Double, _ y: Double, _ z: Double, rough: CGFloat = 0.6, metal: CGFloat = 0) -> SCNNode { let g = SCNCylinder(radius: r, height: h); g.radialSegmentCount = 40; return node(g, c, x, y, z, rough: rough, metal: metal) }
    private func ball(_ r: Double, _ c: NSColor, _ x: Double, _ y: Double, _ z: Double) -> SCNNode { let g = SCNSphere(radius: r); g.segmentCount = 32; return node(g, c, x, y, z) }

    private func build() {
        let root = scene.rootNode; scene.background.contents = C.deep; scene.fogColor = C.deep; scene.fogStartDistance = 26; scene.fogEndDistance = 48
        scene.lightingEnvironment.contents = rgb(0xBFD8DC); scene.lightingEnvironment.intensity = 1.25
        let sun = SCNNode(); sun.light = SCNLight(); sun.light!.type = .directional; sun.light!.color = rgb(0xFFE6BF); sun.light!.intensity = 1450; sun.light!.castsShadow = true; sun.light!.shadowMode = .deferred
        sun.light!.shadowMapSize = CGSize(width: 4096, height: 4096); sun.light!.shadowRadius = 5; sun.light!.shadowSampleCount = 24; sun.light!.shadowColor = NSColor.black.withAlphaComponent(0.5); sun.light!.orthographicScale = 14; sun.light!.zFar = 60
        sun.position = SCNVector3(4, 18, 6); sun.look(at: mid); root.addChildNode(sun)
        // water, stone base, tiles
        let water = SCNPlane(width: 120, height: 120); let w = node(water, rgb(0x1D6B78), 12, -1.1, -5, rough: 0.18); w.eulerAngles.x = -.pi / 2; root.addChildNode(w)
        root.addChildNode(box(15.6, 1.4, 11.6, rgb(0x6F6A61), 12, -0.72, -5.4, r: 0.12)); root.addChildNode(box(16.2, 0.35, 12.2, rgb(0x8C2F2A), 12, -1.0, -5.4, r: 0.1))
        for i in 0..<12 { for j in 0..<9 { let even = (i + j) % 2 == 0; root.addChildNode(box(1.17, 0.08, 1.17, even ? rgb(0xD9CBB0) : rgb(0xCBBB9C), 5.4 + Double(i) * 1.2, -0.02, -(0.6 + Double(j) * 1.2), r: 0.02)) } }
        // roofed wall behind the hatch
        for x in stride(from: 5.4, through: 18.6, by: 0.55) { let t = cyl(0.3, 1.9, x.truncatingRemainder(dividingBy: 1.1) < 0.55 ? rgb(0xC8553A) : rgb(0xB94A33), x, 2.35, -11.5); t.eulerAngles.x = 1.05; root.addChildNode(t) }
        root.addChildNode(box(14.2, 1.7, 0.5, rgb(0x574F49), 12, 0.85, -11.2)); for x in [5.2, 18.8] { root.addChildNode(cyl(0.22, 3.0, rgb(0x8C2F2A), x, 1.5, -11.0)) }
        for (x, z) in [(3.2, -2.0), (2.4, -8.0), (21.2, -3.4), (22.0, -8.8), (1.0, -4.6), (23.8, -5.6)] { let l = cyl(0.75, 0.05, rgb(0x5FA84A), x, -1.05, z); root.addChildNode(l); let f = ball(0.2, rgb(0xE59BC4), x + 0.25, -0.92, z); f.scale.y = 0.7; root.addChildNode(f) }
        for x in [3.7, 20.3] { let p = cyl(0.06, 2.6, rgb(0x3A2A22), x, 0.3, -9.6); root.addChildNode(p); let lamp = ball(0.3, rgb(0xFF9B4A), x, 1.6, -9.6); lamp.geometry!.materials[0].emission.contents = rgb(0xFF8A33); lamp.scale.y = 1.2; root.addChildNode(lamp) }
        for s in round.stations { root.addChildNode(station(s)) }
        for (name, color) in [("One", C.blue), ("Two", C.red)] { let c = chef(name, color); chefs[name] = c; root.addChildNode(c) }
        camera.camera = SCNCamera(); camera.camera!.fieldOfView = 30; camera.camera!.zFar = 120; camera.camera!.wantsHDR = true; camera.camera!.bloomIntensity = 0.25; camera.camera!.bloomThreshold = 1.0; camera.camera!.exposureOffset = 0.3
        camera.camera!.screenSpaceAmbientOcclusionIntensity = 1.1; camera.camera!.screenSpaceAmbientOcclusionRadius = 0.5; root.addChildNode(camera)
    }
    private func station(_ s: Station) -> SCNNode {
        let n = SCNNode(); n.position = SCNVector3(s.x, 0, -s.z); let top = 0.62
        func counter(_ body: NSColor, _ slab: NSColor) { n.addChildNode(box(1.18, top - 0.1, 1.18, body, 0, (top - 0.1) / 2, 0)); n.addChildNode(box(1.2, 0.1, 1.2, slab, 0, top - 0.05, 0, r: 0.03)) }
        switch s.k {
        case "hob": counter(rgb(0x9E2B25), rgb(0xC93B30)); n.addChildNode(cyl(0.42, 0.05, rgb(0x2A2523), 0, top + 0.01, 0)); let fire = SCNNode(geometry: SCNTorus(ringRadius: 0.3, pipeRadius: 0.035)); fire.geometry!.materials = [mat(rgb(0x59B7FF))]; fire.geometry!.firstMaterial!.emission.contents = rgb(0x3FA0FF); fire.position.y = 0.67; n.addChildNode(fire)
        case "board": counter(rgb(0xB87B35), C.wood); n.addChildNode(box(0.85, 0.06, 0.6, rgb(0xF6E6C8), 0, top + 0.03, 0)); n.addChildNode(box(0.36, 0.03, 0.09, rgb(0xDDE6EA), 0.18, top + 0.08, 0.36)); n.addChildNode(box(0.18, 0.05, 0.08, rgb(0x5B3422), -0.1, top + 0.08, 0.36))
        case "serve": let long = SCNNode(); long.addChildNode(box(2.38, top - 0.1, 1.18, rgb(0xD8D2C6), 0, 0.26, 0)); long.addChildNode(box(2.4, 0.1, 1.2, rgb(0xFBF8F1), 0, top - 0.05, 0)); n.addChildNode(long)
            for dx in [-0.42, 0.42] { let a = SCNPyramid(width: 0.5, height: 0.42, length: 0.03); let k = node(a, rgb(0x3B3B3B), dx, top + 0.02, 0.2); k.eulerAngles.x = -.pi / 2; n.addChildNode(k); n.addChildNode(ball(0.26, C.red, dx, 1.35, -0.55)) }
        case "return": counter(rgb(0x5E4A86), rgb(0x7C66A8))
        case "sink": counter(rgb(0x7C8A90), rgb(0xA9B7BC))
        case "bin": counter(rgb(0x2F6B45), rgb(0x3F8A59)); n.addChildNode(box(0.8, 0.04, 0.8, rgb(0x15120F), 0, top + 0.005, 0))
        case "crate": n.addChildNode(box(1.16, top, 1.16, rgb(0xA9682C), 0, top / 2, 0)); n.addChildNode(box(1.0, 0.04, 1.0, rgb(0xF3E3C3), 0, top, 0)); let i = item(Thing(k: ["Seaweed": "seaweed", "SushiRice": "rice", "SushiFish": "fish"][s.g ?? ""] ?? "rice", p: [])); i.position.y = CGFloat(top + 0.02); n.addChildNode(i)
        default: counter(rgb(0xB87B35), C.wood) }
        return n
    }
    func item(_ t: Thing) -> SCNNode {
        let n = SCNNode()
        func rice(_ y: Double, _ r: Double = 0.24) { let b = ball(r, C.rice, 0, y, 0); b.scale.y = 0.6; n.addChildNode(b) }
        func cut(_ y: Double, _ s: Double = 1) { for i in -1...1 { n.addChildNode(box(0.13 * s, 0.09, 0.42 * s, C.fish, Double(i) * 0.17 * s, y, 0, r: 0.03)) } }
        switch t.k {
        case "rice": rice(0.12, 0.3)
        case "seaweed": for i in 0..<3 { let b = box(0.5, 0.03, 0.5, i % 2 == 0 ? rgb(0x1F6B43) : rgb(0x2C8654), 0, 0.03 + Double(i) * 0.04, 0, r: 0.01); b.eulerAngles.y = CGFloat(i) * 0.25; n.addChildNode(b) }
        case "fish": let b = ball(0.28, rgb(0x6F9FC4), 0, 0.16, 0); b.scale = SCNVector3(1.25, 0.6, 0.65); n.addChildNode(b); let tail = node(SCNPyramid(width: 0.3, height: 0.28, length: 0.06), rgb(0x4F7FA6), -0.55, 0.16, 0); tail.eulerAngles.z = -.pi / 2; n.addChildNode(tail); n.addChildNode(ball(0.035, .black, 0.22, 0.22, 0.12))
        case "fishcut": cut(0.06)
        case "pot": n.addChildNode(cyl(0.36, 0.36, rgb(0x5C666C), 0, 0.2, 0, rough: 0.35, metal: 0.7)); n.addChildNode(cyl(0.31, 0.02, t.p.isEmpty ? rgb(0x2B3236) : t.p[0].hasPrefix("Raw") ? rgb(0xBFD9DE) : C.rice, 0, 0.38, 0)); if t.p.first == "CookedRice" { let b = ball(0.27, C.rice, 0, 0.38, 0); b.scale.y = 0.45; n.addChildNode(b) }; for x in [-0.44, 0.44] { n.addChildNode(box(0.14, 0.06, 0.18, rgb(0x2B3236), x, 0.3, 0)) }
        case "clean", "plate": n.addChildNode(cyl(0.4, 0.05, .white, 0, 0.03, 0, rough: 0.3)); n.addChildNode(cyl(0.28, 0.02, rgb(0xE9EEF0), 0, 0.06, 0))
            if t.k == "clean" { n.addChildNode(cyl(0.4, 0.05, .white, 0, 0.1, 0, rough: 0.3)) }
            let done = t.p.count == 3
            if done { for (x, z) in [(-0.14, -0.1), (0.14, -0.1), (0, 0.14)] { n.addChildNode(cyl(0.13, 0.16, rgb(0x1F5A3A), x, 0.15, z)); n.addChildNode(cyl(0.105, 0.17, C.rice, x, 0.152, z)); n.addChildNode(cyl(0.05, 0.18, C.fish, x, 0.154, z)) } }
            else { if t.p.contains("Seaweed") { n.addChildNode(box(0.4, 0.03, 0.4, rgb(0x1F6B43), 0, 0.085, 0, r: 0.01)) }; if t.p.contains("CookedRice") { rice(0.14, 0.17) }; if t.p.contains("SushiFish") { cut(0.13, 0.7) } }
        case "ext": n.addChildNode(cyl(0.14, 0.5, C.red, 0, 0.27, 0)); n.addChildNode(ball(0.09, rgb(0x222222), 0, 0.56, 0))
        case "dirty": n.addChildNode(cyl(0.4, 0.05, rgb(0xB9AA8E), 0, 0.03, 0))
        default: n.addChildNode(ball(0.15, .gray, 0, 0.15, 0)) }
        return n
    }
    private func chef(_ name: String, _ color: NSColor) -> SCNNode {
        let n = SCNNode(); let skin = name == "One" ? rgb(0x9A6242) : rgb(0xF2C19B)
        let ring = SCNNode(geometry: SCNTorus(ringRadius: 0.62, pipeRadius: 0.055)); ring.geometry!.materials = [mat(color)]; ring.geometry!.firstMaterial!.emission.contents = color; ring.position.y = 0.05; n.addChildNode(ring)
        let body = SCNNode(); body.name = "body"; n.addChildNode(body)
        let coat = SCNCapsule(capRadius: 0.36, height: 0.95); body.addChildNode(node(coat, .white, 0, 0.62, 0)); let apron = SCNCapsule(capRadius: 0.365, height: 0.78); let a = node(apron, color, 0, 0.56, 0.03); a.scale = SCNVector3(1.04, 1, 1.04); body.addChildNode(a); body.addChildNode(node(SCNTorus(ringRadius: 0.27, pipeRadius: 0.07), color, 0, 1.0, 0))
        body.addChildNode(ball(0.36, skin, 0, 1.28, 0)); for x in [-0.13, 0.13] { body.addChildNode(ball(0.045, .black, x, 1.33, 0.33)) }; body.addChildNode(ball(0.06, skin, 0, 1.24, 0.36))
        body.addChildNode(cyl(0.3, 0.26, .white, 0, 1.66, 0)); for (x, z) in [(-0.17, 0.0), (0.17, 0.0), (0.0, 0.17), (0.0, -0.17), (0.0, 0.0)] { body.addChildNode(ball(0.22, .white, x, 1.88, z)) }
        var l: [SCNNode] = []; for x in [-0.17, 0.17] { let f = ball(0.16, rgb(0x2B2320), x, 0.12, 0.04); f.scale = SCNVector3(0.85, 0.7, 1.2); body.addChildNode(f); l.append(f) }; legs[name] = l; n.scale = SCNVector3(1.12, 1.12, 1.12)
        for x in [-0.42, 0.42] { body.addChildNode(ball(0.12, skin, x, 0.74, 0.22)) }
        let h = SCNNode(); h.position = SCNVector3(0, 0.72, 0.58); body.addChildNode(h); hands[name] = h; return n
    }
    private func at(_ t: Double) -> (Int, Double) { let f = round.frames; var i = 0; while i + 2 < f.count && f[i + 1].t <= t { i += 1 }; return (i, max(0, min(1, (t - f[i].t) / max(0.001, f[i + 1].t - f[i].t)))) }
    /// Put everything where it was at this moment of the round.
    func pose(_ t: Double) {
        let (i, u) = at(t); let f = round.frames
        for (name, n) in chefs {
            guard let a = f[i].chefs[name], let b = f[i + 1].chefs[name] else { continue }; let z = f[max(0, i - 1)].chefs[name] ?? a, d = f[min(f.count - 1, i + 2)].chefs[name] ?? b
            func cr(_ k: Int) -> Double { let (p0, p1, p2, p3) = (z.p[k], a.p[k], b.p[k], d.p[k]); return 0.5 * (2 * p1 + (p2 - p0) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u + (3 * p1 - p0 - 3 * p2 + p3) * u * u * u) }
            n.position = SCNVector3(cr(0), 0, -cr(1)); let speed = hypot(b.p[0] - a.p[0], b.p[1] - a.p[1]) / max(0.05, f[i + 1].t - f[i].t)
            let (a0, a1) = (atan2(a.f[0], -a.f[1]), atan2(b.f[0], -b.f[1])); var da = a1 - a0; while da > .pi { da -= 2 * .pi }; while da < -.pi { da += 2 * .pi }
            let body = n.childNode(withName: "body", recursively: false)!; body.eulerAngles.y = CGFloat(a0 + da * u); let run = min(1, speed / 3); let ph = t * 13
            body.position.y = CGFloat(abs(sin(ph)) * 0.07 * run); body.eulerAngles.x = CGFloat(0.12 * run); for (k, l) in legs[name]!.enumerated() { l.position.z = CGFloat(0.04 + sin(ph + Double(k) * .pi) * 0.2 * run); l.position.y = CGFloat(0.12 + max(0, cos(ph + Double(k) * .pi)) * 0.1 * run) }
            let c = u < 0.5 ? a.c : b.c; let key = c.map { $0.k + $0.p.sorted().joined() } ?? ""; if shown[name] != key { shown[name] = key; hands[name]!.childNodes.forEach { $0.removeFromParentNode() }; if let c { hands[name]!.addChildNode(item(c)) } }
        }
        let now = f[u < 0.5 ? i : i + 1].items; var alive = Set<Int>()
        for it in now { guard let s = it.s, let st = round.stations.first(where: { $0.id == s }) else { continue }; alive.insert(s); let key = it.k + it.p.sorted().joined()
            if shown["s\(s)"] != key { shown["s\(s)"] = key; held[s]?.removeFromParentNode(); let n = item(it); n.position = SCNVector3(st.x, st.k == "board" ? 0.69 : 0.64, -st.z); scene.rootNode.addChildNode(n); held[s] = n }
            if it.k == "fish" && st.k == "board" { held[s]?.position.y = CGFloat(0.69 + abs(sin(t * 16)) * 0.03 * ((it.ch ?? 0) > 0 ? 1 : 0)) }
            // steam over food that cooks
            if steam[s] == nil { steam[s] = (0..<4).map { _ in let p = ball(0.13, .white, 0, 0, 0); p.geometry!.firstMaterial!.lightingModel = .constant; p.castsShadow = false; scene.rootNode.addChildNode(p); return p } }
            for (k, p) in steam[s]!.enumerated() { let cooking = it.k == "pot" && (it.c ?? 0) > 0; let q = (t * 0.6 + Double(k) / 4).truncatingRemainder(dividingBy: 1); p.isHidden = !cooking; p.opacity = CGFloat(0.28 * sin(q * .pi)); p.position = SCNVector3(st.x + sin(q * 5 + Double(k)) * 0.12, 1.1 + q * 1.1, -st.z); p.scale = SCNVector3(0.7 + q, 0.7 + q, 0.7 + q) }
        }
        for (s, n) in held where !alive.contains(s) { n.removeFromParentNode(); held[s] = nil; shown["s\(s)"] = nil; steam[s]?.forEach { $0.isHidden = true } }
    }
    /// The same moment as plain numbers, for Blender.
    func dump(_ t: Double) -> [String: Any] {
        pose(t); let (i, u) = at(t); let f = round.frames[u < 0.5 ? i : i + 1]; let near = round.frames[i]
        func it(_ x: Thing?) -> String { x.map { $0.k + ":" + $0.p.map { $0 == "SushiFish" ? "fish" : $0 == "Seaweed" ? "nori" : $0 == "CookedRice" ? "rice" : "raw" }.sorted().joined(separator: "+") } ?? "" }
        var c: [String: Any] = [:]; for (n, k) in chefs { let b = k.childNode(withName: "body", recursively: false)!; c[n] = ["p": [k.position.x, k.position.z], "yaw": b.eulerAngles.y, "lean": b.eulerAngles.x, "bob": b.position.y, "feet": legs[n]!.map { [$0.position.y, $0.position.z] }, "item": it((u < 0.5 ? near : f).chefs[n]?.c)] }
        let from = camera.position, m = camera.worldFront
        return ["t": t, "chefs": c, "items": f.items.compactMap { x -> [String: Any]? in x.s.map { ["s": $0, "i": it(x), "cook": x.c ?? 0, "chop": x.ch ?? 0] } }, "cam": [from.x, from.y, from.z], "dir": [m.x, m.y, m.z], "fov": camera.camera!.fieldOfView]
    }
    func score(_ t: Double) -> Int { let (i, u) = at(t); return Int(round.frames[u < 0.5 ? i : i + 1].score) }
    func chefHead(_ name: String) -> SCNVector3 { let p = chefs[name]!.position; return SCNVector3(p.x, 2.55, p.z) }
    func pots(_ t: Double) -> [(SCNVector3, Double)] { let (i, u) = at(t); return round.frames[u < 0.5 ? i : i + 1].items.compactMap { it in guard it.k == "pot", let c = it.c, c > 0, let s = round.stations.first(where: { $0.id == it.s }) else { return nil }; return (SCNVector3(s.x, 1.75, -s.z), c) } }
    func look(from: SCNVector3, to: SCNVector3, fov: Double) { camera.position = from; camera.look(at: to); camera.camera!.fieldOfView = CGFloat(fov) }
}

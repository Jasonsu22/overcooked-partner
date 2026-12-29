"""The kitchen in Blender, moved by the numbers from ../frames.json (./video dump).
blender -b --factory-startup -P kitchen.py -- PART FROM TO STEP OUT_DIR [cycles|eevee] [SCALE%] [SAMPLES]   (x, y = game x, z; z = up)"""
import bpy, json, math, os, random, sys, time
from mathutils import Vector, Quaternion
A = sys.argv[sys.argv.index("--") + 1:]; PART, F0, F1, STEP, OUT = A[0], int(A[1]), int(A[2]), int(A[3]), A[4]; ENGINE = A[5] if len(A) > 5 else "eevee"; SCALE = int(A[6]) if len(A) > 6 else 100; SAMPLES = int(A[7]) if len(A) > 7 else 48
D = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../frames.json"))); random.seed(4)
S = bpy.context.scene
for o in list(bpy.data.objects): bpy.data.objects.remove(o)
def lin(h): return tuple(((c / 12.92) if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4) for c in ((h >> 16 & 255) / 255, (h >> 8 & 255) / 255, (h & 255) / 255)) + (1,)

# ---------------------------------------------------------------- materials
M = {}
def mat(name, color=0xffffff, rough=0.5, metal=0, coat=0, emit=0, bump=None, vary=0, sub=0, sheen=0, wood=None, grain="x"):
    """bump: (scale, strength); vary: brightness change from object to object; wood: second colour, drawn as grain"""
    if name in M: return M[name]
    m = bpy.data.materials.new(name); m.use_nodes = True; t = m.node_tree; b = next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED"); L = t.links.new
    I = lambda n: b.inputs[n]; I("Base Color").default_value = lin(color); I("Roughness").default_value = rough; I("Metallic").default_value = metal; I("Coat Weight").default_value = coat; I("Coat Roughness").default_value = 0.08
    if sub: I("Subsurface Weight").default_value = sub; I("Subsurface Radius").default_value = (0.12, 0.05, 0.03)
    if sheen: I("Sheen Weight").default_value = sheen
    if emit: I("Emission Color").default_value = lin(color); I("Emission Strength").default_value = emit
    col = None; tc = t.nodes.new("ShaderNodeTexCoord"); info = t.nodes.new("ShaderNodeObjectInfo")
    if wood is not None:
        mp = t.nodes.new("ShaderNodeMapping"); mp.inputs["Scale"].default_value = (1.2, 14, 14) if grain == "x" else (14, 1.2, 14) if grain == "y" else (14, 14, 1.2); add = t.nodes.new("ShaderNodeVectorMath"); L(tc.outputs["Object"], add.inputs[0]); mul = t.nodes.new("ShaderNodeVectorMath"); mul.operation = "SCALE"; mul.inputs[0].default_value = (13, 7, 5); L(info.outputs["Random"], mul.inputs["Scale"]); L(mul.outputs[0], add.inputs[1]); L(add.outputs[0], mp.inputs["Vector"])
        n = t.nodes.new("ShaderNodeTexNoise"); n.inputs["Scale"].default_value = 1.6; n.inputs["Detail"].default_value = 7; n.inputs["Distortion"].default_value = 0.6; L(mp.outputs[0], n.inputs["Vector"])
        r = t.nodes.new("ShaderNodeValToRGB"); r.color_ramp.elements[0].position = 0.32; r.color_ramp.elements[1].position = 0.68; r.color_ramp.elements[0].color = lin(wood); r.color_ramp.elements[1].color = lin(color); L(n.outputs["Fac"], r.inputs["Fac"]); col = r.outputs["Color"]
        bp = t.nodes.new("ShaderNodeBump"); bp.inputs["Strength"].default_value = 0.12; bp.inputs["Distance"].default_value = 0.02; L(n.outputs["Fac"], bp.inputs["Height"]); L(bp.outputs[0], I("Normal"))
    if bump:
        n = t.nodes.new("ShaderNodeTexNoise"); n.inputs["Scale"].default_value = bump[0]; n.inputs["Detail"].default_value = 6; L(tc.outputs["Object"], n.inputs["Vector"]); bp = t.nodes.new("ShaderNodeBump"); bp.inputs["Strength"].default_value = bump[1]; bp.inputs["Distance"].default_value = 0.03; L(n.outputs["Fac"], bp.inputs["Height"]); L(bp.outputs[0], I("Normal"))
        if vary: # stone: patches too
            r = t.nodes.new("ShaderNodeMix"); r.data_type = "RGBA"; r.inputs["Factor"].default_value = 0.5; q = t.nodes.new("ShaderNodeValToRGB"); c = lin(color); q.color_ramp.elements[0].color = tuple(x * (0.86 if name == "tile" else 0.72) for x in c[:3]) + (1,); q.color_ramp.elements[1].color = tuple(min(1, x * (1.08 if name == "tile" else 1.18)) for x in c[:3]) + (1,); q.color_ramp.elements[0].position = 0.35; q.color_ramp.elements[1].position = 0.65; L(n.outputs["Fac"], q.inputs["Fac"]); col = q.outputs["Color"]
    if vary:
        h = t.nodes.new("ShaderNodeHueSaturation"); mr = t.nodes.new("ShaderNodeMapRange"); mr.inputs["To Min"].default_value = 1 - vary; mr.inputs["To Max"].default_value = 1 + vary; L(info.outputs["Random"], mr.inputs["Value"]); L(mr.outputs[0], h.inputs["Value"]); h.inputs["Color"].default_value = lin(color)
        if col: L(col, h.inputs["Color"])
        col = h.outputs["Color"]
    if col: L(col, I("Base Color"))
    M[name] = m; return m
WOOD = mat("wood", 0x8A4B22, 0.42, coat=0.25, wood=0x5E3015, vary=0.12); WOODD = mat("wood dark", 0x7A4420, 0.5, coat=0.15, wood=0x4E2912, vary=0.15); SLAB = mat("slab", 0xFFB437, 0.36, coat=0.35, wood=0xF09A22, vary=0.05); CRATE = mat("crate", 0xD98A3A, 0.45, coat=0.2, wood=0xB4662A, vary=0.1); PLANK = mat("plank", 0x8C5A32, 0.6, wood=0x5B3519, vary=0.22, grain="y")
TILE = mat("tile", 0xB9A27E, 0.42, coat=0.25, bump=(1.6, 0.2), vary=0.07); TILE2 = mat("tile dark", 0x99846A, 0.42, coat=0.25, bump=(1.6, 0.2), vary=0.07); GROUT = mat("grout", 0x5B4C3A, 0.9); SLATE = mat("slate", 0x767B84, 0.7, bump=(3, 0.7), vary=0.28); STONE = mat("stone", 0x6E675F, 0.85, bump=(3, 0.9), vary=0.22); CAP = mat("cap", 0x94434A, 0.5, coat=0.2, bump=(2.2, 0.6), vary=0.22); LACQ = mat("lacquer", 0xC4261C, 0.22, coat=0.8); ROOF = mat("roof", 0xC9602F, 0.42, coat=0.35, bump=(6, 0.35), vary=0.2); LIP = mat("lip", 0xEBA566, 0.5, bump=(9, 0.3), vary=0.15)
STEEL = mat("steel", 0xB9C0C4, 0.22, metal=1, bump=(60, 0.05)); IRON = mat("iron", 0x1C1D1F, 0.5, metal=0.6, bump=(40, 0.2)); PORC = mat("porcelain", 0xF6F4EE, 0.12, coat=0.7); MARBLE = mat("marble", 0xF1EDE6, 0.16, coat=0.5, bump=(2, 0.05)); BLACK = mat("black", 0x0A0A0B, 0.12, coat=0.8); WHITE = mat("cloth", 0xF5F2EC, 0.85, bump=(30, 0.12), sheen=0.4)
RICE = mat("rice", 0xFAF6EA, 0.4, sub=0.35, bump=(38, 0.9)); NORI = mat("nori", 0x12351F, 0.35, coat=0.3, bump=(26, 0.6)); SALMON = mat("salmon", 0xF26B43, 0.28, coat=0.6, sub=0.3); FAT = mat("fat", 0xFAC6A8, 0.3, coat=0.5, sub=0.3); FISH = mat("fish", 0x5D8FB8, 0.22, metal=0.35, coat=0.8, bump=(28, 0.35)); BELLY = mat("belly", 0xD9E4EA, 0.25, metal=0.3, coat=0.7)
STARCH = mat("rice water", 0xC9DADB, 0.08, coat=0.6, bump=(16, 0.35)); FLAME = mat("flame", 0x3C8CFF, emit=14); PAPER = mat("paper", 0xFF8A3C, 0.8, emit=3.2); GREEN = mat("bin", 0x2C6E48, 0.35, coat=0.5); PURPLE = mat("return", 0x6A548F, 0.35, coat=0.5); DARK = mat("hole", 0x050505, 0.9)
PAD = mat("pad", 0x6FB52A, 0.35, coat=0.4, bump=(5, 0.3), vary=0.2); PETAL = mat("petal", 0x5B3BB0, 0.45, sub=0.3, vary=0.08); BLOSSOM = mat("blossom", 0xEE5FC4, 0.55, sub=0.25, vary=0.22); PINK = mat("lotus pink", 0xC850C8, 0.45, sub=0.3, vary=0.08); YOLK = mat("lotus heart", 0xFFC53A, 0.5); LEAF = mat("leaf", 0x3C6B34, 0.6, vary=0.25)

# ---------------------------------------------------------------- shapes
home = S.collection
def put(o, m=None, at=(0, 0, 0), rot=(0, 0, 0), scale=None, parent=None, smooth=True, into=None):
    (into or home).objects.link(o); o.location = at; o.rotation_euler = rot
    if scale: o.scale = scale
    if m: o.data.materials.clear(); o.data.materials.append(m)
    if parent: o.parent = parent
    if smooth and o.type == "MESH": o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))
    return o
def mesh(name, v, f): me = bpy.data.meshes.new(name); me.from_pydata(v, [], f); me.update(); return bpy.data.objects.new(name, me)
def bevel(o, w, seg=3): b = o.modifiers.new("b", "BEVEL"); b.width = w; b.segments = seg; b.limit_method = "ANGLE"; b.harden_normals = True; return o
def box(w, d, h, m, at, bev=0.03, **k): x, y, z = w / 2, d / 2, h / 2; o = mesh("box", [(-x, -y, -z), (x, -y, -z), (x, y, -z), (-x, y, -z), (-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z)], [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]); put(o, m, at, **k); return bevel(o, bev) if bev else o
def lathe(profile, m, at=(0, 0, 0), seg=48, a0=0, a1=2 * math.pi, pleat=0, **k):
    full = abs(a1 - a0 - 2 * math.pi) < 1e-6; n = seg if full else seg + 1; v = []; f = []
    for r, z in profile:
        for i in range(n): a = a0 + (a1 - a0) * i / seg; q = r * (1 + pleat * math.cos(a * 18)); v.append((q * math.cos(a), q * math.sin(a), z))
    for j in range(len(profile) - 1):
        for i in range(seg): i2 = (i + 1) % n; f.append((j * n + i, j * n + i2, (j + 1) * n + i2, (j + 1) * n + i))
    return put(mesh("lathe", v, f), m, at, **k)
def ball(r, m, at, scale=None, seg=32, **k):
    v = []; f = []; ring = seg // 2
    for j in range(ring + 1): p = math.pi * j / ring; v += [(r * math.sin(p) * math.cos(2 * math.pi * i / seg), r * math.sin(p) * math.sin(2 * math.pi * i / seg), r * math.cos(p)) for i in range(seg)]
    for j in range(ring): f += [(j * seg + i, (j + 1) * seg + i, (j + 1) * seg + (i + 1) % seg, j * seg + (i + 1) % seg) for i in range(seg)]
    return put(mesh("ball", v, f), m, at, scale=scale, **k)
def ring(R, r, m, at, seg=48, **k): v = []; f = []; q = 12; v = [((R + r * math.cos(2 * math.pi * j / q)) * math.cos(2 * math.pi * i / seg), (R + r * math.cos(2 * math.pi * j / q)) * math.sin(2 * math.pi * i / seg), r * math.sin(2 * math.pi * j / q)) for i in range(seg) for j in range(q)]; f = [(i * q + j, ((i + 1) % seg) * q + j, ((i + 1) % seg) * q + (j + 1) % q, i * q + (j + 1) % q) for i in range(seg) for j in range(q)]; return put(mesh("ring", v, f), m, at, **k)
def tube(points, r, m, taper=None, **k):
    c = bpy.data.curves.new("tube", "CURVE"); c.dimensions = "3D"; c.bevel_depth = r; c.bevel_resolution = 6; c.use_fill_caps = True; s = c.splines.new("NURBS"); s.points.add(len(points) - 1); s.use_endpoint_u = True; s.order_u = 3
    for i, p in enumerate(points): s.points[i].co = (*p, 1); s.points[i].radius = 1 if not taper else taper[i]
    return put(bpy.data.objects.new("tube", c), m, smooth=False, **k)

# ---------------------------------------------------------------- food and dishes: one collection each, shown through empties
items = {}
def sushi(c, x, y, z, s=1): k = dict(into=c); lathe([(0, 0), (.13 * s, 0), (.14 * s, .02), (.14 * s, .15), (.13 * s, .165)], NORI, (x, y, z), 28, **k); lathe([(0, .172), (.1 * s, .17), (.128 * s, .162)], RICE, (x, y, z), 28, **k); ball(.05 * s, SALMON, (x, y, z + .165), (1.1, .9, .35), 16, **k)
def slices(c, z, s=1, n=4):
    for i in range(n): x = (i - (n - 1) / 2) * .135 * s; box(.12 * s, .4 * s, .07, SALMON, (x, 0, z), .025, into=c, rot=(0, .22, .06 * (i - 1))); [box(.122 * s, .018, .072, FAT, (x, y * s, z + .002), .004, into=c, rot=(0, .22, .3)) for y in (-.12, -.02, .09)]
def heap(c, z, r): ball(r, RICE, (0, 0, z), (1, 1, .55), 40, into=c); [ball(.016, RICE, (r * .98 * math.cos(a) * math.sin(p), r * .98 * math.sin(a) * math.sin(p), z + r * .56 * math.cos(p)), (1.9, 1, 1), 8, into=c, rot=(0, random.random(), a * 3)) for a, p in ((random.random() * 6.28, random.random() * 1.5) for _ in range(90))]
def plate(c, z=0): lathe([(0, z + .012), (.2, z + .01), (.21, z), (.24, z), (.26, z + .012), (.43, z + .05), (.44, z + .058), (.425, z + .062), (.27, z + .03), (.24, z + .024), (0, z + .022)], PORC, into=c); ring(.4, .006, mat("rim", 0x2F6E9E, .2, coat=.6), (0, 0, z + .056), into=c)
def item(key):
    if key in items: return items[key]
    c = bpy.data.collections.new("item " + key); items[key] = c; kind, _, rest = key.partition(":"); parts = rest.split("+") if rest else []
    if kind == "rice": heap(c, .06, .3)
    elif kind == "seaweed":
        for i in range(4): o = put(bpy.data.objects.new("n", bpy.data.meshes.new("n")), None, (0, 0, .03 + i * .03), (0, 0, i * .3), into=c); g = 10; o.data.from_pydata([((x / g - .5) * .56, (y / g - .5) * .56, .018 * math.sin(x * .9 + i) * math.cos(y * .7)) for x in range(g + 1) for y in range(g + 1)], [], [(x * (g + 1) + y, (x + 1) * (g + 1) + y, (x + 1) * (g + 1) + y + 1, x * (g + 1) + y + 1) for x in range(g) for y in range(g)]); o.data.materials.append(NORI); o.modifiers.new("s", "SOLIDIFY").thickness = .012
    elif kind == "fish":
        o = lathe([(.0, -.42), (.05, -.38), (.13, -.25), (.18, -.05), (.17, .12), (.09, .3), (.05, .38), (.045, .42)], FISH, (0, 0, .13), 32, into=c, rot=(0, math.pi / 2, 0), scale=(.8, 1, 1)); ball(.17, BELLY, (-.02, 0, .085), (2.0, .92, .5), into=c)
        for s in (-1, 1): put(mesh("tail", [(.38, 0, .13), (.62, s * .16, .2 if s > 0 else .06), (.52, 0, .13)], [(0, 1, 2)]), FISH, into=c, smooth=False).modifiers.new("s", "SOLIDIFY").thickness = .02; ball(.035, PORC, (-.3, s * .115, .17), None, 16, into=c); ball(.02, BLACK, (-.31, s * .14, .175), None, 12, into=c)
    elif kind == "fishcut": slices(c, .05)
    elif kind == "pot":
        lathe([(0, .02), (.3, .02), (.35, .05), (.36, .1), (.36, .4), (.385, .41), (.385, .43), (.345, .43), (.335, .4), (.335, .08), (0, .06)], STEEL, into=c, seg=64)
        for s in (-1, 1): tube([(s * .355, -.1, .33), (s * .47, -.1, .34), (s * .5, 0, .345), (s * .47, .1, .34), (s * .355, .1, .33)], .022, IRON, into=c)
        if "raw" in parts: lathe([(0, .325), (.336, .325)], STARCH, into=c); [ball(.02, RICE, (.28 * math.sqrt(random.random()) * math.cos(a), .28 * math.sqrt(random.random()) * math.sin(a), .328), (1.6, 1, .6), 8, into=c, rot=(0, 0, a)) for a in (random.random() * 6.28 for _ in range(60))]
        if "rice" in parts: heap(c, .33, .325)
    elif kind in ("plate", "clean"):
        plate(c); 
        if kind == "clean": plate(c, .05)
        if len(parts) == 3: [sushi(c, x, y, .03) for x, y in ((-.15, -.1), (.15, -.1), (0, .15))]
        else:
            if "nori" in parts: box(.42, .42, .015, NORI, (0, 0, .045), .004, into=c, rot=(0, 0, .2))
            if "rice" in parts: heap(c, .06, .19)
            if "fish" in parts: slices(c, .1 if "nori" in parts or "rice" in parts else .06, .72, 3)
    elif kind == "ext": lathe([(0, 0), (.13, 0), (.14, .02), (.14, .38), (.1, .46), (.045, .49), (.045, .54), (0, .54)], LACQ, into=c); box(.05, .2, .035, IRON, (0, -.05, .56), .01, into=c); tube([(0, .05, .53), (.16, .08, .5), (.18, .04, .3), (.17, 0, .16)], .018, BLACK, into=c)
    return c
def show(key, at, parent=None): e = bpy.data.objects.new("shows", None); home.objects.link(e); e.location = at; e.parent = parent; e.instance_type = "COLLECTION"; e.instance_collection = item(key) if key else None; return e

# ---------------------------------------------------------------- the kitchen
TOP = .62
def counter(x, y, body, slab):
    box(1.16, 1.12, TOP - .1, body, (x, y, (TOP - .1) / 2), .03); box(1.2, 1.2, .1, slab, (x, y, TOP - .05), .03); box(.98, .03, .26, body, (x, y - .565, .33), .014)
    if slab is SLAB: tube([(x - .15, y - .575, .36), (x - .15, y - .63, .36), (x + .15, y - .63, .36), (x + .15, y - .575, .36)], .018, STEEL)
flames, ids = {}, {}
for s in D["stations"]:
    x, y, k = s["x"], s["z"], s["k"]; ids[s["id"]] = s
    if k == "hob":
        counter(x, y, LACQ, LACQ); lathe([(0, 0), (.4, 0), (.43, .015), (.4, .03), (0, .03)], IRON, (x, y, TOP - .005)); ring(.2, .02, IRON, (x, y, TOP + .035)); [box(.36, .035, .03, IRON, (x + .27 * math.cos(a), y + .27 * math.sin(a), TOP + .045), .008, rot=(0, 0, a)) for a in (0.785, 2.356, 3.927, 5.498)]; [lathe([(0, .05), (.05, .045), (.055, 0)], STEEL, (x + dx, y - .6, .36), 20, rot=(math.pi / 2, 0, 0)) for dx in (-.25, .25)]
        flames[s["id"]] = [lathe([(.022, 0), (.026, .03), (0, .1)], FLAME, (x + .24 * math.cos(a), y + .24 * math.sin(a), TOP + .03), 8) for a in (i * math.pi / 7 for i in range(14))]
    elif k == "board":
        counter(x, y, WOOD, SLAB); box(.96, .72, .055, mat("cutting board", 0xB9BCC2, .4, coat=.2), (x, y, TOP + .028), .025); [box(.06, .26, .058, IRON, (x + d, y, TOP + .029), .01) for d in (-.4, .4)]; o = put(mesh("blade", [(0, -.05, 0), (.42, -.05, 0), (.4, .06, 0), (.12, .13, 0), (0, .1, 0)], [(0, 1, 2, 3, 4)]), STEEL, (x + .3, y - .28, TOP + .075), (0, 0, 2.05), smooth=False); o.modifiers.new("s", "SOLIDIFY").thickness = .02; box(.26, .085, .055, LACQ, (x + .37, y - .4, TOP + .08), .025, rot=(0, 0, 2.05))
    elif k == "serve":
        box(2.34, 1.12, TOP - .1, MARBLE, (x, y, (TOP - .1) / 2), .03); box(2.4, 1.2, .1, MARBLE, (x, y, TOP - .05), .025)
        for dy in (-.3, .18): put(mesh("arrow", [(-.3, -.16, 0), (.3, -.16, 0), (0, .2, 0)], [(0, 1, 2)]), mat("ink", 0x26262A, .8), (x, y + dy, TOP + .004), smooth=False)
        [box(.14, 1.3, .16, STONE, (x + d, y, TOP + .02), .03) for d in (-1.18, 1.18)]
    elif k == "return": counter(x, y, PURPLE, PURPLE); box(.94, .94, .06, mat("return top", 0xB9AE9E, .4, coat=.3), (x, y, TOP + .02), .03); lathe([(.24, 0), (.36, 0), (.36, .012), (.24, .012)], mat("return mark", 0x8E84B8, .3, coat=.4), (x, y, TOP + .05))
    elif k == "bin": counter(x, y, GREEN, GREEN); box(.8, .8, .02, DARK, (x, y, TOP + .003), .005); [box(w, d, .12, mat("bin rim", 0xD8C08F, .5, coat=.2), (x + a, y + b, TOP + .02), .012) for w, d, a, b in ((1.0, .2, 0, .4), (1.0, .2, 0, -.4), (.2, 1.0, .4, 0), (.2, 1.0, -.4, 0))]
    elif k == "crate":
        for z in (.1, .3, .5): [box(1.16, .05, .16, CRATE, (x, y + d, z), .012) for d in (-.55, .55)]; [box(.05, 1.1, .16, CRATE, (x + d, y, z), .012) for d in (-.555, .555)]
        for a in (-.55, .55): [box(.13, .13, .64, CRATE, (x + a, y + b, .32), .02) for b in (-.56, .56)]
        box(1.06, 1.06, .04, SLAB, (x, y, .46), .01); g = s["g"]
        if g == "SushiRice": show("rice:", (x, y, .47)).scale = (1.5, 1.5, 1.5)
        elif g == "Seaweed": [setattr(show("seaweed:", (x + a, y + b, .48 + c)), "rotation_euler", (0, 0, r)) for a, b, c, r in ((-.2, -.18, 0, .1), (.22, -.15, .01, 1.0), (0, .22, .04, .5), (0, 0, .13, .8))]
        else: [setattr(show("fish:", (x + a, y + b, .48 + c)), "rotation_euler", (0, 0, r)) for a, b, c, r in ((0, -.26, 0, .1), (.04, .02, 0, 3.2), (-.02, .28, 0, -.08), (.05, -.1, .17, .35))]
    else: counter(x, y, WOOD, SLAB)
def again(o, at, rot=(0, 0, 0), scale=(1, 1, 1)): n = o.copy(); home.objects.link(n); n.location = at; n.rotation_euler = rot; n.scale = scale; n.parent = None; return n
U = random.uniform; HIDE = (0, 0, -60)
# floor: big worn tiles, alternately light and dark, with little diamonds and marks; two grates
box(14, 14.4, .2, GROUT, (12, 4.2, -.16), 0); GR = [(7.2, 3.6), (16.8, 6.0)]
for i in range(11):
    for k in range(11):
        x, y = 6 + i * 1.2, -1.2 + k * 1.2; m = TILE if (i + k) % 2 else TILE2
        if any(abs(x - a) < .1 and abs(y - b) < .1 for a, b in GR): continue
        box(1.17, 1.17, .1, m, (x, y, -.05 + U(-.006, .006)), .025)
        for _ in range(random.choice((0, 1, 1, 2))): box(U(.12, .24), U(.12, .24), .012, TILE2 if m is TILE else TILE, (x + U(-.4, .4), y + U(-.4, .4), .0), .003, rot=(0, 0, U(0, 1.5)))
        if (i + 2 * k) % 5 == 0: ring(.05, .008, GROUT, (x + .1, y + .3, .004), 20, scale=(.7, 1, 1))
for x, y in GR:
    box(1.17, 1.17, .08, mat("grate frame", 0x8F836C, .35, metal=.6, bump=(8, .3)), (x, y, -.045), .02); box(.92, .92, .02, DARK, (x, y, .0), 0); [box(.9, .062, .05, mat("grate bar", 0x94866E, .3, metal=.8), (x, y - .4 + n * .1, .012), .02) for n in range(9)]
# stones to repeat
bricks = [bevel(put(mesh("brick", [(sx * (.31 + U(-.02, .02)), sy * .16, sz * (.145 + U(-.012, .012))) for sz in (-1, 1) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]), SLATE, HIDE), .035) for _ in range(5)]
greys = []
for b in bricks: g = b.copy(); g.data = b.data.copy(); g.data.materials[0] = STONE; home.objects.link(g); greys.append(g)
caps = [bevel(put(mesh("cap", [(sx * (.56 + U(-.03, .03)), sy * (.33 + U(-.02, .02)), sz * .2 + U(-.02, .02)) for sz in (-1, 1) for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]), CAP, HIDE), .06, 4) for _ in range(6)]
def wall(a, b, z0, z1, kind=None, skip=lambda u, z: False): # bricks from a to b, seen from the right-hand side
    A_, B_ = Vector((*a, 0)), Vector((*b, 0)); d = (B_ - A_).normalized(); L_ = (B_ - A_).length; yaw = math.atan2(d.y, d.x); row = 0; z = z0 + .15
    while z < z1 + .01:
        u = -.32 if row % 2 else 0
        while u < L_ + .3:
            c = min(max(u + .31, .31), L_ - .31)
            if not skip(c, z): p = A_ + d * c; again(random.choice(kind or bricks), (p.x, p.y, z), (U(-.03, .03), U(-.02, .02), yaw + U(-.02, .02)))
            u += .64
        z += .3; row += 1
# tiled roofs
def tilemesh():
    o = lathe([(.225, .33), (.25, -.31)], ROOF, HIDE, 10, math.pi, 2 * math.pi); m = o.modifiers.new("s", "SOLIDIFY"); m.thickness = .05; m.offset = 1; return o
tl = tilemesh(); tl2 = lathe([(.248, -.3), (.262, -.34), (.262, -.37), (.21, -.37)], LIP, HIDE, 10, math.pi, 2 * math.pi)
def tile1(x, y, z, rot): again(tl, (x, y, z), rot); again(tl2, (x, y, z), rot)
def roof(x0, x1, y, z, rows, slope=.55, step=.47, lift=lambda u: 0, back=False):
    n = int(round((x1 - x0) / step)); f = -1 if back else 1
    for q in range(rows):
        for i in range(n + 1): x = x0 + i * step; e = .28 if i == 0 else -.28 if i == n else 0; tile1(x + U(-.015, .015), y + f * q * .5 * math.cos(slope), z + q * .5 * math.sin(slope) + lift(i / n) + .02 * (i % 2) + U(-.01, .01), (slope - math.pi / 2 if not back else math.pi / 2 - slope, 0, (U(-.03, .03) + (e if not back else 0)) + (math.pi if back else 0) * 0))
    m = (rows - 1) * .25; box(x1 - x0 + .1, rows * .5 + .1, .05, WOODD, ((x0 + x1) / 2, y + f * m * math.cos(slope), z + m * math.sin(slope) - .06), 0, rot=(f * slope, 0, 0))
# ---- people: round villagers who cheer from the bridges and the front
folk = []
def villager(x, y, z, yaw, shirt, skin, hair, style, wave=0.):
    e = bpy.data.objects.new("folk", None); home.objects.link(e); e.location = (x, y, z); e.rotation_euler.z = yaw; e.scale = (.95,) * 3; k = dict(parent=e); T = mat(f"shirt{shirt:x}", shirt, .75, sheen=.3, bump=(24, .12)); K = mat(f"skin{skin:x}", skin, .45, sub=.25, coat=.1); H = mat(f"hair{hair:x}", hair, .5, bump=(7, .7), coat=.1)
    lathe([(0, 0), (.33, 0), (.43, .12), (.45, .34), (.38, .58), (.24, .74), (0, .78)], T, **k); ball(.4, K, (0, -.02, 1.0), (1, .95, .92), 32, **k); ball(.085, mat("nose", 0xD96A4E, .4, sub=.3), (0, -.42, .97), None, 16, **k)
    for s in (-1, 1): ball(.05, PORC, (s * .14, -.36, 1.08), (.9, .5, 1.1), 14, **k); ball(.03, BLACK, (s * .14, -.395, 1.08), None, 12, **k); ball(.075, K, (s * .4, 0, .98), (.5, .8, 1), 12, **k); tube([(s * .4, 0, .52), (s * .52, -.18, .62), (s * .42, -.4, .8)], .075, T, **k); ball(.1, K, (s * .4, -.44, .86), (.8, .6, 1.15), 14, rot=(.3, 0, 0), **k)
    if style != "bald": ball(.425, H, (0, .06, 1.08), (1.02, .95, .9), 28, **k); ball(.2, H, (.12, -.26, 1.33), (1.5, .8, .6), 20, **k); ball(.17, H, (-.2, -.2, 1.3), (1.1, .9, .7), 20, **k)
    if style == "long": [ball(.2, H, (s * .34, .1, .82), (.75, 1, 1.7), 20, **k) for s in (-1, 1)]; ball(.3, H, (0, .22, .8), (1.1, .6, 1.2), 20, **k)
    if style == "beard" or style == "bald": [tube([(s * .03, -.42, .9), (s * .13, -.43, .86), (s * .24, -.36, .9)], .045, H, taper=[.8, 1, .3], **k) for s in (-1, 1)]; [tube([(s * .06, -.38, 1.2), (s * .2, -.35, 1.2)], .028, H, **k) for s in (-1, 1)]
    if style == "beard": ball(.26, H, (0, -.2, .78), (1.1, .7, .9), 20, **k); [ball(.12, H, (s * .36, .02, 1.08), (.7, 1.2, 1.2), 14, **k) for s in (-1, 1)]
    folk.append((e, z, U(0, 6), U(3.5, 6), wave)); return e
def pigeon(x, y, z, yaw):
    e = bpy.data.objects.new("pigeon", None); home.objects.link(e); e.location = (x, y, z); e.rotation_euler.z = yaw; k = dict(parent=e); G = mat("pigeon", 0x8C929C, .6, bump=(18, .3)); N_ = mat("pigeon neck", 0x2F7A57, .3, metal=.4); D_ = mat("pigeon dark", 0x4B4F59, .6)
    ball(.15, G, (0, .02, .19), (.8, 1.35, .85), 18, rot=(-.35, 0, 0), **k); ball(.085, N_, (0, -.15, .3), (.85, .8, 1.3), 16, **k); ball(.07, D_, (0, -.18, .4), None, 16, **k); lathe([(.02, 0), (0, .07)], mat("beak", 0xD9A05A), (0, -.24, .39), 8, rot=(math.pi / 2, 0, 0), **k); box(.12, .24, .025, D_, (0, .25, .14), .01, rot=(-.25, 0, 0), **k); [box(.05, .26, .1, D_, (s * .115, .06, .2), .02, rot=(-.3, 0, 0), **k) for s in (-1, 1)]; [tube([(s * .04, 0, .1), (s * .04, -.01, 0)], .01, mat("leg", 0xC4553B), **k) for s in (-1, 1)]
def tuft(x, y, z=0, s=1.):
    for i in range(8): a = i * .785 + U(-.2, .2); l = s * U(.22, .38); d = Vector((math.cos(a), math.sin(a), 0)); n = Vector((-d.y, d.x, 0)) * .07 * s; b = Vector((x, y, z)); put(mesh("leaf", [b, b + d * l * .5 + n + Vector((0, 0, l * .75)), b + d * l * 1.15 + Vector((0, 0, l * .6)), b + d * l * .5 - n + Vector((0, 0, l * .75))], [(0, 1, 2, 3)]), LEAFY, smooth=False)
LEAFY = mat("leafy", 0x5E9A2C, .45, coat=.2, vary=.25)
# ---- sides: walls with red caps, bridges between them
WATER = -1.75
def side(s): # s = -1 left, 1 right
    X = 12 + s * 7.05
    def capline(y0, y1):
        n = max(1, round((y1 - y0) / 1.13))
        for i in range(n): again(random.choice(caps), (X + U(-.03, .03), y0 + (i + .5) * (y1 - y0) / n, .3 + U(-.02, .02)), (U(-.03, .03), U(-.04, .04), math.pi / 2 + U(-.05, .05)), ((y1 - y0) / n / 1.15, 1, 1))
        a, b = ((X + .28, y0), (X + .28, y1)) if s > 0 else ((X - .28, y1), (X - .28, y0)); wall(a, b, WATER, .12, greys); box(.42, y1 - y0, 2.0, STONE, (X, (y0 + y1) / 2, WATER + 1), 0)
    capline(7.75, 10.35); capline(-3.4, 4.05)
    for y in (4.6, 5.75, 6.95): box(.62, 1.13, .16, mat("sill", 0xA59A88, .6, bump=(3, .5), vary=.1), (12 + s * 6.95, y, -.05), .04)
    # the bridge: planks on an arc, stone sides with an arch, red caps
    H_ = lambda d: .62 * math.sin(min(1, d / 11) * math.pi); T_ = lambda d: math.atan(.62 * math.pi / 11 * math.cos(min(1, d / 11) * math.pi))
    for i in range(24): d = .35 + i * .5; box(.47, 3.3, .12, PLANK, (X + s * d, 5.9 + U(-.04, .04), H_(d) - .03 + U(-.012, .012)), .025, rot=(U(-.01, .01), -s * T_(d), U(-.012, .012)))
    for y, f in ((4.12, -1), (7.68, 1)):
        for i in range(10): d = .3 + i * 1.16; again(random.choice(caps), (X + s * d, y + U(-.03, .03), H_(d) + .34 + U(-.02, .02)), (U(-.03, .03), -s * T_(d), U(-.04, .04)))
        yy = y + f * .16; c, R = 4.6, 2.5; a, b = ((X, yy), (X + s * 11.6, yy)) if s > 0 else ((X + s * 11.6, yy), (X, yy)); dist = (lambda u: u) if s > 0 else (lambda u: 11.6 - u)
        wall(a, b, WATER, 1.0, greys, lambda u, z: z > H_(dist(u)) + .1 or math.hypot(dist(u) - c, (z - WATER) * 1.45) < R)
        for i in range(9): t = math.pi * (i + .5) / 9; box(.98, .5, .42, STONE, (X + s * (c - (R + .1) * math.cos(t)), yy + f * .06, WATER + (R + .1) / 1.45 * math.sin(t)), .06, rot=(0, -s * (math.pi / 2 - t) * .8, 0))
    for d, y in ((1.6, 3.85), (7.2, 3.85), (.2, 3.7), (3.2, 7.95)): tuft(X + s * d, y, H_(d) - .1, 1.25)
    # the canal's far wall with an arch and a roof
    a, b = ((X, 12.6), (X + s * 14, 12.6)) if s > 0 else ((X + s * 14, 12.6), (X, 12.6)); dist2 = (lambda u: u) if s > 0 else (lambda u: 14 - u); wall(a, b, WATER, 1.9, bricks, lambda u, z: math.hypot(dist2(u) - 4.4, (z - WATER) * 1.1) < 2.6); box(14, .1, 4.4, mat("night", 0x1C2530, .9), (X + s * 7, 13.6, .2), 0)
    for i in range(9): t = math.pi * (i + .5) / 9; box(1.0, .55, .45, SLATE, (X + s * (4.4 - 2.75 * math.cos(t)), 12.5, WATER + 2.45 * math.sin(t)), .06, rot=(0, -s * (math.pi / 2 - t) * .9, 0))
    roof(min(X + s * .3, X + s * 14), max(X + s * .3, X + s * 14), 12.1, 2.05, 5)
    for y in (3.3, 8.4): tuft(12 + s * 6.6, y, .02, 1.1)
    # box lanterns
    for y, z, q in ((9.2, .55, .5), (2.7, .55, .9)):
        for o_, S_ in (((0, 0, .32), 1.0), ((.42 * -s, -.42, .1), .55)):
            e = bpy.data.objects.new("lamp", None); home.objects.link(e); e.location = (X + o_[0], y + o_[1], z + o_[2]); e.rotation_euler = (0, .25 * s, q); e.scale = (S_,) * 3; box(.46, .46, .62, PAPER, (0, 0, 0), .02, parent=e); [box(.07, .07, .74, WOODD, (a * .235, b * .235, 0), .012, parent=e) for a in (-1, 1) for b in (-1, 1)]; [box(.56, .56, .06, WOODD, (0, 0, h), .012, parent=e) for h in (-.35, .35)]; [box(.5, .05, .05, WOODD, (0, b * .235, 0), .01, parent=e) for b in (-1, 1)]
        l = bpy.data.lights.new("l", "POINT"); l.color = lin(0xFFB45A)[:3]; l.energy = 90; l.shadow_soft_size = .35; put(bpy.data.objects.new("l", l), None, (X - s * .5, y - .3, z + .9))
    # banner
    tube([(12 + s * 7.4, 10.6, 3.6), (12 + s * 6.2, 9.7, 3.55)], .05, IRON); ball(.12, IRON, (12 + s * 7.45, 10.65, 3.62), None, 16); g = 12; V_ = [(12 + s * (7.35 - .62 * u / 3), 10.45 - .5 * u / 3 - .0 * v, 3.5 - v * .2 + .03 * math.sin(v * .9 + u)) for v in range(g + 1) for u in range(4)]; cl = put(mesh("banner", V_, [(v * 4 + u, v * 4 + u + 1, v * 4 + u + 5, v * 4 + u + 4) for v in range(g) for u in range(3)]), mat("banner", 0x17181C, .8, sheen=.3)); cl.modifiers.new("s", "SOLIDIFY").thickness = .02
    n_ = Vector((-.5 * 1, -s * .62, 0)).normalized() * (1 if s > 0 else 1); ring(.17, .022, mat("mark", 0xCFCFCB, .7), (12 + s * 7.04 , 10.12, 2.3), rot=(math.pi / 2, 0, math.atan2(.5, .62) * s))
side(-1); side(1)
# ---- the restaurant behind the counters
hole = lambda u, z: any(abs(u + 4.85 - w) < .92 and .72 < z < 1.72 for w in (8.1, 12.9)) or abs(u + 4.85 - 16.2) < 1.15 and z > .5
wall((4.85, 10.42), (19.15, 10.42), 0, 1.95, bricks, hole); box(14.4, .1, 2, mat("night", 0x1C2530, .9), (12, 11.3, 1), 0)
up = lambda u, z: any(abs(u + 4.85 - w) < .95 and 3.15 < z < 4.35 for w in (8.1, 12.9))
wall((4.85, 11.75), (19.15, 11.75), 2.75, 4.75, bricks, up); box(14.6, .3, .16, mat("ledge", 0x8F8794, .6, bump=(3, .4)), (12, 11.5, 2.72), .04); box(14.4, .1, 2.2, mat("room", 0x4A2A1E, .9), (12, 13.0, 3.9), 0); box(14.4, 1.4, .08, WOODD, (12, 12.4, 3.0), 0)
for w in (8.1, 12.9):
    for y, z0, z1 in ((10.3, .78, 1.72), (11.62, 3.15, 4.35)):
        [box(.13, .2, z1 - z0 + .1, CRATE, (w + d, y, (z0 + z1) / 2), .02) for d in (-.95, .95)]; box(2.15, .42, .12, CRATE, (w, y - .06, z0), .03); box(2.0, .16, .1, CRATE, (w, y, z1), .02)
    box(1.7, .5, .5, LACQ, (w, 12.1, 3.35), .05); lathe([(0, 0), (.26, .02), (.3, .06), (0, .05)], PORC, (w + .4, 12.05, 3.62), 24); villager(w - .3, 12.45, 3.1, .2, 0x6A4A8C if w < 10 else 0xB0502E, 0xF0BC92, 0xC48A3C, "short"); box(1.5, .4, .35, WOODD, (w, 10.95, .95), .04)
    l = bpy.data.lights.new("l", "POINT"); l.color = lin(0xFFC27A)[:3]; l.energy = 60; put(bpy.data.objects.new("l", l), None, (w, 11.9, 4.2))
roof(4.75, 14.6, 10.05, 1.98, 4); roof(17.85, 19.25, 10.05, 1.98, 4); roof(4.75, 19.25, 11.2, 4.8, 6)
roof(14.75, 17.7, 9.75, 1.85, 5, lift=lambda u: .62 * math.sin(u * math.pi)) # the arch over the hatch
box(2.7, .5, .14, STONE, (16.2, 10.15, 1.12), .03); [box(.2, .3, 1.7, STONE, (16.2 + d, 10.35, .85), .03) for d in (-1.28, 1.28)]
for dx in (-.5, .5): ball(.36, mat("bell", 0xD0141C, .12, coat=1), (16.2 + dx, 10.1, 1.5), (1.15, .95, .85)); lathe([(.12, 0), (.14, .1), (.17, .13), (0, .15)], mat("bell", 0), (16.2 + dx, 10.1, 1.77), 24); [ball(.045, PORC, (16.2 + dx + e, 9.8, 1.56), None, 12) for e in (-.16, .12)]
l = bpy.data.lights.new("l", "AREA"); l.color = lin(0xFFD58A)[:3]; l.energy = 60; l.size = 1.6; put(bpy.data.objects.new("l", l), None, (16.2, 9.9, 1.75), (.25, 0, 0))
# ---- in front: a roof, bushes, people
roof(1.4, 22.6, -4.75, -.1, 6, .5)
def bush(cx, cy, R, z=0):
    ball(R * .84, LEAF, (cx, cy, z), (1.15, .85, .95), 24)
    for i in range(int(1500 * R * R)):
        p = math.acos(U(-.05, 1)); a = U(0, 6.283); q = R * U(.84, 1.06); n = Vector((math.sin(p) * math.cos(a), math.sin(p) * math.sin(a), math.cos(p))); o = bpy.data.objects.new("p", puff if random.random() < .93 else green); home.objects.link(o); o.location = (cx + q * 1.15 * n.x, cy + q * .85 * n.y, z + q * .95 * n.z); o.scale = [U(.8, 1.5)] * 3; o.rotation_euler = (n + Vector((U(-.5, .5), U(-.5, .5), .1))).to_track_quat("Z", "Y").to_euler()
def flower(m, r, n):
    v, f = [(0, 0, 0)], []
    for i in range(n): a = i * 6.283 / n; w = 2.4 / n; k = len(v); v += [(r * .6 * math.cos(a - w), r * .6 * math.sin(a - w), r * .22), (r * math.cos(a), r * math.sin(a), r * .34), (r * .6 * math.cos(a + w), r * .6 * math.sin(a + w), r * .22)]; f += [(0, k, k + 1, k + 2)]
    return put(mesh("flower", v, f), m, HIDE, smooth=False).data
puff = flower(BLOSSOM, .15, 5); green = flower(LEAFY, .16, 4)
bush(6.5, -.95, 1.2); bush(17.7, -.95, 1.2)
S1, S2, S3 = 0xF0B98E, 0xE8A56E, 0xA8683F
for v in ((8.6, -1.0, 0, math.pi - .15, 0x34407E, S1, 0x20222A, "long"), (11.2, -1.05, 0, math.pi, 0xA9502A, S2, 0x8A5A34, "bald"), (14.2, -1.0, 0, math.pi + .1, 0xB04A5E, S1, 0xE8A62E, "long"), (15.6, -1.05, 0, math.pi + .3, 0x3E5BA8, S2, 0x5A3418, "bald"),
          (3.6, 6.3, .16, 1.9, 0x9A4B28, S1, 0xE0A02C, "long"), (4.55, 5.9, .04, 1.2, 0x4F7F4A, S3, 0x3A2418, "short"), (3.7, 4.95, .14, 1.75, 0x4C5296, S1, 0xC4622A, "short"), (-1.0, 5.6, .6, 1.5, 0x7E3E4E, S1, 0x6A4326, "long"),
          (19.9, 6.35, .1, -1.35, 0x37407C, S2, 0x9A7A52, "bald"), (20.3, 5.05, .15, -1.6, 0x8E3048, S1, 0xEDEBE6, "beard"), (23.2, 5.35, .55, -1.5, 0xB2602A, S2, 0xD8D6D0, "bald"), (26.0, 6.1, .6, -1.5, 0x5A7A46, S1, 0xE8C25A, "short")): villager(*v)
for q in ((9.9, -1.25, 0, 2.2), (4.9, 7.95, .52, .6), (22.0, 4.12, .78, .4), (22.7, 4.12, .82, -.3)): pigeon(*q)
for x, y in ((14.05, 1.95), (5.75, 8.85), (18.3, 8.8), (5.7, 3.1)): tuft(x, y, .01, .9)
# ---- water, lily pads, lotus
wm = bpy.data.materials.new("water"); wm.use_nodes = True; t = wm.node_tree; b = next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED"); b.inputs["Roughness"].default_value = .12; b.inputs["Coat Weight"].default_value = .4; tc = t.nodes.new("ShaderNodeTexCoord"); WAVE = t.nodes.new("ShaderNodeTexNoise"); WAVE.noise_dimensions = "4D"; WAVE.inputs["Scale"].default_value = .38; WAVE.inputs["Detail"].default_value = 3; WAVE.inputs["Distortion"].default_value = 1.2; bp = t.nodes.new("ShaderNodeBump"); bp.inputs["Strength"].default_value = .1; bp.inputs["Distance"].default_value = .15; t.links.new(tc.outputs["Object"], WAVE.inputs["Vector"]); t.links.new(WAVE.outputs["Fac"], bp.inputs["Height"]); t.links.new(bp.outputs[0], b.inputs["Normal"])
rp = t.nodes.new("ShaderNodeValToRGB"); rp.color_ramp.interpolation = "EASE"; rp.color_ramp.elements[0].position = .4; rp.color_ramp.elements[0].color = lin(0x0E2C4A); rp.color_ramp.elements[1].position = .6; rp.color_ramp.elements[1].color = lin(0x1D5273); t.links.new(WAVE.outputs["Fac"], rp.inputs["Fac"]); t.links.new(rp.outputs["Color"], b.inputs["Base Color"])
put(mesh("water", [(-60, -60, 0), (90, -60, 0), (90, 80, 0), (-60, 80, 0)], [(0, 1, 2, 3)]), wm, (0, 0, WATER), smooth=False)
def pad(x, y, r): a = U(0, 6); lathe([(0, .0), (r * .9, .01), (r, .06), (r * .98, .08), (r * .88, .035), (0, .02)], PAD, (x, y, WATER + .02), 40, a, a + 5.7)
def lotus(x, y, m, S_=1.):
    ball(.13 * S_, YOLK, (x, y, WATER + .24), (1, 1, .7), 16)
    for ringn, n, tilt, l in ((0, 9, .35, .62), (1, 8, .8, .52), (2, 6, 1.15, .36)):
        for i in range(n): q = i / n * 6.283 + ringn * .4; l2 = l * S_; ball(l2 / 2, m, (x + math.cos(q) * l2 * .5 * math.cos(tilt), y + math.sin(q) * l2 * .5 * math.cos(tilt), WATER + .1 + l2 * .45 * math.sin(tilt)), (1, .4, .13), 14, rot=(0, -tilt, q))
for x, y, m in ((1.2, 9.9, PETAL), (4.0, 9.2, PETAL), (3.9, 8.55, PINK), (2.6, 1.2, PETAL), (22.2, 9.5, PETAL), (23.6, 9.2, PINK), (21.6, 1.6, PETAL), (-1.5, 2.2, PINK), (25.8, 1.4, PINK)): lotus(x, y, m, 1.1); pad(x + .7, y + .25, .5); pad(x - .35, y + .7, .38); pad(x - .1, y - .75, .55)
for x, y, r_ in ((1.9, 8.4, .4), (2.6, 8.2, .45), (20.3, 8.3, .62), (20.9, 8.75, .3), (3.3, 2.2, .7), (1.7, .4, .45), (22.8, .6, .5), (20.8, .7, .5), (24.6, 2.4, .6), (0, 0, .6)): pad(x, y, r_)

# ---------------------------------------------------------------- the chefs (front is -y)
def chef(name, color, skin, hair):
    CL = mat("apron " + name, color, .7, bump=(34, .15), sheen=.3); SK = mat("skin " + name, skin, .42, sub=.25, coat=.1); HR = mat("hair " + name, hair, .5, bump=(20, .6)); root = bpy.data.objects.new(name, None); home.objects.link(root); root.scale = (1.12,) * 3; body = bpy.data.objects.new("body", None); home.objects.link(body); body.parent = root; k = dict(parent=body)
    glow = mat("ring " + name, 0x1E8CFF if name == "One" else 0xF50020, .8, emit=.35); lathe([(.58, .012), (.6, .03), (.8, .03), (.82, .012)], glow, seg=64, parent=root); body.scale = (1.13, 1.13, .9)
    lathe([(0, .2), (.29, .2), (.36, .3), (.385, .48), (.365, .68), (.3, .86), (.21, .98), (.17, 1.04)], WHITE, **k); lathe([(.31, .23), (.375, .32), (.4, .48), (.38, .66), (.335, .78)], CL, seg=40, a0=math.pi * 1.5 - 2.3, a1=math.pi * 1.5 + 2.3, **k).modifiers.new("s", "SOLIDIFY").thickness = .025
    ring(.385, .022, CL, (0, 0, .6), scale=(1, 1, 1.4), **k); ring(.2, .055, CL, (0, 0, 1.0), **k); ball(.07, CL, (0, -.25, .97), (1.1, .8, .9), 20, **k); [ball(.06, CL, (s * .06, -.28, .87), (.7, .5, 1.5), 16, rot=(0, s * .35, 0), **k) for s in (-1, 1)]; [ball(.02, BLACK, (s * .07, -.335 + .02 * j, .7 + j * .1), None, 12, **k) for s in (-1, 1) for j in (1,)]
    ball(.36, SK, (0, 0, 1.3), (1, .95, .97), 48, **k); ball(.365, HR, (0, .055, 1.33), (1.0, .93, .93), 40, **k); [ball(.075, SK, (s * .355, -.01, 1.28), (.5, .8, 1.1), 20, **k) for s in (-1, 1)]; ball(.062, SK, (0, -.365, 1.27), (1.05, .9, .9), 24, **k)
    for s in (-1, 1): ball(.05, BLACK, (s * .13, -.318, 1.355), (.85, .55, 1.2), 24, **k); ball(.014, PORC, (s * .13 + .015, -.35, 1.378), None, 10, **k); tube([(s * .075, -.325, 1.455), (s * .13, -.325, 1.475), (s * .19, -.295, 1.455)], .015, HR, **k); ball(.06, mat("blush " + name, 0xE88A74, .6, sub=.3), (s * .22, -.265, 1.24), (1, .35, .7), 20, **k)
    tube([(-.075, -.335, 1.175), (0, -.35, 1.15), (.075, -.335, 1.175)], .012, mat("lip", 0x7A2F26, .4), **k)
    if name == "One": [tube([(0, -.365, 1.225), (s * .07, -.37, 1.205), (s * .15, -.335, 1.225)], .028, HR, taper=[.7, 1, .25], **k) for s in (-1, 1)]
    if name == "Two": [ball(.15, HR, (s * .36, .16, 1.12), (1, 1, 1.15), 20, **k) for s in (-1, 1)]; ball(.17, HR, (.12, -.24, 1.5), (1.3, .7, .5), 20, **k)
    lathe([(.3, 1.52), (.315, 1.54), (.31, 1.78), (.29, 1.8)], WHITE, seg=72, pleat=.012, **k)
    hat = [ball(r, WHITE, p, None, 24, **k) for r, p in [(.33, (0, 0, 2.02))] + [(.23, (.26 * math.cos(a), .26 * math.sin(a), 1.98 + .04 * (i % 2))) for i, a in enumerate(j * 6.283 / 7 for j in range(7))]]
    bpy.context.view_layer.update(); bpy.ops.object.select_all(action="DESELECT"); [o.select_set(True) for o in hat]; bpy.context.view_layer.objects.active = hat[0]; bpy.ops.object.join(); rm = hat[0].modifiers.new("r", "REMESH"); rm.mode = "VOXEL"; rm.voxel_size = .022; rm.use_smooth_shade = True; sm = hat[0].modifiers.new("s", "SMOOTH"); sm.factor = .6; sm.iterations = 14
    for s in (-1, 1): tube([(s * .27, .0, .84), (s * .44, -.08, .72), (s * .38, -.34, .7)], .095, WHITE, taper=[1.05, 1, .85], **k); ring(.075, .018, CL, (s * .375, -.36, .7), rot=(math.pi / 2, 0, s * .2), **k); ball(.095, SK, (s * .33, -.45, .72), (1, 1.05, .85), 24, **k)
    feet = []
    for s in (-1, 1): e = bpy.data.objects.new("foot", None); home.objects.link(e); e.parent = body; e.location = (s * .16, -.04, .12); ball(.13, BLACK, (0, -.05, -.03), (.85, 1.45, .7), 24, parent=e); lathe([(.1, 0), (.11, .16)], mat("trousers", 0x2C3440, .8, bump=(30, .1)), (0, .02, -.01), 24, parent=e); feet.append(e)
    hand = show("", (0, -.58, .72), body); return root, body, feet, hand
CH = {"One": chef("One", 0x1558D6, 0x8A5030, 0x6E3A1E), "Two": chef("Two", 0xDB2A24, 0xF3B48C, 0xE8606A)}
onst = {i: show("", (s["x"], s["z"], TOP + (.055 if s["k"] == "board" else .045 if s["k"] == "hob" else .002))) for i, s in ids.items()}
# steam: soft puffs that face the camera
sm = bpy.data.materials.new("steam"); sm.use_nodes = True; t = sm.node_tree; t.nodes.clear(); N = t.nodes.new; L = t.links.new; o_ = N("ShaderNodeOutputMaterial"); mx = N("ShaderNodeMixShader"); em = N("ShaderNodeEmission"); em.inputs["Color"].default_value = (1, .97, .93, 1); em.inputs["Strength"].default_value = .75; tr = N("ShaderNodeBsdfTransparent"); tc = N("ShaderNodeTexCoord"); gr = N("ShaderNodeTexGradient"); gr.gradient_type = "SPHERICAL"; no = N("ShaderNodeTexNoise"); no.inputs["Scale"].default_value = 2.4; no.inputs["Detail"].default_value = 4; oi = N("ShaderNodeObjectInfo"); ad = N("ShaderNodeVectorMath"); L(tc.outputs["Object"], gr.inputs[0]); L(tc.outputs["Object"], ad.inputs[0]); L(oi.outputs["Location"], ad.inputs[1]); L(ad.outputs[0], no.inputs["Vector"])
m1 = N("ShaderNodeMath"); m1.operation = "MULTIPLY"; L(gr.outputs["Fac"], m1.inputs[0]); L(no.outputs["Fac"], m1.inputs[1]); m2 = N("ShaderNodeMath"); m2.operation = "MULTIPLY"; L(m1.outputs[0], m2.inputs[0]); L(oi.outputs["Alpha"], m2.inputs[1]); L(m2.outputs[0], mx.inputs[0]); L(tr.outputs[0], mx.inputs[1]); L(em.outputs[0], mx.inputs[2]); L(mx.outputs[0], o_.inputs["Surface"])
steam = {i: [put(mesh("steam", [(-1, -1, 0), (1, -1, 0), (1, 1, 0), (-1, 1, 0)], [(0, 1, 2, 3)]), sm, (0, 0, -40), smooth=False) for _ in range(6)] for i, s in ids.items() if s["k"] == "hob"}
for v in steam.values():
    for p in v: p.visible_shadow = False

# ---------------------------------------------------------------- light, camera, renderer
sun = bpy.data.lights.new("sun", "SUN"); sun.energy = 4.4; sun.color = lin(0xFFEBC8)[:3]; sun.angle = math.radians(5); so = put(bpy.data.objects.new("sun", sun), None); so.rotation_euler = Vector((-.32, .42, -1)).to_track_quat("-Z", "Y").to_euler()
fill = bpy.data.lights.new("fill", "AREA"); fill.energy = 900; fill.size = 16; fill.color = lin(0xD5E6FF)[:3]; fo = put(bpy.data.objects.new("fill", fill), None, (4, -8, 16)); fo.rotation_euler = (Vector((12, 5, 0)) - fo.location).to_track_quat("-Z", "Y").to_euler()
w = bpy.data.worlds.new("w"); S.world = w; w.use_nodes = True; bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND"); tc = w.node_tree.nodes.new("ShaderNodeTexCoord"); sx = w.node_tree.nodes.new("ShaderNodeSeparateXYZ"); rp = w.node_tree.nodes.new("ShaderNodeValToRGB"); w.node_tree.links.new(tc.outputs["Generated"], sx.inputs[0]); w.node_tree.links.new(sx.outputs["Z"], rp.inputs["Fac"]); w.node_tree.links.new(rp.outputs["Color"], bg.inputs["Color"]); rp.color_ramp.elements[0].color = lin(0xE9C9A6); rp.color_ramp.elements[1].color = lin(0x7FA6C4); rp.color_ramp.elements[1].position = .5; bg.inputs["Strength"].default_value = .42
cam = bpy.data.cameras.new("cam"); co = put(bpy.data.objects.new("cam", cam), None); S.camera = co; cam.sensor_fit = "VERTICAL"; cam.dof.use_dof = True; cam.dof.aperture_fstop = 1.4
S.render.resolution_x, S.render.resolution_y, S.render.resolution_percentage = 1920, 1080, SCALE; S.render.image_settings.file_format = "JPEG"; S.render.image_settings.quality = 95; S.render.use_persistent_data = True
S.view_settings.view_transform = "AgX"; S.view_settings.look = "AgX - Punchy"; S.view_settings.exposure = .55
if ENGINE == "cycles":
    import addon_utils; addon_utils.enable("cycles"); S.render.engine = "CYCLES"; p = bpy.context.preferences.addons["cycles"].preferences; p.compute_device_type = "METAL"; p.get_devices()
    for d in p.devices: d.use = d.type == "METAL"
    S.cycles.device = "GPU"; S.cycles.samples = SAMPLES; S.cycles.use_adaptive_sampling = True; S.cycles.adaptive_threshold = .03; S.cycles.use_denoising = True; S.cycles.denoiser = "OPENIMAGEDENOISE"; S.cycles.max_bounces = 6; S.cycles.diffuse_bounces = 3; S.cycles.glossy_bounces = 3; S.cycles.transparent_max_bounces = 16; S.cycles.caustics_reflective = False; S.cycles.caustics_refractive = False; S.cycles.sample_clamp_indirect = 4; S.render.use_motion_blur = False
else:
    S.eevee.taa_render_samples = SAMPLES; S.eevee.use_raytracing = True; S.eevee.use_shadows = True

def sk(p): return Vector((p[0], -p[2], p[1]))
def apply(f, n):
    co.location = sk(f["cam"]); co.rotation_euler = sk(f["dir"]).to_track_quat("-Z", "Y").to_euler(); cam.angle_y = math.radians(f["fov"])
    P = [Vector((c["p"][0], -c["p"][1], .8)) for c in f["chefs"].values()]; fwd = sk(f["dir"]).normalized(); mid = sum(P, Vector()) / len(P); cam.dof.focus_distance = .5 * (mid - co.location).dot(fwd) + .5 * (Vector((12, 5, .5)) - co.location).dot(fwd)
    for k, c in f["chefs"].items():
        root, body, feet, hand = CH[k]; root.location = (c["p"][0], -c["p"][1], 0); body.rotation_euler = (c["lean"], 0, c["yaw"]); body.rotation_mode = "XYZ"; body.location.z = c["bob"]
        for i, e in enumerate(feet): e.location = ((-.16, .16)[i], -c["feet"][i][1], c["feet"][i][0])
        want = item(c["item"]) if c["item"] else None
        if hand.instance_collection != want: hand.instance_collection = want
    now = {x["s"]: x for x in f["items"]}
    for i, e in onst.items():
        x = now.get(i); want = item(x["i"]) if x and x["i"] and x["i"].partition(":")[0] not in ("dirty", "other") else None
        if e.instance_collection != want: e.instance_collection = want
        if i in flames:
            on = bool(x and x["i"].startswith("pot") and x["cook"] > 0)
            for j, q in enumerate(flames[i]): q.hide_render = not on; q.scale.z = .8 + .35 * math.sin(f["t"] * 31 + j * 2.1)
            for j, q in enumerate(steam[i]):
                a = (f["t"] * .42 + j / 6) % 1; q.hide_render = not on; q.location = (ids[i]["x"] + .16 * math.sin(a * 5 + j * 1.7), ids[i]["z"] + .08 * math.cos(a * 4 + j), TOP + .5 + a * 1.5); q.scale = [.22 + .42 * a] * 3; q.rotation_euler = co.rotation_euler; q.color = (1, 1, 1, .95 * math.sin(a * math.pi) ** .8)
    for e, z, ph, sp, wv in folk: e.location.z = z + abs(math.sin(f["t"] * sp + ph)) * .09; e.rotation_euler.x = .05 * math.sin(f["t"] * sp + ph)
    WAVE.inputs["W"].default_value = f["t"] * .22
if PART == "icons": # the food on its own, for the order cards
    for o in home.objects: o.hide_render = o.type != "LIGHT"
    for o in (WAVE,): pass
    S.render.film_transparent = True; S.render.image_settings.file_format = "PNG"; S.render.image_settings.color_mode = "RGBA"; S.render.resolution_x = S.render.resolution_y = 320; S.render.resolution_percentage = 100; cam.dof.use_dof = False; os.makedirs(OUT, exist_ok=True)
    for n, k in (("sushi", "plate:fish+nori+rice"), ("nori", "seaweed:"), ("rice", "rice:"), ("fish", "fish:")):
        e = show(k, (12, 5, 30)); co.location = (12, 3.6, 31.7); co.rotation_euler = (Vector((12, 5, 30.08)) - co.location).to_track_quat("-Z", "Y").to_euler(); cam.angle_y = math.radians(29); S.render.filepath = os.path.join(OUT, n + ".png"); bpy.ops.render.render(write_still=True); bpy.data.objects.remove(e)
    sys.exit()
if PART == "project": # a file to open and play: the whole round as keyframes, seen through the camera
    F = D["replay"]; S.frame_start, S.frame_end = 1, len(F); S.render.fps = 30; hold = {}; seen = {}
    def variant(slot, key, at, parent):
        if (slot, key) not in hold: e = show(key, at, parent); e.name = f"{slot} {key}"; hold[slot, key] = e; e.hide_viewport = e.hide_render = True; e.keyframe_insert("hide_viewport", frame=0); e.keyframe_insert("hide_render", frame=0)
        return hold[slot, key]
    def shown(slot, key, at, parent, n):
        if seen.get(slot) == key: return
        for k, on in ((seen.get(slot), False), (key, True)):
            if k: e = variant(slot, k, at, parent); e.hide_viewport = e.hide_render = not on; e.keyframe_insert("hide_viewport", frame=n); e.keyframe_insert("hide_render", frame=n)
        seen[slot] = key
    for m, f in enumerate(F):
        n = m + 1; apply(f, m); co.rotation_mode = "XYZ"; co.keyframe_insert("location", frame=n); co.keyframe_insert("rotation_euler", frame=n); cam.keyframe_insert("lens", frame=n); cam.dof.keyframe_insert("focus_distance", frame=n); WAVE.inputs["W"].keyframe_insert("default_value", frame=n)
        for name, c in f["chefs"].items():
            root, body, feet, hand = CH[name]; root.keyframe_insert("location", frame=n); body.keyframe_insert("location", frame=n)
            y = body.rotation_euler.z; o = seen.get("yaw " + name, y); y = o + (y - o + math.pi) % (2 * math.pi) - math.pi; seen["yaw " + name] = y; body.rotation_euler.z = y; body.keyframe_insert("rotation_euler", frame=n); [e.keyframe_insert("location", frame=n) for e in feet]; shown("hand " + name, c["item"], (0, -.58, .72), body, n)
        now = {x["s"]: x["i"] for x in f["items"]}
        for i, e in onst.items(): k = now.get(i, ""); shown(f"station {i}", "" if k.partition(":")[0] in ("dirty", "other") else k, e.location, None, n)
        if m % 3 == 0:
            for e, *_ in folk: e.keyframe_insert("location", frame=n); e.keyframe_insert("rotation_euler", frame=n)
        for i in flames:
            on = not flames[i][0].hide_render
            if seen.get(("fire", i)) != on: seen["fire", i] = on; [(setattr(q, "hide_viewport", not on), q.keyframe_insert("hide_viewport", frame=n), q.keyframe_insert("hide_render", frame=n)) for q in flames[i] + steam[i]]
            [(q.keyframe_insert("location", frame=n), q.keyframe_insert("scale", frame=n), q.keyframe_insert("rotation_euler", frame=n), q.keyframe_insert("color", frame=n)) for q in steam[i]]
    for e in list(onst.values()) + [c[3] for c in CH.values()]: bpy.data.objects.remove(e)
    S.frame_set(330)
    for sc in bpy.data.screens:
        for ar in sc.areas:
            for sp in ar.spaces:
                if sp.type == "VIEW_3D": sp.region_3d.view_perspective = "CAMERA"; sp.shading.type = "RENDERED"; sp.overlay.show_overlays = False; sp.lens = 50
    S.eevee.taa_samples = 16; bpy.ops.file.pack_all() if bpy.data.images else None; bpy.ops.wm.save_as_mainfile(filepath=OUT, compress=True); print("SAVED", OUT, len(bpy.data.objects), "objects"); sys.exit()
os.makedirs(OUT, exist_ok=True); began = time.time(); done = 0
for n in range(F0, min(F1, len(D[PART])), STEP):
    path = os.path.join(OUT, f"{n:04d}.jpg")
    if os.path.exists(path) and os.path.getsize(path) > 0: continue
    apply(D[PART][n], n); bpy.context.view_layer.update(); S.render.filepath = path; bpy.ops.render.render(write_still=True); done += 1
    if done % 10 == 1: print(f"FRAME {PART} {n} {(time.time() - began) / done:.2f} s each", flush=True)
if "SAVE" in os.environ: bpy.ops.wm.save_as_mainfile(filepath=os.environ["SAVE"])

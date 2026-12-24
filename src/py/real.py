# What Real can do beyond Blender. The steps are the same as in the build tool and run after the script.
import _real
_steps = []
def _plain(v):
    if hasattr(v, 'location') and hasattr(v, 'name'): return v.name
    if isinstance(v, (str, int, float, bool)) or v is None: return v
    if isinstance(v, dict): return {k: _plain(x) for k, x in v.items()}
    return [_plain(x) for x in v]
def step(op, **k): _steps.append({'op': op, **{a: _plain(b) for a, b in k.items()}})
def proportions(thing):
    """Real measurements in meters of a car, person, animal, chair or house."""
    return _real.call('proportions', str(thing))
def __getattr__(n):
    if n.startswith('__'): raise AttributeError(n)
    def f(object=None, **k): step(n, **({'object': object} if object is not None else {}), **k)
    return f

# ---------------------------------------------------------------- Details that lie on a surface
# Everything here is drawn flat and then laid onto a finished shape, curved or not.
# side: where to look at the shape from. '-Y' is the front, '+Y' the back, '+X' and '-X' the sides, '+Z' the top, or any direction such as (1, -1, 0).
#   Points are (x, z) for the front and back, (y, z) for the sides and (x, y) for the top. For a slanted direction the first number runs along the horizontal.
# around=(x, y): wrap details around an upright axis instead. Points are (degrees, z); 0 degrees faces the front and 90 faces +X.
import bpy, bmesh, math
from mathutils import Vector, Matrix
class Surface:
    """A shape to put details on. Make one and use it for many details; make a new one after changing the shape."""
    def __init__(self, *objects):
        v, f = [], []
        for o in objects:
            b = o._evaluated_bm(); b._index(); m = o.matrix_world; n = len(v); v += [m @ x.co for x in b.verts]; f += [[n + x.index for x in q.verts] for q in b.faces]
        self.lo = Vector([min(p[i] for p in v) for i in range(3)]); self.hi = Vector([max(p[i] for p in v) for i in range(3)])
        self._id = _real.call('skin', {'mesh': {'v': [x for p in v for x in p], 'f': f}})
    def hits(self, pts, side='-Y', around=None):
        """[(point, normal)] on the surface for flat points. Where there is nothing, the closest hit is carried on."""
        far = (self.hi - self.lo).length + 1; mid = (self.lo + self.hi) / 2; rays = []
        if around is None:
            d = Vector({'X': (1, 0, 0), 'Y': (0, 1, 0), 'Z': (0, 0, 1)}[side[-1]]) * (-1 if side[0] == '-' else 1) if isinstance(side, str) else Vector(side).normalized()
            if abs(d.z) > 0.99: u, w = Vector((1, 0, 0)), Vector((0, 1, 0))
            else:
                u = Vector((d.y, -d.x, 0)).normalized(); u = -u if (u.x if abs(u.x) > abs(u.y) else u.y) < 0 else u; w = d.cross(u); w = -w if w.z < 0 else w
            b = d * (mid.dot(d) + far); rays = [[list(b + u * p[0] + w * p[1]), list(-d)] for p in pts]
        else:
            for p in pts: a = math.radians(p[0]); d = Vector((math.sin(a), -math.cos(a), 0)); rays.append([[around[0] + d.x * far, around[1] + d.y * far, p[1]], list(-d)])
        r = [(Vector(h[0]), Vector(h[1])) if h else None for h in _real.call('rays', {'skin': self._id, 'rays': rays})]
        ok = [i for i, h in enumerate(r) if h]
        if not ok: raise ValueError('none of these points lie over the shape when seen from %s' % (side if around is None else 'around %s' % (tuple(around),)))
        for i, h in enumerate(r):
            if not h:
                j = min(ok, key=lambda j: (pts[j][0] - pts[i][0]) ** 2 + (pts[j][1] - pts[i][1]) ** 2); q, n = r[j]; e, s = Vector(rays[i][0]), Vector(rays[i][1]).normalized(); r[i] = (e + s * (q - e).dot(s), n)
        return r
    def at(self, u, v, side='-Y', lift=0.0, around=None): p, n = self.hits([(u, v)], side, around)[0]; return p + n * lift
def surface(*objects): return Surface(*objects)
def _on(o): return o if isinstance(o, Surface) else Surface(o)
def rounded(width, height, radius=0.0, at=(0, 0), steps=5):
    """Outline of a rectangle with round corners."""
    w, h = width / 2, height / 2; r = min(radius, w, h)
    if r <= 0: return [(at[0] + x * w, at[1] + y * h) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    return [(at[0] + sx * (w - r) + r * math.cos(a), at[1] + sy * (h - r) + r * math.sin(a)) for sx, sy, s in ((-1, -1, 2), (1, -1, 3), (1, 1, 0), (-1, 1, 1)) for a in [(s + i / steps) * math.pi / 2 for i in range(steps + 1)]]
def circle(radius, at=(0, 0), steps=32, squash=1.0): return [(at[0] + radius * math.cos(2 * math.pi * i / steps), at[1] + radius * squash * math.sin(2 * math.pi * i / steps)) for i in range(steps)]
def curve(points, steps=8, closed=False):
    """A smooth line through points, flat or in space."""
    p = [Vector(tuple(q) + (0,) * (3 - len(q))) for q in points]; k, o, two = len(p), [], len(points[0]) == 2
    g = lambda i: p[i % k] if closed else p[max(0, min(k - 1, i))]
    for i in range(k if closed else k - 1):
        a, b, c, d = g(i - 1), g(i), g(i + 1), g(i + 2)
        for j in range(steps): t = j / steps; o.append((b * 2 + (c - a) * t + (a * 2 - b * 5 + c * 4 - d) * t * t + (b * 3 - a - c * 3 + d) * t ** 3) * .5)
    if not closed: o.append(p[-1])
    return [(q.x, q.y) for q in o] if two else o
def _fine(pts, step, closed):
    o = []
    for i in range(len(pts) if closed else len(pts) - 1):
        a, b = pts[i], pts[(i + 1) % len(pts)]; n = max(1, int(math.ceil(math.hypot(b[0] - a[0], b[1] - a[1]) / step - 1e-6))); o += [(a[0] + (b[0] - a[0]) * j / n, a[1] + (b[1] - a[1]) * j / n) for j in range(n)]
    return o if closed else o + [tuple(pts[-1])]
def _object(name, bm, material, bevel=0.0, smooth=40):
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free(); o = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(o)
    for m in (material if isinstance(material, (list, tuple)) else [material]):
        if m is not None: me.materials.append(m)
    me.shade_smooth(); me.set_sharp_from_angle(angle=math.radians(smooth))
    if bevel: b = o.modifiers.new('Bevel', 'BEVEL'); b.width = bevel; b.segments = 2; b.limit_method = 'ANGLE'; b.angle_limit = math.radians(50)
    return o
def _clip(p, k, v, up):
    o = []
    for i in range(len(p)):
        a, b = p[i], p[(i + 1) % len(p)]; x, y = (a[k] - v) * up, (b[k] - v) * up
        if x >= 0: o.append(a)
        if (x > 0) != (y > 0) and x != 0 and y != 0: t = x / (x - y); q = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]; q[k] = v; o.append(tuple(q))
    return o
def _cells(outline, nu, nv):
    # The outline cut into small cells, so it can follow a curve.
    us, vs = [p[0] for p in outline], [p[1] for p in outline]; u0, u1, v0, v1 = min(us), max(us), min(vs), max(vs); out = []
    for i in range(nu):
        s = _clip(outline, 0, u0 + (u1 - u0) * i / nu, 1) if i else outline; s = _clip(s, 0, u0 + (u1 - u0) * (i + 1) / nu, -1) if i < nu - 1 else s
        for j in range(nv):
            c = _clip(s, 1, v0 + (v1 - v0) * j / nv, 1) if j else s; c = _clip(c, 1, v0 + (v1 - v0) * (j + 1) / nv, -1) if j < nv - 1 else c
            if len(c) > 2: out.append(c)
    return out
def panel(on, outline, side='-Y', lift=0.004, sink=0.01, material=None, name='Panel', bevel=0.0, around=None, holes=(), cells=None):
    """A plate with any outline that follows the surface: badges, lamps, plates, pads, hatches, windows. lift: how far it stands out, sink: how far it goes in."""
    s = _on(on); outline = [tuple(p) for p in outline]; k = 57.3 / 0.9 if around else 1; w = (max(p[0] for p in outline) - min(p[0] for p in outline)) / k; h = max(p[1] for p in outline) - min(p[1] for p in outline)
    c = 0.05 if min(w, h) > 0.05 else 0.06; nu, nv = cells or (max(1, min(40, int(math.ceil(w / c)))), max(1, min(40, int(math.ceil(h / c)))))
    ids, pts, fs = {}, [], []
    for q in _cells(outline, nu, nv):
        f = []
        for p in q:
            key = (round(p[0], 5), round(p[1], 5))
            if key not in ids: ids[key] = len(pts); pts.append(key)
            if ids[key] not in f: f.append(ids[key])
        if len(f) > 2: fs.append(f)
    hit = s.hits(pts, side, around); bm = bmesh.new(); A = [bm.verts.new(p + n * lift) for p, n in hit]; B = [bm.verts.new(p - n * sink) for p, n in hit]; n = {}
    for f in fs:
        for i in range(len(f)): n[(f[i], f[(i + 1) % len(f)])] = 1
        bm.faces.new([A[i] for i in f]); bm.faces.new([B[i] for i in f[::-1]])
    for a, b in n:
        if (b, a) not in n: bm.faces.new((A[a], B[a], B[b], A[b]))
    return _object(name, bm, material, bevel)
def seam(on, points, side='-Y', width=0.005, material=None, name='Seam', closed=False, around=None, lift=0.0008, step=0.04):
    """A thin gap line along the surface: doors, hoods, hatches, plates of armor, planks."""
    s = _on(on); p = _fine([tuple(q) for q in points], step * (57 if around else 1), closed); h = s.hits(p, side, around); bm = bmesh.new(); L, R = [], []; n = len(h)
    for i, (q, m) in enumerate(h):
        a, b = h[(i - 1) % n if closed else max(0, i - 1)][0], h[(i + 1) % n if closed else min(n - 1, i + 1)][0]; t = (b - a).cross(m).normalized() * width / 2; L.append(bm.verts.new(q + m * lift + t)); R.append(bm.verts.new(q + m * lift - t))
    for i in range(n if closed else n - 1): j = (i + 1) % n; bm.faces.new((L[i], L[j], R[j], R[i]))
    # One-sided strips have to face outwards.
    f = bm.faces[:][0] if n > 1 else None; o = None
    bm.normal_update()
    if f and f.normal.dot(h[0][1]) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces[:])
    me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free(); o = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(o)
    if material: me.materials.append(material)
    return o
def trim(on, points, side='-Y', radius=0.005, material=None, name='Trim', closed=False, around=None, lift=None, flat=1.0, step=0.04):
    """A round strip along the surface: chrome lines, frames, piping, cables, rails. flat below 1 presses it flatter."""
    s = _on(on); h = s.hits(_fine([tuple(q) for q in points], step * (57 if around else 1), closed), side, around); lift = radius * 0.3 * flat if lift is None else lift; bm = bmesh.new(); rows = []; n = len(h)
    for i, (q, m) in enumerate(h):
        a, b = h[(i - 1) % n if closed else max(0, i - 1)][0], h[(i + 1) % n if closed else min(n - 1, i + 1)][0]; t = (b - a).cross(m).normalized() * radius; rows.append([bm.verts.new(q + m * (lift + radius * flat * math.sin(x)) + t * math.cos(x)) for x in [math.pi / 4 * k for k in range(8)]])
    for i in range(n if closed else n - 1):
        a, b = rows[i], rows[(i + 1) % n]
        for k in range(8): j = (k + 1) % 8; bm.faces.new((a[k], a[j], b[j], b[k]))
    if not closed: bm.faces.new(rows[0]); bm.faces.new(rows[-1][::-1])
    return _object(name, bm, material, 0, 60)
def _spans(outline, k, v):
    # Where a straight line at v runs inside an outline.
    x = []
    for i in range(len(outline)):
        a, b = outline[i], outline[(i + 1) % len(outline)]
        if (a[k] > v) != (b[k] > v): x.append(a[1 - k] + (b[1 - k] - a[1 - k]) * (v - a[k]) / (b[k] - a[k]))
    x.sort(); return list(zip(x[::2], x[1::2]))
def grille(on, outline, side='-Y', pattern='mesh', gap=0.03, bar=0.006, depth=0.012, material=None, back=None, frame=None, frame_radius=0.008, name='Grille', around=None):
    """An opening with bars in it. pattern: 'mesh', 'bars' (lying), 'slats' (standing), 'diamond' or 'honeycomb'. Returns its parts."""
    s = _on(on); k = 57.3 / 0.9 if around else 1; us, vs = [p[0] for p in outline], [p[1] for p in outline]; u0, u1, v0, v1 = min(us), max(us), min(vs), max(vs); lines = []
    def across(a, slope):
        # Slanted lines, found by leaning the outline over.
        q = [(p[0] - (p[1] - v0) * slope * k, p[1]) for p in outline]; lo, hi = min(p[0] for p in q), max(p[0] for p in q); n = max(1, int(round((hi - lo) / (gap * k))))
        for i in range(1, n):
            x = lo + (hi - lo) * i / n
            for c, d in _spans(q, 0, x): lines.append([(x + (c - v0) * slope * k, c), (x + (d - v0) * slope * k, d)])
    if pattern in ('mesh', 'bars'):
        n = max(1, int(round((v1 - v0) / gap)))
        for i in range(1, n): v = v0 + (v1 - v0) * i / n; lines += [[(a, v), (b, v)] for a, b in _spans(outline, 1, v)]
    if pattern in ('mesh', 'slats'): across(0, 0)
    if pattern == 'diamond': across(0, 0.8); across(0, -0.8)
    if pattern == 'honeycomb':
        r = gap / 1.732; j = 0; v = v0; inside = lambda p: any(a <= p[0] <= b for a, b in _spans(outline, 1, p[1]))
        while v < v1 + r:
            u = u0 + (gap * k / 2 if j % 2 else 0)
            while u < u1 + gap * k:
                q = [(u + r * k * math.sin(math.radians(60 * i)), v + r * math.cos(math.radians(60 * i))) for i in range(4)]
                lines += [[a, b] for a, b in zip(q, q[1:]) if inside(a) and inside(b)]; u += gap * k
            v += r * 1.5; j += 1
    pts, cut = [], []
    for a, b in lines: q = _fine([a, b], 0.05 * k, False); cut.append((len(pts), len(q))); pts += q
    out = [panel(s, outline, side, 0.001, 0.004, back, name + ' Back', 0, around)]
    if pts:
        h = s.hits(pts, side, around); bm = bmesh.new()
        for st, n in cut:
            l = h[st:st + n]; rows = []
            for i, (p, m) in enumerate(l):
                t = (l[min(n - 1, i + 1)][0] - l[max(0, i - 1)][0]).cross(m).normalized() * bar / 2; rows.append([bm.verts.new(p + m * y + t * x) for x, y in ((-1, 0), (-1, depth * .8), (-.5, depth), (.5, depth), (1, depth * .8), (1, 0))])
            for a, b in zip(rows, rows[1:]):
                for i in range(6): j = (i + 1) % 6; bm.faces.new((a[i], a[j], b[j], b[i]))
            bm.faces.new(rows[0]); bm.faces.new(rows[-1][::-1])
        out.append(_object(name + ' Bars', bm, material))
    if frame: out.append(trim(s, outline, side, frame_radius, frame, name + ' Frame', True, around))
    return out
def vent(on, outline, side='-Y', slats=5, material=None, back=None, depth=0.014, name='Vent', around=None):
    """A dark opening with tilted slats, for cooling, gills and machines."""
    s = _on(on); vs = [p[1] for p in outline]; v0, v1 = min(vs), max(vs); out = [panel(s, outline, side, 0.001, 0.004, back, name + ' Back', 0, around)]; h_ = (v1 - v0) / slats; bm = bmesh.new()
    for i in range(slats):
        v = v0 + (i + .5) * h_
        for a, b in _spans(outline, 1, v):
            q = _fine([(a, v), (b, v)], 0.04 * (57 if around else 1), False); h = s.hits(q, side, around); up = (h[0][1].cross(h[-1][0] - h[0][0])).normalized(); up = up if up.z >= 0 else -up; rows = [[bm.verts.new(p + n * y + up * x * h_) for x, y in ((.30, .0005), (-.28, depth), (-.40, depth * .85), (.12, .0005))] for p, n in h]
            for a_, b_ in zip(rows, rows[1:]):
                for k in range(4): j = (k + 1) % 4; bm.faces.new((a_[k], a_[j], b_[j], b_[k]))
            bm.faces.new(rows[0]); bm.faces.new(rows[-1][::-1])
    out.append(_object(name + ' Slats', bm, material)); return out
def bolts(on, points, side='-Y', size=0.012, material=None, kind='hex', name='Bolts', around=None):
    """Bolt heads, rivets ('round') or screws ('screw') at points, each standing straight up from the surface."""
    s = _on(on); bm = bmesh.new()
    for p, n in s.hits([tuple(q) for q in points], side, around):
        M = Matrix.Translation(p) @ n.to_track_quat('Z', 'Y').to_matrix().to_4x4()
        if kind == 'round': bmesh.ops.create_uvsphere(bm, u_segments=12, v_segments=6, radius=size / 2, matrix=M @ Matrix.Diagonal((1, 1, .6, 1)))
        else:
            bmesh.ops.create_cone(bm, cap_ends=True, segments=20, radius1=size * .62, radius2=size * .6, depth=size * .16, matrix=M @ Matrix.Translation((0, 0, size * .08))); bmesh.ops.create_cone(bm, cap_ends=True, segments=6 if kind == 'hex' else 16, radius1=size * .5, radius2=size * .42, depth=size * .4, matrix=M @ Matrix.Translation((0, 0, size * .34)))
    return _object(name, bm, material, 0, 25)
def letters(on, text, at, side='-Y', size=0.06, material=None, lift=0.003, name='Letters', around=None):
    """Raised letters on a surface, such as a plate, a badge or a sign."""
    s = _on(on); (p, n), (q, _) = s.hits([at, (at[0] + (1 if around else .01), at[1])], side, around); x = (q - p).normalized(); up = n.cross(x)
    if up.z < 0: x, up = -x, -up
    c = bpy.data.curves.new(name, 'FONT'); c.body = text; c.size = size; c.extrude = lift; c.align_x = 'CENTER'; c.align_y = 'CENTER'; o = bpy.data.objects.new(name, c); bpy.context.collection.objects.link(o)
    if material: c.materials.append(material)
    M = Matrix((x, up, x.cross(up))).transposed().to_4x4(); M.translation = p + n * lift * .5; o.matrix_world = M; return o
def wheel(name, at, side=1, diameter=0.7, width=0.24, rim=0.5, spokes=10, pairs=True, materials=(), brakes=True, holes=5):
    """A road wheel with grooved tire, dished alloy rim, spokes, nuts, valve, drilled disc and caliper. side: 1 when its outside faces +X, -1 for -X. materials: tire, alloy, dark, disc, caliper."""
    m = list(materials) + [None] * 5; bm = bmesh.new(); R, r, w = diameter / 2, rim / 2, width / 2; f = w * .86; pi = math.pi; tau = 2 * pi
    def lathe(prof, mat, n=72, bad=()):
        rows = [[bm.verts.new((x, q * math.cos(tau * i / n), q * math.sin(tau * i / n))) for i in range(n)] for x, q in prof]; o = []
        for a, b in zip(rows, rows[1:] + ([rows[0]] if bad == 'ring' else [])):
            for i in range(n): j = (i + 1) % n; q = bm.faces.new((a[i], a[j], b[j], b[i])); q.material_index = mat
        if bad != 'ring': [setattr(bm.faces.new(x), 'material_index', mat) for x in (rows[0], rows[-1][::-1])]
        return rows
    h = R - r; g = [(-w * .74, r - .004), (-w * .90, r + .010), (-w * .99, r + h * .34), (-w * 1.0, r + h * .52), (-w * .955, R - h * .20), (-w * .86, R - h * .055), (-w * .76, R - .0035)]
    tread = []
    for c in (-.50, -.17, .17, .50): c *= w; e = w * .045; tread += [(c - e, R), (c - e * .8, R - .009), (c + e * .8, R - .009), (c + e, R)]
    lathe(g + tread + [(-x, y) for x, y in g[::-1]] + [(w * .70, r - .012), (-w * .70, r - .012)], 0, 80, 'ring')
    for s in (-1, 1):                              # cuts across the shoulders
        for i in range(60): bmesh.ops.create_cube(bm, size=1, matrix=Matrix.Rotation(tau * (i + (s > 0) * .5) / 60, 4, 'X') @ Matrix.Translation((s * w * .80, 0, R - .0055)) @ Matrix.Rotation(s * .30, 4, 'Y') @ Matrix.Diagonal((w * .36, R * .075, .009, 1)))
    lathe([(-w * .80, r + .006), (-w * .76, r - .010), (-w * .4, r - .040), (f - .055, r - .040), (f - .020, r - .030), (f - .006, r - .018), (f + .002, r - .013), (f + .006, r - .003), (f + .001, r + .008), (f - .010, r + .006), (f - .012, r - .008), (f - .06, r - .030), (-w * .4, r - .032), (-w * .72, r - .002)], 1, 80, 'ring')
    n = spokes; hub = max(.044, r * .22)
    for i in range(n):
        for s in ((-1, 1) if pairs else (0,)):
            c0, c1 = s * hub * .20, s * r * .155; a0, a1 = (hub * .15, r * .050) if pairs else (hub * .32, r * .085); M = Matrix.Rotation(tau * i / n, 4, 'X'); rows = []
            for t in (0, .35, .7, 1):
                q = hub * .8 + (r - .026 - hub * .8) * t; y = c0 + (c1 - c0) * t; a = a0 + (a1 - a0) * t * t; x = f - .020 + .014 * t * t; d = .034 - .010 * t
                rows.append([bm.verts.new(M @ Vector(p)) for p in ((x - d, y - a * .7, q), (x - .007, y - a, q), (x, y - a * .72, q), (x, y + a * .72, q), (x - .007, y + a, q), (x - d, y + a * .7, q))])
            for a, b in zip(rows, rows[1:]):
                for k in range(6): j = (k + 1) % 6; q = bm.faces.new((a[k], a[j], b[j], b[k])); q.material_index = 1 if k in (1, 2, 3) else 2
            for q in (rows[0], rows[-1][::-1]): bm.faces.new(q).material_index = 2
    lathe([(f - .07, hub * 1.05), (f - .030, hub * 1.08), (f - .018, hub * .98), (f - .016, hub * .60), (f - .026, hub * .56), (f - .026, .001)], 1, 40)
    lathe([(f - .030, hub * .50), (f - .012, hub * .50), (f - .008, hub * .44), (f - .007, .001)], 2, 32); lathe([(f - .010, hub * .30), (f - .005, hub * .29), (f - .005, .001)], 1, 24)
    def add(mat, before): [setattr(q, 'material_index', mat) for q in bm.faces[:][before:]]
    k = len(bm.faces)
    for i in range(holes): bmesh.ops.create_cone(bm, cap_ends=True, segments=6, radius1=.0095, radius2=.0085, depth=.016, matrix=Matrix.Rotation(tau * (i + .5) / holes, 4, 'X') @ Matrix.Translation((f - .013, 0, hub * .79)) @ Matrix.Rotation(pi / 2, 4, 'Y'))
    add(3, k); k = len(bm.faces); bmesh.ops.create_cone(bm, cap_ends=True, segments=10, radius1=.0045, radius2=.0035, depth=.035, matrix=Matrix.Rotation(.3, 4, 'X') @ Matrix.Translation((f - .025, 0, r - .045)) @ Matrix.Rotation(pi / 2, 4, 'Y')); add(2, k)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); o = _object(name, bm, m[:4], 0, 35); out = [o]
    if brakes:
        d = r * .74; bm = bmesh.new(); k = 0
        for x0 in (f - .118, f - .100):
            for q in ([(x0, d * .46), (x0, d), (x0 + .009, d), (x0 + .009, d * .46)],):
                n = 64; rows = [[bm.verts.new((x, z * math.cos(tau * i / n), z * math.sin(tau * i / n))) for i in range(n)] for x, z in q]
                for a, b in zip(rows, rows[1:] + [rows[0]]):
                    for i in range(n): bm.faces.new((a[i], a[(i + 1) % n], b[(i + 1) % n], b[i]))
        for i in range(36):
            for q in range(2): k = len(bm.faces); bmesh.ops.create_cone(bm, cap_ends=True, segments=8, radius1=.004, radius2=.004, depth=.0012, matrix=Matrix.Rotation(tau * (i + q * .33) / 36, 4, 'X') @ Matrix.Translation((f - .0905, 0, d * (.66 + .2 * q))) @ Matrix.Rotation(pi / 2, 4, 'Y')); add(1, k)
        c = _object(name + ' Disc', bm, [m[3], m[2]], 0, 30); out.append(c)
        bm = bmesh.new(); A = [math.radians(125 + 55 * i / 10) for i in range(11)]; q = [(d * .60, a) for a in A] + [(d * 1.10, a) for a in A[::-1]]; a, b = [[bm.verts.new((x, z * math.cos(t), z * math.sin(t))) for z, t in q] for x in (f - .135, f - .070)]; bm.faces.new(a); bm.faces.new(b[::-1]); [bm.faces.new((a[i], b[i], b[(i + 1) % 22], a[(i + 1) % 22])) for i in range(22)]
        out.append(_object(name + ' Caliper', bm, m[4], .006))
    for x in out: x.location = at; x.rotation_euler = (0, 0, 0 if side > 0 else pi)
    return out
def mirrored(*objects, axis='X'):
    """Copies on the other side: everything named, or lists of it."""
    k = {'X': (1, 0, 0), 'Y': (0, 1, 0), 'Z': (0, 0, 1)}[axis]; out = []; bpy.context.view_layer.update()
    for o in objects:
        if isinstance(o, (list, tuple)): out += mirrored(*o, axis=axis); continue
        n = o.copy(); n.data = o.data.copy(); n.name = o.name + ' Other Side'; bpy.context.collection.objects.link(n); n.matrix_world = Matrix.Scale(-1, 4, k) @ o.matrix_world; out.append(n)
    return out

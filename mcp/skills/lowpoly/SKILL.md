---
name: lowpoly
description: Clean low poly and stylized models with few triangles for games, phones and cozy scenes.
---
# Low poly and stylized

1. Flat shading, smooth false, and no Subsurf. Shape comes from the outline, so spend triangles there and none on flat faces.
2. Exaggerate: heads, hands, wheels and roofs 20 to 40 percent bigger, thin things thicker. Straight against curved. Nothing perfectly upright: lean walls 2 to 4 degrees and taper everything.
3. Budgets: a rock 20 to 80 triangles, a tree 100 to 300, a crate 50 to 150, a house 500 to 1,500, a character 800 to 2,500.
4. Circles have 6 to 8 sides on small things, 10 to 12 on big ones.
5. A palette of 6 to 10 flat colors. Give each object two or three tones of the same color, lighter on top. Few textures or none.
6. One clear idea in each object. Detail comes in one or two chunky pieces, such as three planks and one fat nail, not fifty small ones.
7. Break up flatness by nudging points at random, 5 to 10 percent of the size.
8. A warm low sun and soft contrast do half the work. See lighting.
9. check_model afterwards: with so few faces every hole shows.

## Example

A floating island where shape and palette do all the work:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, bmesh, math, random, real
random.seed(12)
M = lambda c, r=1, g=0: real.mat(c, 0, r, g)                  # flat colors, no textures: shape and palette do the work
grass, grass2, sand = M('#7fb65a'), M('#98c865'), M('#ecd49a'); cliff = [M(c) for c in ('#9b7a5e', '#86664d', '#6f5442')]; pine = [M(c) for c in ('#2f6f57', '#3b8463', '#52a071')]; bark = M('#7a5238'); grey = [M(c) for c in ('#8f959c', '#a9aeb2')]; wall = M('#f3e7d0'); roof = M('#d9583f'); roof2 = M('#bf4835'); wood = M('#a8734a'); dark = M('#54402f'); glow = M('#ffd98a', .5, 1.1); water = real.mat('#4bb8c9', 0, .1); foam = M('#e9fbf8'); snow = M('#f7f9fb')
def noise(x, y): return math.sin(x * 1.7 + 1) * math.cos(y * 1.3) * .5 + math.sin(x * .7 - y * 1.1) * .5
def edge(a): return 5.0 + .8 * math.sin(a * 2 + 1) + .45 * math.sin(a * 5) + .25 * math.sin(a * 9 + 2)   # the outline of the island
def flat(name, V, F, mats, pick):
    me = bpy.data.meshes.new(name); me.from_pydata(V, [], F); [me.materials.append(m) for m in mats]; o = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(o)
    for p in me.polygons: p.material_index = pick(p); p.use_smooth = False
    return o
# The island in one mesh: rings from the middle out, then down a cliff to a point. Every vertex nudged, every face flat.
N = 40; V = [(0, 0, 1.0)]; rings = [(.2, 0), (.42, 0), (.62, 0), (.8, 0), (.92, -.02), (1.0, -.3), (.95, -1.0), (.78, -1.9), (.55, -2.8), (.28, -3.7)]
def height(x, y):
    a = math.atan2(y, x); k = math.hypot(x, y) / edge(a); hill = 1.9 * math.exp(-((x + 1.9) ** 2 + (y - 2.0) ** 2) / 2.4); return .78 + .14 * noise(x, y) * (1 - k) + hill - .5 * max(0, k - .7)
for r, z in rings:
    for i in range(N): a = 2 * math.pi * (i + (.5 if rings.index((r, z)) % 2 else 0)) / N; R = edge(a) * r * (1 + (random.uniform(-.09, .09) if z < -.1 else random.uniform(-.02, .02))); x, y = R * math.cos(a), R * math.sin(a); V.append((x, y, height(x, y) if z > -.1 else .55 + z + random.uniform(-.14, .14)))
V.append((.3, -.2, -4.2)); F = [(0, 1 + i, 1 + (i + 1) % N) for i in range(N)]
for r in range(len(rings) - 1):
    for i in range(N): a, b, c, d = 1 + r * N + i, 1 + r * N + (i + 1) % N, 1 + (r + 1) * N + (i + 1) % N, 1 + (r + 1) * N + i; F += [(a, d, c), (a, c, b)] if r % 2 else [(a, d, b), (b, d, c)]
F += [(len(V) - 1, 1 + (len(rings) - 1) * N + (i + 1) % N, 1 + (len(rings) - 1) * N + i) for i in range(N)]
def color(p):
    c = p.center
    if p.normal.z > .45 and c.z > .25: return 5 if c.z > 2.35 else 2 if c.z < .62 else random.choice((0, 0, 1))
    return 3 if c.z > -.4 else 4 if c.z > -1.8 else 6
isl = flat('Island', V, F, [grass, grass2, sand, cliff[0], cliff[1], snow, cliff[2]], color)
def cone(sides, r0, r1, h, at, m, rough=0):
    bm = bmesh.new(); bmesh.ops.create_cone(bm, cap_ends=True, segments=sides, radius1=r0, radius2=max(r1, .001), depth=h); 
    for v in bm.verts: v.co += type(v.co)([random.uniform(-rough, rough) for _ in range(3)])
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=.004); me = bpy.data.meshes.new('c'); bm.to_mesh(me); me.materials.append(m); o = bpy.data.objects.new('c', me); bpy.context.collection.objects.link(o); o.location = at; o.rotation_euler[2] = random.uniform(0, 6); return o
def tree(x, y, s):
    z = height(x, y) - .05; P = [cone(6, .11 * s, .08 * s, .5 * s, (x, y, z + .25 * s), bark)]
    for i, (r, h, c) in enumerate([(.62, .75, .72), (.5, .7, 1.12), (.36, .62, 1.5), (.2, .45, 1.86)]): P.append(cone(8, r * s, .05 * s if i < 3 else 0, h * s, (x + random.uniform(-.02, .02), y, z + c * s), pine[min(i, 2)], .035 * s))
    real.join('Pine', P)
def rock(x, y, s, z=None): o = cone(6, s, s * .55, s * .9, (x, y, (height(x, y) if z is None else z) + s * .3), random.choice(grey), s * .16); o.name = 'Rock'
for x, y, s in [(-3.6, .6, 1.0), (-3.2, -.5, .8), (-4.0, -.4, .65), (-.2, 3.5, 1.05), (.7, 3.1, .8), (1.3, 3.7, .7), (3.3, 2.2, .95), (3.9, 1.5, .7), (-2.9, -2.5, .9), (-2.1, -3.2, .7), (2.9, -2.9, .75)]: tree(x, y, s)
for x, y, s in [(-3.1, 1.5, .34), (-.7, 2.6, .28), (3.4, -.2, .3), (-1.4, -3.7, .22), (-2.6, -1.6, .2)]: rock(x, y, s)
# House: walls, a roof that hangs over, a chimney with smoke, lit windows, a path of slabs.
hx, hy, hz = .5, .7, .78; P = [real.box('b', (2.0, 1.5, 1.1), (hx, hy, hz + .5), wall, 0), real.box('b', (2.1, 1.6, .16), (hx, hy, hz + .04), grey[0], 0), real.plate('gable', [(hy - .75, hz + 1.05), (hy + .75, hz + 1.05), (hy, hz + 1.82)], 1.98, 'X', (hx - .99, 0, 0), wall, 0)]
for s in (-1, 1): P.append(real.plate('roof', [(hy, hz + 1.98), (hy, hz + 1.84), (hy + s * .98, hz + .86), (hy + s * 1.03, hz + .95)], 2.5, 'X', (hx - 1.25, 0, 0), roof if s < 0 else roof2, 0))
P += [real.box('c', (.3, .3, .9), (hx + .55, hy + .32, hz + 1.75), grey[0], 0), real.box('c', (.38, .38, .1), (hx + .55, hy + .32, hz + 2.2), grey[1], 0), real.box('d', (.44, .06, .78), (hx, hy - .77, hz + .45), dark, 0), real.box('k', (.05, .05, .05), (hx + .14, hy - .81, hz + .45), glow, 0)]
for x in (-.65, .65): P += [real.box('w', (.42, .05, .42), (hx + x, hy - .765, hz + .62), glow, 0), real.box('w', (.5, .08, .07), (hx + x, hy - .78, hz + .38), wood, 0), real.box('w', (.04, .07, .42), (hx + x, hy - .78, hz + .62), wood, 0), real.box('w', (.42, .07, .04), (hx + x, hy - .78, hz + .62), wood, 0)]
real.join('House', P); x, y = hx, hy - 1.05
for i in range(8): real.join('Slab', [cone(6, .17, .15, .07, (x + random.uniform(-.06, .06), y, height(x, y) + .02), grey[1], .015)]); x += .16 + i * .02; y -= .4
for i, (dx, dz, s) in enumerate([(.02, .28, .12), (.14, .55, .17), (.32, .86, .22)]): bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=s, location=(hx + .55 + dx, hy + .32, hz + 2.2 + dz)); o = bpy.context.object; o.name = 'Smoke'; o.data.materials.append(snow)
# Fence, a dock over the edge, a waterfall from a small pond.
def fence(pts):
    P = []
    for a, b in zip(pts, pts[1:]):
        za, zb = height(*a), height(*b); P.append(real.box('p', (.08, .08, .5), (a[0], a[1], za + .2), wood, 0)); P += [real.sweep('r', [(a[0], a[1], za + h), (b[0], b[1], zb + h)], .028, wood, sides=4) for h in (.2, .36)]
    P.append(real.box('p', (.08, .08, .5), (*pts[-1], height(*pts[-1]) + .2), wood, 0)); real.join('Fence', P)
fence([(-1.0, -.6), (-1.7, -.5), (-1.9, .15), (-1.8, .8)]); fence([(2.2, -.5), (2.5, .1), (2.4, .8)])
pond = [(-.9 + .75 * math.cos(a) * (1 + .15 * math.sin(3 * a)), -2.3 + .55 * math.sin(a)) for a in [2 * math.pi * i / 12 for i in range(12)]]; pz = min(height(*p) for p in pond) + .1; real.plate('Pond', pond, .12, 'Z', (0, 0, pz - .1), water, 0); [rock(px * 1.0 - .0, py, random.uniform(.1, .17), pz - .06) for px, py in pond[::2]]
ex = [p for p in [(-.95, -2.8), (-1.02, -3.6), (-1.08, -4.35)]]; S = []
for w, (x, y), z in zip((.2, .22, .24, .26, .3, .34), [ex[0], ex[1], ex[2], (-1.1, -4.75), (-1.12, -4.9), (-1.12, -4.95)], [pz + .02, height(*ex[1]) + .06, height(*ex[2]) + .06, .1, -1.6, -3.6]): S.append([(x - w, y, z), (x + w, y, z), (x + w, y + .09, z - .05), (x - w, y + .09, z - .05)])
real.loft('Waterfall', S, water, smooth=0); 
for i in range(6): bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=random.uniform(.12, .22), location=(-1.12 + random.uniform(-.35, .35), -4.95 + random.uniform(-.15, .15), -3.6 + random.uniform(-.1, .15))); bpy.context.object.data.materials.append(foam); bpy.context.object.name = 'Foam'
real.lighting(time_of_day=9.2, baseplate=False)
```

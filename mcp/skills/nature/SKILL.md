---
name: nature
description: Trees, plants, rocks, water and natural landscapes.
---
# Trees, rocks and landscapes

1. Ground is a real.sheet with several sizes of waves: wide hills, middle bumps, small roughness. Flatten paths and shores.
2. A trunk flares into roots and its branches are sweeps that taper: each child is 0.6 to 0.7 as thick, leaves at 30 to 60 degrees, and droops under its weight. Three or four levels. Leaves are small bent planes in one mesh, thousands of them in clumps with gaps where sky shows.
3. Rocks: sculpt with cuts by turned boxes for flat faces, then bumps. Group a big one, some middle ones and many small ones, partly buried.
4. Use scatter for grass, stones and flowers, with sizes from 0.6 to 1.4, denser near trees and water.
5. Water is a flat glossy sheet slightly below the shore, with foam and wet darker ground at its edge.
6. Set lighting to a low sun, such as 17.0, so shapes show.

## Example

A meadow with a pond, rocks, grass and trees that have real branches and thousands of leaves:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, bmesh, math, random, real
from mathutils import Vector, Matrix
random.seed(8)
bark = real.mat('#d9c9b4', texture='Bark', repeat=1.1, along='Z'); rock = real.mat('#d4d0c6', texture='Rock', repeat=1.7); mossy = real.mat('#a9b48a', texture='Rock', repeat=1.3); grass = real.mat('#e6e8c8', texture='Grass', repeat=2.2); dirt = real.mat(texture='Dirt', repeat=2)
greens = [real.mat(c, 0, .75) for c in ('#5c8a35', '#74a03f', '#8fb650', '#4a7a30')]; blades = [real.mat(c, 0, .9) for c in ('#6f9440', '#8bab4c', '#a9b45c')]
water = real.mat('#2c5a5c', .1, .04, 0, .82); petal = [real.mat(c, 0, .6) for c in ('#f3efe2', '#e8c33f', '#c65a78')]

def pond(x, y): return math.hypot((x - 3.4) / 2.6, (y + 1.6) / 1.7)
def ground(x, y):                                             # large, middle and small waves, sunk at the pond
    h = .3 * math.sin(x * .32 + .6) * math.cos(y * .28) + .1 * math.sin(x * .9 + y * .5) + .03 * math.sin(x * 3.1) * math.sin(y * 2.7) + .35
    k = min(1, max(0, (pond(x, y) - .7) / .9)); k = k * k * (3 - 2 * k); return h * k - .5 * (1 - k) + .6
real.sheet('Ground', lambda u, v: ((u - .5) * 18, (v - .5) * 16, ground((u - .5) * 18, (v - .5) * 16)), 110, 100, 0, grass, 80)
real.sheet('Shore', lambda u, v: (3.4 + 2.6 * (.5 + u * .72) * math.cos(v * 6.2832), -1.6 + 1.7 * (.5 + u * .72) * math.sin(v * 6.2832), ground(3.4 + 2.6 * (.5 + u * .72) * math.cos(v * 6.2832), -1.6 + 1.7 * (.5 + u * .72) * math.sin(v * 6.2832)) + .025 - .06 * u * u), 10, 60, 0, dirt, 80)
real.plate('Water', real.circle(1, (0, 0), 48), .02, 'Z', (0, 0, 0), water, 0).scale = (2.75, 1.85, 1); w = bpy.data.objects['Water']; w.location = (3.4, -1.6, .55)

def tree(name, at, height, seed):
    """Branches split and get thinner, bend up to the light, and end in clumps of real leaves."""
    rnd = random.Random(seed); parts, tips = [], []
    def branch(p, d, length, r, level):
        pts = [p.copy()]; n = 7 if level == 0 else 5; dirs = []
        for i in range(n):
            d = (d + Vector((rnd.uniform(-1, 1), rnd.uniform(-1, 1), rnd.uniform(-.3, 1.0))) * (.10 if level == 0 else .2)).normalized(); p = p + d * length / n; pts.append(p.copy()); dirs.append(d.copy())
        end = r * (.62 if level < 3 else .3)
        def thick(t): return (r + (end - r) * t) * (1 + (.9 * math.exp(-t * 14) if level == 0 else 0))        # the trunk flares into its roots
        parts.append(real.sweep('b', pts, thick, bark, sides=(14, 9, 6, 4)[level]))
        if level == 3: tips.append((p, d)); return
        for i in range((5, 4, 3)[level]):
            t = 1 if i == 0 else rnd.uniform((.45, .35, .3)[level], .97); k = min(n - 1, int(t * n)); base = pts[k].lerp(pts[k + 1], t * n - k) if t < 1 else p
            a = rnd.uniform(0, 6.283); lean = math.radians(rnd.uniform(12, 25) if i == 0 else rnd.uniform(38, 62)); u = dirs[k].orthogonal().normalized(); u.rotate(Matrix.Rotation(a, 3, dirs[k]))
            branch(base, (dirs[k] * math.cos(lean) + u * math.sin(lean)).normalized(), length * rnd.uniform(.58, .74), thick(t) * (.8 if i == 0 else .62), level + 1)
            if level == 2: tips.append((base, dirs[k]))
    branch(Vector((0, 0, -.15)), Vector((.05, 0, 1)), height * .42, height * .042, 0)
    trunk = real.join(name, parts); trunk.location = at
    leaf = bpy.data.meshes.new('leaf'); leaf.from_pydata([(0, 0, 0), (.3, .4, .06), (.22, .8, .02), (0, 1.1, -.06), (-.22, .8, .02), (-.3, .4, .06), (0, .5, 0)], [], [(0, 1, 6), (1, 2, 6), (2, 3, 6), (3, 4, 6), (4, 5, 6), (5, 0, 6)]); leaf = bpy.data.objects.new('leaf', leaf); bpy.context.collection.objects.link(leaf)
    places = [(p + Vector((rnd.gauss(0, 1), rnd.gauss(0, 1), rnd.gauss(.1, .75))) * height * .047, (rnd.uniform(-60, 35), rnd.uniform(-50, 50), rnd.uniform(0, 360)), height * rnd.uniform(.017, .029), rnd.choice((0, 0, 1, 1, 2, 3))) for p, d in tips for _ in range(80)]
    real.copies(name + ' leaves', leaf, places, greens).location = at      # thousands of leaves in one light mesh
for i, (x, y, h) in enumerate([(-2.6, 1.6, 6.8), (5.4, 4.2, 5.4)]): tree(f'Oak {i}', (x, y, ground(x, y)), h, 5 + i)

def boulder(x, y, s, seed, m=rock):
    """A ball cut by random planes, then roughened: flat faces with broken edges."""
    rnd = random.Random(seed); bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=4, radius=1); planes = [(Vector((rnd.gauss(0, 1), rnd.gauss(0, 1), rnd.gauss(0, .8))).normalized(), rnd.uniform(.58, .86)) for _ in range(13)]
    for v in bm.verts:
        for n, d in planes:
            o = v.co.dot(n) - d
            if o > 0: v.co -= n * o * .94
        v.co *= 1 + .02 * math.sin(v.co.x * 9 + seed) * math.sin(v.co.y * 11) + .012 * math.sin(v.co.z * 23 + v.co.x * 17)
    me = bpy.data.meshes.new('Rock'); bm.to_mesh(me); me.materials.append(m); me.shade_smooth(); me.set_sharp_from_angle(angle=.5); o = bpy.data.objects.new('Rock', me); bpy.context.collection.objects.link(o); o.scale = (s * 1.25, s, s * .8); o.rotation_euler = (0, 0, rnd.uniform(0, 6)); o.location = (x, y, ground(x, y) + s * .18)
for i, (x, y, s) in enumerate([(1.0, -.2, .85), (.2, -.9, .42), (1.55, -1.15, .3), (5.9, -.6, .6), (6.4, -1.5, .33), (.75, -1.55, .2), (4.6, -3.55, .38), (-4.6, -1.2, .5), (-4.0, -1.75, .24), (2.4, .35, .26)]): boulder(x, y, s, i, mossy if i % 3 == 0 else rock)

tuft = bpy.data.meshes.new('tuft'); V, F = [], []               # one tuft, then thousands of it, thick near water and rocks
for i in range(9):
    a = i * 2.4; r = .03 + .012 * i; c, q = math.cos(a), math.sin(a); k = len(V); t = random.uniform(.7, 1.1)
    V += [(r * c - q * .02, r * q + c * .02, 0), (r * c + q * .02, r * q - c * .02, 0), (r * c * 3 + q * .015, r * q * 3 - c * .015, .6 * t), (r * c * 3 - q * .015, r * q * 3 + c * .015, .6 * t), (r * c * 6, r * q * 6, .95 * t)]; F += [(k, k + 1, k + 2, k + 3), (k + 3, k + 2, k + 4)]
tuft.from_pydata(V, [], F); tuft = bpy.data.objects.new('tuft', tuft); bpy.context.collection.objects.link(tuft); places = []
while len(places) < 5200:
    x, y = random.uniform(-8.8, 8.8), random.uniform(-7.8, 7.8); p = pond(x, y); patch = math.sin(x * 1.3 + 2) * math.sin(y * 1.1) + math.sin(x * .5 - y * .7)
    if p < 1.12 or random.random() > .35 + .4 * patch + (.5 if p < 1.7 else 0): continue
    places.append(((x, y, ground(x, y) - .02), (random.uniform(-8, 8), random.uniform(-8, 8), random.uniform(0, 360)), random.uniform(.13, .3) * (1.8 if p < 1.5 else 1), random.randrange(3)))
real.copies('Grass', tuft, places, blades)
fl = []
for _ in range(60):
    a = random.uniform(0, 6.283); x, y = random.choice([(-5, -4), (-1.5, -4.2), (1.5, 3.5)]); x += random.gauss(0, 1); y += random.gauss(0, .7)
    if pond(x, y) < 1.3: continue
    z = ground(x, y) + random.uniform(.16, .28); fl.append(real.sweep('stem', [(x, y, z - .3), (x, y, z)], .005, greens[1], sides=4)); fl.append(real.lathe('flower', [(0, -.01), (.045, .015), (.035, .02), (0, .008)], random.choice(petal), (x, y, z), steps=7))
real.join('Flowers', fl)
real.lighting(time_of_day=16.9, baseplate=False)
```

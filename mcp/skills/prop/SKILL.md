---
name: prop
description: Weapons, tools, machines, gadgets and any object you could pick up.
---
# Props, tools and machines

Think about how it was made: milled blocks have small even bevels, cast parts are rounded with parting lines, sheet metal is thin with folded edges and pressed ribs, wood shows grain and worn corners, plastic has seams and screws.
1. Build it from the parts it can be taken apart into, each with its own material. Leave 1 to 2 mm gaps between them.
2. Bevel every hard edge. Vary it: 0.5 mm on steel, 3 mm on castings.
3. Three sizes of detail: the silhouette, then parts a hand could grab, then screws, knurling, labels, vents and wear. Leave calm areas between busy ones.
4. Grips fit a hand: 3 to 4 cm thick, 10 to 12 cm long.
5. Blades are lofts with a real edge, a fuller and a tang; gears need teeth that mesh; hoses and cables sag and end in fittings with clamps.
6. Use real.lathe for anything turned, real.plate with holes for brackets, real.around for bolt circles.

## Example

A treasure chest, open and full. Copy this level of detail:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, math, random, real
random.seed(6)
W, D, H, R = 1.10, .66, .46, .33                              # a treasure chest: width, depth, body height, lid radius
oak = [real.mat(c, texture='Wood', repeat=.9, along='X', vary=True) for c in ('#8a6a4c', '#7b5b40', '#987656')]
post = real.mat('#6b4d35', texture='Wood', repeat=.8, along='Z', vary=True); iron = real.mat('#8c8a88', .85, .5, base='#3a3b3d', repeat=.5, layers=[{'kind': 'Noise', 'color': '#5a5c5f', 'scale': [7, 7], 'opacity': .6, 'cover': .45, 'height': .5}, {'kind': 'Noise', 'color': '#6d3d22', 'scale': [5, 5], 'opacity': .45, 'cover': .22, 'sharp': .3, 'warp': .5}])
gold = real.mat('#e0a83e', 1, .24); brass = real.mat('#b88a3a', 1, .35); velvet = real.mat('#7a1c28', 0, .95); red = real.mat('#c3122f', .1, .05); blue = real.mat('#1d4fb0', .1, .05); green = real.mat('#0e8a55', .1, .05); pearl = real.mat('#f1ebe0', .1, .18)

def plank(name, size, at, turn=(0, 0, 0), m=None):
    """No two boards alike: a hair of difference in size, a worn edge, its own grain."""
    j = random.uniform(-.0025, .0025); return real.box(name, (size[0], size[1], size[2]), (at[0], at[1] + j, at[2]), m or random.choice(oak), random.uniform(.004, .008), turn)
n = 4; h = H / n
for i in range(n):
    z = .05 + h * (i + .5)
    for s in (-1, 1): plank('Board', (W - .02, .032, h - .004), (random.uniform(-.004, .004), s * (D / 2 - .016), z)); plank('End board', (.032, D - .06, h - .004), (s * (W / 2 - .016), 0, z), m=real.mat('#836346', texture='Wood', repeat=.9, along='Y', vary=True))
real.box('Bottom', (W - .04, D - .04, .03), (0, 0, .065), oak[1], .004)
for x in (-1, 1):
    for y in (-1, 1): real.box('Corner post', (.07, .07, H + .02), (x * (W / 2 - .02), y * (D / 2 - .02), .05 + H / 2), post, .01); real.blob('Foot', (.1, .1, .07), (x * (W / 2 - .04), y * (D / 2 - .04), .035), iron, 3.5, 20)

# Flat iron with rivets, bent around the body. Straps follow the wood instead of floating over it.
def rivet(x, y, z, axis): real.lathe('Rivet', [(0, 0), (.0125, 0), (.0115, .004), (.007, .008), (0, .0095)], iron, (x, y, z), axis, steps=12)
flat = [(-.03, 0), (.03, 0), (.03, .004), (.027, .007), (-.027, .007), (-.03, .004)]
for x in (-.36, .36):
    real.box('Strap', (.06, .007, H + .01), (x, -D / 2 - .0025, .055 + H / 2), iron, .002); real.box('Strap', (.06, .007, H + .01), (x, D / 2 + .0025, .055 + H / 2), iron, .002)
    for z in (.1, .2, .32, .44): rivet(x, -D / 2 - .006, z, '-Y')
for z in (.075, .05 + H - .025):
    for s in (-1, 1): real.box('Rim iron', (W + .03, .008, .05), (0, s * (D / 2 + .005), z), iron, .002); real.box('Rim iron', (.008, D + .02, .05), (s * (W / 2 + .012), 0, z), iron, .002)
    for i in range(12): rivet(-W / 2 + .03 + i * (W - .06) / 11, -D / 2 - .009, z, '-Y')

# The lid is a barrel of staves on two curved ends, open by 62 degrees around the hinge at the back.
hinge = (0, D / 2, .05 + H + .005); lid = []; before = set(bpy.data.objects)
staves = 9
for i in range(staves):
    a = math.pi * (i + .5) / staves; y, z = -math.cos(a) * (R - .016), math.sin(a) * (R - .016) * .82
    real.box('Stave', (W - .02, 2 * R * math.sin(math.pi / staves / 2) * 1.0 + .002, .03), (0, y, hinge[2] + z), random.choice(oak), .005, (math.degrees(math.atan2(.82 * math.cos(a), math.sin(a))) , 0, 0))
for s in (-1, 1): real.plate('Lid end', [(-math.cos(math.pi * i / 24) * (R - .03), hinge[2] + math.sin(math.pi * i / 24) * (R - .03) * .82) for i in range(25)], .03, 'X', (s * (W / 2 - .03) - .015, 0, 0), real.mat('#7b5b40', texture='Wood', repeat=.9, along='Y'), .003)
for x in (-W / 2 + .03, -.36, .36, W / 2 - .03):
    pts = [(x, -math.cos(math.pi * i / 28) * (R + .002), hinge[2] + math.sin(math.pi * i / 28) * (R + .002) * .82) for i in range(29)]; real.sweep('Lid strap', pts, flat, iron)
    for i in range(2, 27, 4): a = math.pi * i / 28; o = real.lathe('Rivet', [(0, 0), (.0125, 0), (.0115, .004), (.007, .008), (0, .0095)], iron, (0, 0, 0), 'Z', steps=12); o.rotation_euler = (math.atan2(.82 * math.cos(a), math.sin(a)), 0, 0); o.location = (x, -math.cos(a) * (R + .007), hinge[2] + math.sin(a) * (R + .007) * .82)
real.box('Lid rim', (W + .02, .01, .045), (0, -R - .002, hinge[2] + .022), iron, .002)
real.box('Hasp', (.09, .012, .15), (0, -R - .01, hinge[2] - .02), brass, .004); real.lathe('Hasp stud', [(0, 0), (.02, 0), (.016, .01), (0, .014)], brass, (0, -R - .016, hinge[2] - .07), '-Y')
lid = [o for o in bpy.data.objects if o not in before]; ang = math.radians(-62)
from mathutils import Matrix, Vector
T = Matrix.Translation(Vector(hinge)) @ Matrix.Rotation(ang, 4, 'X') @ Matrix.Translation(-Vector(hinge))
bpy.context.view_layer.update()
for o in lid: o.matrix_world = T @ o.matrix_world
real.join('Lid', lid)

# Lock plate with a real keyhole, ring handles, hinges.
esc = real.curve([(0, .1), (.075, .075), (.07, -.02), (.04, -.075), (0, -.105), (-.04, -.075), (-.07, -.02), (-.075, .075)], 5, True); zc = .38
real.plate('Lock plate', [(x, z + zc) for x, z in esc], .008, 'Y', (0, -D / 2 - .018, 0), brass, .002, holes=[real.circle(.011, (0, zc + .012), 16), [(-.005, zc + .005), (-.009, zc - .03), (.009, zc - .03), (.005, zc + .005)]]); real.box('Lock dark', (.05, .004, .07), (0, -D / 2 - .008, zc), real.mat('#0b0a0a', 0, 1), 0)
for x, z in ((0, .085), (-.055, .05), (.055, .05), (0, -.085)): rivet(x, -D / 2 - .017, zc + z, '-Y')
for s in (-1, 1):
    x = s * (W / 2 + .003)
    for y in (-.09, .09): real.box('Handle plate', (.01, .05, .07), (x, y, .34), iron, .003); real.sweep('Eye', [(x, y, .355), (x + s * .03, y, .36), (x + s * .034, y, .335), (x, y, .33)], .008, iron)
    real.sweep('Handle', real.curve([(x + s * .025, -.09, .345), (x + s * .04, -.095, .29), (x + s * .05, -.05, .25), (x + s * .05, .05, .25), (x + s * .04, .095, .29), (x + s * .025, .09, .345)], 6), .011, iron)

# Treasure: a heap by a height function, every coin lying on it at its own angle.
def heap(x, y): return .05 + H - .10 + .13 * math.exp(-((x + .08) ** 2 / .09 + y * y / .05)) + .02 * math.sin(x * 17) * math.cos(y * 19)
real.sheet('Lining', lambda u, v: ((u - .5) * (W - .08), (v - .5) * (D - .08), heap((u - .5) * (W - .08), (v - .5) * (D - .08)) - .012), 40, 26, .01, gold)
coin = real.lathe('Coin', [(0, -.003), (.021, -.003), (.0225, 0), (.021, .003), (.0185, .003), (.0175, .0018), (0, .0018)], gold, steps=18); coins = []
for i in range(520):
    if i < 470: x, y = random.uniform(-W / 2 + .06, W / 2 - .06), random.uniform(-D / 2 + .06, D / 2 - .06); z = heap(x, y) + random.uniform(-.004, .012); tilt = 28
    else: x, y = random.gauss(.1, .28), -D / 2 - .1 - abs(random.gauss(0, .13)); z = .004; tilt = 2
    coins.append(((x, y, z), (random.gauss(0, tilt), random.gauss(0, tilt), random.uniform(0, 360))))
real.copies('Coins', coin, coins)
def gem(x, y, z, r, m):
    o = real.lathe('Gem', [(0, -r * .85), (r, 0), (r * .92, r * .14), (r * .58, r * .42), (0, r * .42)], m, steps=8, smooth=0); o.location = (x, y, z); o.rotation_euler = (random.uniform(-.6, .6), random.uniform(-.6, .6), random.uniform(0, 3))
for x, y, r, m in [(-.2, -.12, .034, red), (.12, -.17, .03, blue), (.3, -.05, .028, green), (-.02, .02, .036, blue), (-.36, .0, .026, green), (.02, -.56, .03, red), (.42, -.49, .022, green)]: gem(x, y, (heap(x, y) + .03) if y > -.4 else r * .6, r, m)
real.lathe('Goblet', [(0, 0), (.055, 0), (.055, .008), (.02, .02), (.013, .05), (.02, .065), (.013, .08), (.03, .1), (.052, .14), (.056, .19), (.05, .19), (.045, .145), (0, .11)], gold, (0, 0, 0)).matrix_world = Matrix.Translation((.27, .1, .47)) @ Matrix.Rotation(.45, 4, 'Y') @ Matrix.Rotation(-.2, 4, 'X')
p = []
for i in range(46): t = i / 45; x = -.42 + t * .34; y = -D / 2 + .1 - math.sin(t * 3.1) * .17; z = max(heap(x, y) + .012 if y > -D / 2 + .03 else H + .066 - max(0, -D / 2 - .0 - y) * 1.7, .012); p.append(real.blob('p', (.021,) * 3, (x, y, z), pearl, 2, 10))
real.join('Pearls', p)
floor = real.mat('#a89c8c', texture='Planks', repeat=1.3, along='X'); real.box('Floor', (3.4, 2.8, .05), (0, -.1, -.025), floor, 0)
real.lighting(time_of_day=16.2, baseplate=False)
```

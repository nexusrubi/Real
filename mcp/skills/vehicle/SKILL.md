---
name: vehicle
description: Cars, trucks, bikes and anything with wheels, detailed inside and out, that can really be driven.
---
# Vehicles

0. If the user names a model or gives a picture, shape that one yourself. Only for just any car is one line enough: real.make('suv', (0, 0), color='#2f4a3a', inside='#6b4a34'). In a car of your own use the same pieces (Real 1.1 or newer): real.headlight, real.taillight, real.grille, real.pocket, real.arch, real.make('wheel', style='offroad') and real.cabin. Never lay a flat light shape onto the nose.

1. Proportions decide everything. Take length, width, height, wheelbase, track, tire size, overhangs, hood height, beltline and where the windshield starts from proportions, and write them as constants at the top. Place the wheels first and hang the body on them. The usual mistakes: hood too long, cabin too far back, wheels too small, body too high off the ground, windows too tall. Compare before detailing.
2. Inside out. Ladder frame or floor pan with pressed ribs, axles or control arms, springs and dampers, drive shaft, exhaust with muffler. Engine: block, heads, covers, intake runners, headers, pulleys with a belt, hoses, radiator, fan, battery, tanks, washer bottle, cables. Cabin: floor, seats with separate bolsters and headrests, dash, vents, screen, wheel with spokes, console, belts, mirror.
3. Skin. One seamless real.body for the whole car, roof included, from 7 to 9 guide lines: sill, lower door, middle, shoulder crease, beltline, roof edge, roof middle. Then take the doors, hood, tailgate and glass out of it with split, so every gap is real and every panel follows the same curve. Never set a cabin box on top of a body box. The side is never flat: rocker, a hollow above it, a shoulder crease, then it turns in. Seen from above the nose and tail are round: push the corners back by about 0.15 to 0.3. Cut wheel arches a little larger than the tire, the engine bay, the cabin and the lamp and grille openings, so there is real depth behind them.
4. Glass and roof. The windshield starts close to the hood's back edge, leans 28 to 32 degrees from flat on a car and a little steeper on an SUV, and reaches almost to the roof: more than 6 cm of paint above it looks like a forehead. Split the glass with a sink of 5 to 7 mm, put black trim around it, keep pillars thin. A black roof, roof rails and a small spoiler make it modern.
5. Hood, doors and trunk: the hood is its own sheet lying in a shallow step, with a braced inner sheet, so it can open. Doors are seams 5 to 6 mm wide that follow the surface, with handles, hinges, lock, mirror on an arm, window strip.
6. Face and tail. A flat front is the most common mistake. Build it in layers with 3 to 12 cm between them: the grille stands proud, lamps sit back in dark pockets that wrap around the corner, the bumper has deep side intakes and a lower mouth, a lip sticks out below. Grille with a frame, a dark back 10 cm behind it and separate bars or mesh; lamps as a dark housing, chrome rings, lens parts and a clear cover; bumper as a sweep that follows the nose; intakes, plate, badges, tow hooks, sensors. Give it a brand and face of your own.
7. Wheels: tire by lathe with a bulging wall and grooves, tread blocks set around it, rim as a deep barrel with a lip, spokes with real depth, nuts, drilled disc and caliper behind them.
8. Test it. Use the car op with the body, four wheels, and the hood and doors as opens, then drive over bumps and look: tires must not cut the arches at full travel, so leave 6 to 9 cm above them.
9. Paint about 0.4 metallic and 0.15 rough, glass nearly black and 0.03 rough, tires 0.9 rough. Too much chrome looks like a toy.

10. Working from a picture: for each view write down, as parts of the whole length or height, where the hood ends, the roof starts and ends, the wheels stand, the glass starts, and how far each panel leans. Turn those into constants. Vehicles that aren't normal cars, such as armored or home-built ones, have flat plates, their own angles and few curves: never round them into a car shape, and count their wheels, plates, lamps and windows.
11. Lettering, logos, plates, striped tape and camouflage come off the picture with real.picture, laid on with s.sticker. Never model them as raised shapes.

## Example

One finished wheel with tread, spokes, brake and bolts. The rest of a car deserves the same care:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, math, random, real
# One finished wheel: tire with tread blocks and lettering, deep rim, bolts, drilled disc, caliper and hub. 0.70 m across.
R, W, RIM = .35, .245, .235                                   # tire radius, tire width, rim radius. The axle runs along X, the outside is +X
rubber = real.mat('#1b1b1c', 0, .86, base='#ffffff', repeat=.2, layers=[{'kind': 'Speckle', 'color': '#cfcfcf', 'scale': [8, 8], 'opacity': .35, 'cover': .1}]); soft = real.mat('#141415', 0, .7); alloy = real.mat('#a9adb3', 1, .2); face = real.mat('#e4e6ea', 1, .12); steel = real.mat('#9a9da1', 1, .32); cast = real.mat('#55585c', .8, .62); red = real.mat('#b3161b', .2, .28); black = real.mat('#121314', .3, .4); white = real.mat('#c9c9c6', 0, .7)
h = W / 2
tire = [(RIM - .006, -h + .035), (RIM + .008, -h + .016), (RIM + .03, -h + .004), (RIM + .058, -h), (RIM + .085, -h + .004), (R - .018, -h + .017), (R - .008, -h + .03), (R - .0075, h - .03), (R - .018, h - .017), (RIM + .085, h - .004), (RIM + .058, h), (RIM + .03, h - .004), (RIM + .008, h - .016), (RIM - .006, h - .035), (RIM - .012, h - .06), (RIM - .012, -h + .06)]
real.lathe('Tire', tire + [tire[0]], rubber, axis='X', steps=128, smooth=28)

# Tread: blocks with slanted grooves between them, in five ribs. The shoulder blocks wrap over the edge.
def block(x0, x1, a0, a1, lean, top=R):
    V = []
    for r in (top - .012, top):
        for x, a in ((x0, a0), (x1, a0), (x1, a1), (x0, a1)):
            t = a + lean * (x - (x0 + x1) / 2); edge = max(0, abs(x) - (h - .045)); q = r - edge * edge * 9 - (.0012 if r == top and (x == x0 or x == x1) else 0); V.append((x, q * math.sin(t), q * math.cos(t)))
    return V, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
V, F = [], []
ribs = [(-h + .008, -.066, 72, 1.4), (-.058, -.024, 60, -2.6), (-.017, .017, 60, 0), (.024, .058, 60, 2.6), (.066, h - .008, 72, -1.4)]
for x0, x1, n, lean in ribs:
    for i in range(n):
        a = 2 * math.pi * i / n; gap = .0045 / R
        if lean == 0 and i % 2: gap = .001
        for k in range(2):                                    # a sipe, a thin cut, splits each block
            b0, b1 = a + gap / 2 + k * (math.pi / n), a + (k + 1) * (math.pi / n) - (gap / 2 if k else .0016 / R); v, f = block(x0, x1, b0, b1, lean); m = len(V); V += v; F += [tuple(j + m for j in q) for q in f]
me = bpy.data.meshes.new('Tread'); me.from_pydata(V, [], F); me.materials.append(soft); o = bpy.data.objects.new('Tread', me); bpy.context.collection.objects.link(o)
import bmesh; bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); bm.to_mesh(me); bm.free()
for r, w in ((RIM + .024, .0016), (RIM + .034, .001), (RIM + .094, .0014)): real.lathe('Sidewall ring', [(r - .002, 0), (r - .0012, w), (r + .0012, w), (r + .002, 0), (r - .002, 0)], soft, (h - .0035, 0, 0), 'X', steps=128)
def around_text(text, r, mid, size, m):
    """Raised letters along a circle on the outside of the tire."""
    step = size * .82 / r; out = []
    for i, ch in enumerate(text):
        if ch == ' ': continue
        a = mid - (i - (len(text) - 1) / 2) * step; bpy.ops.object.text_add(); t = bpy.context.object; t.data.body = ch; t.data.size = size; t.data.extrude = .0009; t.data.align_x = 'CENTER'; t.data.align_y = 'CENTER'; t.data.materials.append(m)
        from mathutils import Matrix
        t.matrix_world = Matrix.Translation((h - .0002, -r * math.cos(a), r * math.sin(a))) @ Matrix(((0, 0, 1, 0), (-1 * math.sin(a), -math.cos(a), 0, 0), (-1 * -math.cos(a) * -1, math.sin(a), 0, 0), (0, 0, 0, 1))); out.append(t)
    return out

# Rim: barrel with lips and a drop center, then ten twin spokes with real depth, polished on the face.
real.lathe('Barrel', [(RIM - .002, -h + .03), (RIM + .008, -h + .03), (RIM + .009, -h + .036), (RIM - .006, -h + .042), (RIM - .012, -.05), (RIM - .034, -.03), (RIM - .034, .01), (RIM - .012, .035), (RIM - .008, h - .046), (RIM + .009, h - .036), (RIM + .009, h - .029), (RIM + .002, h - .026), (RIM - .008, h - .032), (RIM - .017, h - .05), (RIM - .02, .03), (RIM - .042, .01), (RIM - .042, -.032), (RIM - .02, -.055), (RIM - .012, -h + .034), (RIM - .002, -h + .03)], alloy, axis='X', steps=120, smooth=30)
real.lathe('Lip', [(RIM + .0025, 0), (RIM + .0095, -.002), (RIM + .0085, .003), (RIM + .002, .0035), (RIM - .004, .001), (RIM + .0025, 0)], face, (h - .029, 0, 0), 'X', steps=120)
def spoke(a):
    out = []
    for side in (-1, 1):
        secs = []
        for i in range(15):
            t = i / 14; r = .052 + t * (RIM - .07); off = side * (.0085 + .021 * t ** 1.5); wd = .0125 - .0035 * math.sin(t * math.pi) + .004 * t ** 6; x = h - .058 + .016 * math.sin(t * 1.9) - .012 * t ** 5; dp = .034 - .012 * t
            prof = [(x - dp, -wd * .72), (x - .006, -wd * 1.0), (x - .0015, -wd * .86), (x, -wd * .66), (x, wd * .66), (x - .0015, wd * .86), (x - .006, wd * 1.0), (x - dp, wd * .72)]
            secs.append([(px, (off + q) * math.cos(a) + r * math.sin(a), -(off + q) * math.sin(a) + r * math.cos(a)) for px, q in prof])
        s = real.loft('Spoke', secs, [alloy, face], smooth=25); 
        for f in s.data.polygons: f.material_index = 1 if f.normal.x > .93 else 0
        out.append(s)
    return out
sp = []
for i in range(5): sp += spoke(2 * math.pi * i / 5) + spoke(2 * math.pi * (i + .5) / 5)
real.join('Spokes', sp)
real.lathe('Center', [(0, h - .062), (.03, h - .062), (.031, h - .057), (.036, h - .054), (.058, h - .052), (.072, h - .058), (.074, h - .075), (.068, h - .11), (0, h - .11)], alloy, axis='X', steps=80)
real.lathe('Cap', [(0, .0075), (.02, .0065), (.0265, .003), (.028, 0), (0, 0)], black, (h - .059, 0, 0), 'X'); real.lathe('Cap ring', [(.0268, 0), (.03, .0005), (.0292, .004), (.0272, .0038), (.0268, 0)], face, (h - .0595, 0, 0), 'X')
for i in range(5):
    a = 2 * math.pi * (i + .25) / 5; y, z = .045 * math.sin(a), .045 * math.cos(a); real.lathe('Bolt seat', [(.0135, .001), (.0115, .0014), (.0102, -.008), (0, -.008)], black, (h - .0525, y, z), 'X', steps=24)
    real.lathe('Bolt', [(0, .0105), (.0062, .0105), (.0078, .009), (.0078, -.004), (0, -.004)], steel, (h - .053, y, z), 'X', steps=6, smooth=0)
real.sweep('Valve', [(h - .055, 0, RIM - .012), (h - .03, 0, RIM - .034), (h - .02, 0, RIM - .037)], .0032, black)

# Behind it: a vented disc with drilled rows and a wavy edge of slots, its bell, a six piston caliper, hub.
rows = [real.circle(.0036, (r * math.cos(a), r * math.sin(a)), 10) for k in range(18) for j, r in enumerate((.108, .124, .14, .156)) for a in [2 * math.pi * (k + j * .24) / 18]]
for x in (-.004, .016): real.plate('Disc', real.circle(.172, (0, 0), 96), .008, 'X', (x, 0, 0), steel, .001, holes=[real.circle(.092, (0, 0), 64)] + rows)
real.join('Vanes', [real.box('v', (.012, .07, .004), (.010, .132 * math.sin(a), .132 * math.cos(a)), cast, 0, (math.degrees(-a) + 65, 0, 0)) for a in [2 * math.pi * i / 40 for i in range(40)]])
real.lathe('Bell', [(.095, .02), (.095, .026), (.078, .028), (.074, .05), (.03, .052), (0, .052), (0, .02)], cast, axis='X', steps=72); real.lathe('Hub', [(0, -.1), (.05, -.1), (.062, -.03), (.062, .03), (0, .03)], cast, axis='X')
cal = [[(x, r * math.sin(a), r * math.cos(a)) for x, r in ((-.034, .1), (-.036, .166), (-.02, .189), (.032, .189), (.048, .166), (.046, .1), (.028, .097), (.028, .176), (-.012, .176), (-.012, .097))] for a in [math.radians(62 + 56 * i / 12) for i in range(13)]]
real.loft('Caliper', cal, red, bevel=.003); 
for k in (72, 90, 108): a = math.radians(k); real.lathe('Piston cover', [(0, .003), (.012, .003), (.0145, 0), (0, 0)], red, (.047, .134 * math.sin(a), .134 * math.cos(a)), 'X')
real.sweep('Brake hose', real.curve([(-.03, .185, .0), (-.06, .2, .03), (-.1, .17, .09), (-.13, .1, .12)], 6), .0055, black)
real.box('Floor', (1.6, 1.8, .03), (0, 0, -R - .013), real.mat('#8d8d8d', texture='Asphalt', repeat=.9), 0)
real.lighting(time_of_day=9.3, baseplate=False)
```

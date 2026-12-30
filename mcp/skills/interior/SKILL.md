---
name: interior
description: Furniture and whole rooms: bedrooms, kitchens, shops, offices.
---
# Furniture and interiors

Seat 0.45 high, table 0.75, worktop 0.9, wardrobe 2.0 to 2.3, bed 0.5, sofa 0.85 deep.
0. In Real 1.1 or newer, start with real.make('room', (5.2, 4.4, 2.75)) and add sofa, table, chair, shelf, books, lamp and plant the same way, then shape what makes the room special yourself. Vehicle interiors: real.cabin(at, length, width, height, rows, color).
1. Wood: separate boards with 1 mm gaps, 2 to 3 mm bevels, legs that taper, rails and joints under the top, grain along each board.
2. Cushions: real.blob with power 4, or a loft that bulges, with piping as a sweep along the seam, a zip, buttons pulled in, and folds from a sheet with small waves. Never a plain box.
3. Metal frames are sweeps with rounded corners and feet with rubber pads.
4. Drawers and doors have gaps, handles, hinges and thickness. Leave one a little open.
5. Rooms need skirting, sockets, curtains with folds, a rug with thickness, books of different sizes, plants, cables and warm lamps.

## Example

A finished living room corner. Copy this level of detail:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, math, random, real
random.seed(4)
M = real.mat; W, D, H = 5.2, 4.4, 2.75                         # a living room corner: the floor is X by Y, back wall at +Y, window wall at +X
wall = M('#c9cfc4', 0, .95, base='#ffffff', repeat=1.6, layers=[{'kind': 'Noise', 'color': '#eceeea', 'scale': [30, 30], 'opacity': .5, 'cover': .5, 'height': .12}]); white = M('#eeeae1', 0, .5); oak = M('#c79c6c', texture='Wood', repeat=.9, along='X', vary=True); walnut = M('#80573a', texture='Wood', repeat=.8, along='X', vary=True); wz = M('#80573a', texture='Wood', repeat=.8, along='Z', vary=True)
def cloth(c, k=.35): return M(c, 0, .95, base='#f2f2f2', repeat=k, layers=[{'kind': 'Weave', 'color': '#c9c9c9', 'scale': [24, 24], 'opacity': .8, 'cover': .5, 'height': .5}, {'kind': 'Noise', 'color': '#dcdcdc', 'scale': [4, 4], 'opacity': .4, 'cover': .45}])
sofa = cloth('#5f7a72'); piping = M('#4b625b', 0, .9); rust = cloth('#b4623c', .25); cream = cloth('#e4d8bf', .25); mustard = cloth('#c9983a', .25); linen = cloth('#efe9db', .3); brass = M('#c39a4e', 1, .28); black = M('#1c1c1d', .4, .5); glass = M('#dfeef2', 0, .04, 0, .22); leafm = [M(c, 0, .45) for c in ('#3c6b34', '#54823f', '#2e5a30')]; pot = M('#c9bfae', 0, .85)
# Floor: single boards with their own grain and a dark gap below. Skirting, walls with a real window opening, ceiling edge.
real.box('Under the floor', (W, D, .04), (0, 0, -.035), M('#1d1510', 0, 1), 0); b = []
for i in range(int(D / .14)):
    y = -D / 2 + .07 + i * .14; x = -W / 2 - random.uniform(0, 1.2)
    while x < W / 2: L = random.uniform(.9, 1.6); a, e = max(x, -W / 2), min(x + L, W / 2); x += L; e - a > .05 and b.append(real.box('b', (e - a - .003, .137, .02), ((a + e) / 2, y, -.01 + random.uniform(-.0006, .0006)), oak, .0015))
real.join('Floorboards', b)
real.box('Back wall', (W + .4, .2, H), (.2, D / 2 + .1, H / 2), wall, 0); wy, ww, wz0, wh = -.35, 1.9, .75, 1.6; real.plate('Window wall', [(-D / 2, 0), (D / 2 + .2, 0), (D / 2 + .2, H), (-D / 2, H)], .3, 'X', (W / 2, 0, 0), wall, 0, holes=[real.rect(ww, wh, 0, (wy, wz0 + wh / 2))])
skirt = [(0, 0), (.018, 0), (.018, .09), (.012, .11), (.006, .12), (0, .12)]; real.sweep('Skirting', [(-W / 2, D / 2, 0), (W / 2, D / 2, 0)], [(a, c) for a, c in skirt], white); real.sweep('Skirting', [(W / 2, D / 2, 0), (W / 2, -D / 2, 0)], [(a, c) for a, c in skirt], white); crown = [(0, 0), (.02, 0), (.05, .03), (.08, .07), (.08, .1), (0, .1)]; real.sweep('Crown', [(-W / 2, D / 2, H - .1), (W / 2, D / 2, H - .1)], crown, white); real.sweep('Crown', [(W / 2, D / 2, H - .1), (W / 2, -D / 2, H - .1)], crown, white)
X = W / 2 + .12; fr = [real.plate('f', real.rect(ww, wh, 0, (wy, wz0 + wh / 2)), .09, 'X', (X, 0, 0), white, .006, holes=[real.rect(ww / 2 - .1, wh - .13, 0, (wy + s * (ww / 4 - .01), wz0 + wh / 2)) for s in (-1, 1)])] + [real.box('g', (.03, ww / 2 - .1, .022), (X + .05, wy + s * (ww / 4 - .01), wz0 + wh * t), white, .003) for s in (-1, 1) for t in (.36, .68)] + [real.box('sill', (.34, ww + .16, .04), (W / 2 + .05, wy, wz0 - .02), white, .01)]
real.join('Window', fr); real.box('Daylight', (.01, ww + 1, wh + 1), (W / 2 + .8, wy, wz0 + wh / 2), M('#dcebf5', 0, 1, 1.2), 0)
real.sweep('Curtain rail', [(W / 2 - .1, wy - 1.45, 2.52), (W / 2 - .1, wy + 1.45, 2.52)], .013, brass)
for s in (-1, 1): real.sheet('Curtain', lambda u, v, s=s: (W / 2 - .1 + (.045 + .02 * (1 - v)) * math.sin(u * 60 + s) , wy + s * (1.38 - u * (.42 + .05 * math.sin(v * 3))), .03 + v * 2.47), 90, 14, .004, linen); real.join('Rings', [real.sweep('r', [(W / 2 - .1 + .022 * math.cos(a), wy + s * (1.36 - i * .07), 2.515 + .022 * math.sin(a)) for a in [6.283 * k / 14 for k in range(14)]], .003, brass, closed=True, sides=6) for i in range(7)])
# Sofa: a frame on turned legs, arms and cushions that bulge, with piping along every seam.
SX, SY, SW = -.55, D / 2 - .62, 2.25
def pad(name, size, at, m, turn=(0, 0, 0), power=5.0, seam=True):
    """A cushion: soft box, a little saggy, with a cord around its middle."""
    o = real.blob(name, size, (0, 0, 0), m, power, 40); w, d, h = (a / 2 for a in size); flat = min(range(3), key=lambda i: size[i]); P = [o]
    for v in o.data.vertices: x, y, z = v.co; v.co = [c + .006 * math.sin(x * 19 + at[0] * 9) * math.sin(y * 23 + z * 17) for c in v.co]
    if seam:
        ax = [a for a in range(3) if a != flat]; ring = []
        for i in range(56): a = 6.283 * i / 56; c, s = math.cos(a), math.sin(a); p = [0, 0, 0]; r = lambda t: math.copysign(abs(t) ** (2 / power), t); p[ax[0]] = r(c) * size[ax[0]] / 2; p[ax[1]] = r(s) * size[ax[1]] / 2; ring.append(p)
        P.append(real.sweep('cord', ring, .006, piping if m is sofa else m, closed=True, sides=8))
    o = real.join(name, P); o.location = at; o.rotation_euler = [math.radians(a) for a in turn]; return o
real.box('Sofa frame', (SW, .82, .2), (SX, SY, .24), sofa, .03); real.blob('Sofa back', (SW, .2, .62), (SX, SY + .33, .55), sofa, 7, 40)
for s in (-1, 1): real.blob('Sofa arm', (.2, .86, .46), (SX + s * (SW / 2 + .02), SY, .4), sofa, 5, 40); real.sweep('Arm cord', [(SX + s * (SW / 2 + .02) + .086 * math.cos(a) * 1.05, SY - .4, .4 + .2 * math.sin(a)) for a in [6.283 * k / 40 for k in range(40)]], .005, piping, closed=True)
for i in (-1, 0, 1): pad('Seat cushion', (.71, .72, .19), (SX + i * .7, SY - .07, .42), sofa); pad('Back cushion', (.7, .2, .5), (SX + i * .7, SY + .2, .72), sofa, (-11, random.uniform(-2, 2), 0), 4.2)
for s in (-1, 1):
    for y in (-.32, .32): real.lathe('Leg', [(.014, 0), (.024, .13), (.03, .15), (0, .15)], walnut, (SX + s * (SW / 2 - .1), SY + y, 0))
pad('Cushion', (.44, .16, .44), (SX - .84, SY + .0, .72), rust, (-20, 12, 14), 3.2); pad('Cushion', (.4, .15, .4), (SX - .56, SY - .1, .69), cream, (-26, -8, -6), 3.2); pad('Cushion', (.42, .15, .42), (SX + .82, SY - .02, .7), mustard, (-22, -14, -12), 3.2)
def throw(u, v): x = SX + .3 + u * .42 + .02 * math.sin(v * 7); t = v * 1.5; return (x, SY + .26 - min(t, .72) - .02 * math.sin(u * 9), .528 + .008 * math.sin(u * 16) * math.sin(v * 13)) if t < .72 else (x + .012 * math.sin(u * 14), SY - .47 - .012 * math.sin(u * 17 + 1), .52 - (t - .72) * .55)
real.sheet('Throw', throw, 26, 40, .008, cream)
# Rug with fringe, coffee table with books, mug and bowl.
rug = M('#ffffff', 0, 1, base='#d9c9a8', repeat=1.2, layers=[{'kind': 'Weave', 'color': '#c2ae86', 'scale': [30, 30], 'opacity': .6, 'cover': .5, 'height': .5}, {'kind': 'Stripes', 'color': '#8a3f2c', 'scale': [1, 4], 'opacity': .55, 'cover': .2, 'sharp': .8}, {'kind': 'Scales', 'color': '#3f5a63', 'scale': [6, 6], 'opacity': .45, 'cover': .3}, {'kind': 'Noise', 'color': '#b59c74', 'scale': [5, 5], 'opacity': .3, 'cover': .4}])
real.box('Rug', (2.7, 1.75, .016), (SX, .05, .009), rug, .005); f = real.box('f', (.05, .004, .003), (0, 0, 0), M('#d9ccb0', 0, 1), 0); real.copies('Fringe', f, [((SX + s * 1.375, .05 - .87 + i * .0125, .005), (0, 0, random.uniform(-16, 16))) for s in (-1, 1) for i in range(140)])
tx, ty = SX + .1, .1; real.plate('Table top', real.curve([(-.6, 0), (-.5, .27), (0, .33), (.5, .27), (.6, 0), (.5, -.27), (0, -.33), (-.5, -.27)], 8, True), .032, 'Z', (tx, ty, .37), M('#80573a', texture='Wood', repeat=1.0, along='X'), .01); real.plate('Shelf', real.curve([(-.45, 0), (-.36, .19), (.36, .19), (.45, 0), (.36, -.19), (-.36, -.19)], 6, True), .018, 'Z', (tx, ty, .15), walnut, .006)
for a in (-1, 1):
    for c in (-1, 1): real.sweep('Table leg', [(tx + a * .46, ty + c * .22, 0.018), (tx + a * .4, ty + c * .16, .37)], lambda t: .014 + .01 * t, wz)
def book(x, y, z, size, turn, c):
    w, d, h = size; cv = M(c, 0, .7); o = real.join('Book', [real.box('p', (w - .008, d - .01, h - .006), (.002, 0, 0), M('#ece4d2', 0, 1), .001), real.box('c', (w, d, .003), (0, 0, h / 2 - .0015), cv, .001), real.box('c', (w, d, .003), (0, 0, -h / 2 + .0015), cv, .001), real.box('s', (.003, d, h), (-w / 2 + .0015, 0, 0), cv, .001)]); o.location = (x, y, z + h / 2); o.rotation_euler[2] = math.radians(turn)
book(tx - .22, ty + .02, .402, (.21, .28, .03), 9, '#2f4858'); book(tx - .215, ty + .025, .433, (.18, .25, .024), -7, '#b5502f'); book(tx + .1, ty, .168, (.22, .3, .035), 80, '#d9b25a'); book(tx + .1, ty, .204, (.2, .27, .025), 86, '#6b7f5a')
real.lathe('Mug', [(0, .004), (.036, 0), (.04, .01), (.041, .085), (.038, .088), (.035, .085), (.034, .06), (0, .06)], M('#dfe3df', 0, .25), (tx + .08, ty - .14, .402)); real.sweep('Mug handle', real.curve([(tx + .118, ty - .14, .47), (tx + .15, ty - .14, .465), (tx + .15, ty - .14, .43), (tx + .119, ty - .14, .422)], 5), .005, M('#dfe3df', 0, .25)); real.lathe('Coffee', [(.0345, 0), (0, .001), (0, -.001), (.0345, 0)], M('#3a2115', 0, .15), (tx + .08, ty - .14, .468))
real.lathe('Bowl', [(0, .012), (.05, .012), (.055, 0), (.065, .004), (.13, .06), (.145, .085), (.138, .086), (.12, .062), (.05, .022), (0, .02)], M('#b96f45', texture='Wood', repeat=.5), (tx + .34, ty + .05, .402)); [real.blob('Lemon', (.066, .058, .056), (tx + .34 + a, ty + .05 + c, .45 + e), M('#e3b92f', 0, .5), 2.1, 16).rotation_euler.__setitem__(2, a * 40) for a, c, e in ((-.04, .02, 0), (.035, .035, .002), (.01, -.04, .003), (.0, .01, .042))]
# Shelves with books that lean and differ, framed prints, floor lamp, plant.
for k, z in enumerate((1.62, 2.02)):
    real.box('Wall shelf', (1.7, .2, .03), (SX + .05, D / 2 - .1, z), walnut, .004); x = SX - .74; [real.box('Shelf bracket', (.02, .17, .02), (SX + .05 + s * .6, D / 2 - .09, z - .025), brass, .003) for s in (-1, 1)]
    while x < SX + (.1 if k else .45):
        t, h, d = random.uniform(.018, .045), random.uniform(.17, .27), random.uniform(.12, .16); real.box('Spine', (t, d, h), (x + t / 2, D / 2 - .17 + d / 2 - .02, z + .015 + h / 2), M(random.choice(('#2f4858', '#b5502f', '#d9b25a', '#6b7f5a', '#e6ddc8', '#7a2f35', '#39424a', '#a88b6a')), 0, .75), .002); random.random() < .5 and real.box('Label', (t * .7, .002, .03), (x + t / 2, D / 2 - .191, z + h * .75), brass, 0); x += t + .0015
real.lathe('Vase', [(0, 0), (.045, 0), (.075, .07), (.06, .16), (.028, .21), (.036, .235), (.03, .235), (.022, .21), (0, .1)], M('#3f5f66', .1, .25), (SX + .72, D / 2 - .1, 1.635)); real.lathe('Bowl small', [(0, 0), (.03, 0), (.07, .06), (.066, .062), (0, .01)], pot, (SX + .4, D / 2 - .1, 2.035)); real.blob('Stone', (.09, .07, .06), (SX + .62, D / 2 - .1, 2.065), M('#8d8a84', texture='Marble', repeat=.2), 2.4, 20)
def picture(x, z, w, h, seed):
    r = random.Random(seed); y = D / 2 - .012; P = [real.plate('f', real.rect(w, h, 0, (x, z)), .025, 'Y', (0, y - .014, 0), black if seed % 2 else oak, .003, holes=[real.rect(w - .04, h - .04, 0, (x, z))]), real.box('mat', (w - .03, .004, h - .03), (x, y, z), M('#f3efe6', 0, .95), 0)]; cols = ['#b4623c', '#2f4858', '#d9b25a', '#6b7f5a', '#1f2a30']
    for i in range(4): c = (x + r.uniform(-.12, .12) * w, z + r.uniform(-.16, .16) * h); a = r.uniform(.1, .2) * w; P.append(real.plate('shape', real.circle(a, c, 40, r.uniform(.6, 1.3)) if i % 2 else real.rect(a * 1.6, a * 2, a * .3, c), .0015, 'Y', (0, y - .004 - i * .0012, 0), M(r.choice(cols), 0, .95), 0))
    real.join('Print', P)
picture(1.35, 1.62, .5, .7, 3); picture(1.98, 1.76, .38, .5, 6); picture(1.98, 1.24, .38, .38, 9)
lx, ly = 1.02, D / 2 - .4; real.lathe('Lamp foot', [(0, 0), (.15, 0), (.15, .012), (.02, .025), (.012, .05), (0, .05)], black, (lx, ly, 0)); real.sweep('Lamp pole', real.curve([(lx, ly, .03), (lx, ly, 1.3), (lx - .08, ly - .03, 1.62), (lx - .3, ly - .1, 1.68)], 8), .01, brass); real.lathe('Lamp shade', [(.07, .2), (.17, 0), (.167, 0), (.067, .2), (.07, .2)], M('#f0e2c0', 0, .9, .5), (lx - .3, ly - .1, 1.47), steps=40); real.blob('Lamp bulb', (.07, .07, .09), (lx - .3, ly - .1, 1.55), M('#ffe0a8', 0, .3, 3), 2, 16); real.light(name='Lamp glow', light='Point', position=(lx - .3, ly - .1, 1.4), color='#FFC98A', brightness=1.6, range=3.4)
px, py = W / 2 - .45, D / 2 - .5; real.lathe('Plant pot', [(0, 0), (.14, 0), (.19, .3), (.19, .33), (.17, .33), (.165, .28), (0, .28)], pot, (px, py, 0)); real.lathe('Soil', [(.165, 0), (0, .01), (0, -.01), (.165, 0)], M(texture='Dirt', repeat=.4), (px, py, .285)); P = []
for i in range(15):                                           # big leaves on bent stalks, each with a fold and a droop
    a = i * 2.4; r = random.uniform(.16, .42); z = random.uniform(.75, 1.5); tip = (px + math.cos(a) * r, py + math.sin(a) * r, z); P.append(real.sweep('stalk', real.curve([(px + math.cos(a) * .03, py + math.sin(a) * .03, .28), (px + math.cos(a) * r * .35, py + math.sin(a) * r * .35, z * .7), tip], 6), lambda t: .008 - .004 * t, leafm[1], sides=6)); L = random.uniform(.24, .36); c, s = math.cos(a), math.sin(a)
    def leaf(u, v, a=a, tip=tip, L=L, c=c, s=s): w = L * .36 * math.sin(math.pi * min(1, v * .93 + .05)) ** .7 * (1 - .28 * v); q = (u - .5) * 2 * w; f = v * L; return (tip[0] + c * f * .9 - s * q, tip[1] + s * f * .9 + c * q, tip[2] + .1 * L * math.sin(v * 3) - L * .75 * v * v + abs(q) * .35)
    P.append(real.sheet('leaf', leaf, 8, 12, .0015, leafm[i % 3]))
real.join('Plant', P); real.lighting(time_of_day=9.5, baseplate=False)
```

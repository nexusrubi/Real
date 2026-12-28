---
name: city
description: City blocks, streets, downtowns, villages and neighborhoods with many different buildings.
---
# Cities and streets

1. Streets first. A lane is 3.3 wide, parking 2.2, a sidewalk 2.5 to 4 with a curb 0.15 high, an alley 4. A block is 60 to 100 long. Break the grid once with a diagonal street, a square or a river, or it looks like a spreadsheet.
2. Buildings meet the sidewalk in one line and touch each other. Vary the width from 8 to 20 and the height from its neighbor by at least a storey. Tallest in the middle, falling off to the edge.
3. Every building has three parts: a ground floor 4 high with shops, awnings, signs and doors, a repeating middle, and a top with a cornice, tanks, vents, stairs and antennas. Never a plain box with a texture.
4. Write one building function with a style, floors, bays and a seed, and call it for every lot. Three to five styles are enough: brick, glass, concrete, old stone.
5. Windows are the pattern people see. Set them back 0.15, make them 1.2 to 1.6 wide with 1 to 1.5 of wall between. At night let about a third glow, in warm and cool white.
6. Street furniture every 15 to 25 m: lamps, trees in grates, hydrants, bins, benches, signs, traffic lights at each crossing, cables. Add lane marks, crossings, manholes, drains, patches.
7. Put all windows of one building into one mesh, and share meshes between copies of a lamp or car.
8. Look from eye height down a street. The eye should end on something.

## Example

One block of a street with six different houses, shops, a fire escape and everything on the sidewalk. Copy this level of detail:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, math, random, real
random.seed(21)
M = real.mat
brick = [M(c, texture='Brick', repeat=1.5) for c in ('#f0e2d8', '#cfa58f', '#b9aba4')]; plaster = [M(c, texture='Concrete', repeat=2.5) for c in ('#efe3c8', '#cfd6d2', '#d8b79c')]
stone = M('#efe8da', texture='Concrete', repeat=1.6); iron = M('#1f2326', .6, .5); tar = M('#77777a', texture='Asphalt', repeat=1.6); road = M('#a8a8ac', texture='Asphalt', repeat=1.8); walk = M('#cfcac0', base='#96938c', repeat=1.5, layers=[{'kind': 'TileTone', 'color': '#87847d', 'scale': [2, 2], 'opacity': .7, 'cover': .5}, {'kind': 'Noise', 'color': '#77746e', 'scale': [9, 9], 'opacity': .35, 'cover': .4}, {'kind': 'Tiles', 'color': '#55524d', 'scale': [2, 2], 'cover': .06, 'sharp': .9, 'height': -.9}])
white = M('#c9c7bf', 0, .8); yellow = M('#c79a2b', 0, .8); frame = [M('#e6e0d2', 0, .5), M('#27322f', 0, .45), M('#5b2a22', 0, .45)]; wood = M('#9a7a58', texture='Wood', repeat=.8); leafm = [M(c, 0, .8) for c in ('#5c8a35', '#74a03f', '#4a7a30')]
glass = M('#1b2935', .4, .05); shop = M('#e0a45c', 0, .8, .3); lit = [M('#ffcf8c', 0, .5, .7), M('#ffe2b4', 0, .5, .6), M('#cfe2f2', 0, .5, .45)]; shade = M('#d9d0bb', 0, .95); lamp = M('#ffdca6', 0, .3, 2.5)

def facade(name, x, w, floors, style, wall, fr, d=11.0):
    """One narrow city house: shop below, windows set back in a wall with holes, cornice, roof clutter."""
    F = 0; G = 4.0; S = 3.3; H = G + floors * S + .5; n = max(2, round(w / 2.3)); ww, wh = min(1.25, w / n - .75), 1.95; cx = [x - w / 2 + w * (i + .5) / n for i in range(n)]; P = []
    holes = [real.rect(ww, wh, 0, (c, G + f * S + .75 + wh / 2)) for f in range(floors) for c in cx]
    real.plate(name + ' wall', [(x - w / 2, G), (x + w / 2, G), (x + w / 2, H), (x - w / 2, H)], .35, 'Y', (0, F, 0), wall, 0, holes=holes); real.box(name + ' body', (w - .02, d - .36, H - .4), (x, F + .35 + (d - .36) / 2, (H - .4) / 2), wall, 0)
    for f in range(floors):
        for c in cx:
            z = G + f * S + .75; y = F + .2; on = random.random() < .28
            P.append(real.box('sill', (ww + .3, .32, .1), (c, F + .06, z - .05), stone, .012))
            if style == 0: P.append(real.plate('arch', [(c + (ww / 2 + .16) * math.cos(a), z + wh + .02 + .3 * math.sin(a)) for a in [math.pi * i / 10 for i in range(11)]], .09, 'Y', (0, F - .07, 0), stone, .012))
            elif style == 1: P.append(real.box('head', (ww + .34, .2, .16), (c, F - .02, z + wh + .1), stone, .015)); P.append(real.box('cap', (ww + .46, .28, .06), (c, F - .04, z + wh + .2), stone, .01))
            else: P.append(real.plate('surround', real.rect(ww + .32, wh + .32, 0, (c, z + wh / 2)), .06, 'Y', (0, F - .05, 0), stone, .008, holes=[real.rect(ww, wh, 0, (c, z + wh / 2))]))
            P.append(real.plate('frame', real.rect(ww, wh, 0, (c, z + wh / 2)), .08, 'Y', (0, y, 0), fr, .004, holes=[real.rect(ww / 2 - .09, wh / 2 - .1, 0, (c + sx * (ww / 4 - .015), z + wh / 2 + sz * (wh / 4 - .015))) for sx in (-1, 1) for sz in (-1, 1)]))
            P.append(real.box('glass', (ww - .08, .02, wh - .08), (c, y + .05, z + wh / 2), random.choice(lit) if on else glass, 0))
            if not on and random.random() < .6: h = random.uniform(.25, .9); P.append(real.box('blind', (ww - .14, .008, h), (c, y + .034, z + wh - .06 - h / 2), shade, 0))
            if random.random() < .1: P.append(real.box('ac', (.62, .42, .42), (c, F - .12, z + .24), M('#b9bab5', .2, .6), .015)); P += [real.box('ac slat', (.5, .01, .02), (c, F - .335, z + .1 + k * .05), iron, 0) for k in range(6)]
    # shop front: piers, tall panes over a low panel, a lit room behind, sign board, awning
    P += [real.box('pier', (.42, .5, 3.35), (x + s * (w / 2 - .21), F + .2, 1.68), stone, .02) for s in (-1, 1)]; P.append(real.box('sign', (w - .06, .34, .62), (x, F + .02, 3.5), fr, .02)); P.append(real.box('sign top', (w + .08, .5, .1), (x, F - .02, 3.86), stone, .02))
    door = x + random.choice((-1, 1)) * (w / 2 - 1.15); lo, hi = x - w / 2 + .42, x + w / 2 - .42; P.append(real.box('room', (hi - lo, .02, 2.6), ((lo + hi) / 2, F + .345, 1.9), shop, 0)); P.append(real.box('panel', (hi - lo, .16, .5), ((lo + hi) / 2, F + .2, .3), fr, .02)); k = max(2, round((hi - lo) / 1.5))
    P += [real.box('mullion', (.07, .14, 2.9), (lo + (hi - lo) * i / k, F + .2, 1.75), fr, .006) for i in range(k + 1)]; P.append(real.box('transom', (hi - lo, .12, .07), ((lo + hi) / 2, F + .2, 2.55), fr, .006))
    P += [real.box('goods', (random.uniform(.2, .5), .06, random.uniform(.3, 1.0)), (random.uniform(lo + .4, hi - .4), F + .29 - .012 * len(P) % .05, .75 + random.uniform(.05, .4)), random.choice(plaster + frame), .01) for _ in range(7)]
    P.append(real.box('door', (.98, .07, 2.3), (door, F + .12, 1.2), fr, .008)); P.append(real.box('door glass', (.72, .03, 1.45), (door, F + .085, 1.5), glass, 0)); P.append(real.sweep('handle', [(door + .36, F + .08, 1.0), (door + .36, F + .02, 1.03), (door + .36, F + .02, 1.37), (door + .36, F + .08, 1.4)], .014, M('#c9a45a', 1, .3)))
    if style != 2:                                            # striped awning with a scalloped edge
        cl = [M(random.choice(('#8c2f2b', '#2c5b4a', '#2d4668', '#a8742c')), 0, .95), M('#e8e0ce', 0, .95)]; ns = int((w - .9) / .3); x0 = x - ns * .15
        for i in range(ns):
            a = x0 + i * .3; q = [(a, F, 3.15), (a + .3, F, 3.15), (a + .3, F - 1.25, 2.62), (a, F - 1.25, 2.62)]; low = [(a + .3 * t, F - 1.25, 2.62 - .2 - .06 * math.sin(math.pi * t)) for t in (1, .75, .5, .25, 0)]
            me = bpy.data.meshes.new('awn'); me.from_pydata(q + low, [], [(3, 2, 1, 0), (3, 8, 7, 6, 5, 4, 2)]); me.materials.append(cl[i % 2]); o = bpy.data.objects.new('awn', me); bpy.context.collection.objects.link(o); m = o.modifiers.new('s', 'SOLIDIFY'); m.thickness = .012; P.append(o)
    # cornice, roof edge, water tank, stair house, vents
    prof = [(0, 0), (.08, 0), (.1, .12), (.3, .2), (.34, .36), (.48, .42), (.48, .55), (0, .55)]; P.append(real.sweep('cornice', [(x - w / 2, F, H - .5), (x + w / 2, F, H - .5)], prof, stone if style else fr)); nb = max(3, int(w / .55))
    P += [real.plate('bracket', [(F, H - .3), (F - .3, H - .32), (F - .26, H - .42), (F - .08, H - .8), (F, H - .84)], .12, 'X', (x - w / 2 + (i + .5) * w / nb - .06, 0, 0), stone if style else fr, .01) for i in range(nb)]
    P.append(real.box('roof', (w - .1, d - .1, .06), (x, F + d / 2, H - .36), tar, 0)); P.append(real.box('parapet', (w, .3, .5), (x, F + .15, H + .12), wall, .01)); P.append(real.box('coping', (w + .04, .4, .08), (x, F + .15, H + .4), stone, .015))
    P.append(real.box('stairs', (2.2, 3, 2.4), (x + w * .2, F + d * .6, H + .85), wall, .02)); P += [real.lathe('vent', [(.12, 0), (.12, .8), (.2, .82), (.2, 1.0), (0, 1.08)], M('#9b9d9c', .8, .5), (x - w * .3 + i * .7, F + 3, H - .33)) for i in range(2)]
    real.join(name, P); return H
def tank(x, y, z):
    P = [real.lathe('t', [(1.15, 0), (1.12, 2.3), (0, 2.3), (0, 0)], M('#b99872', texture='Planks', repeat=1.2, along='Z'), (x, y, z + 2.2)), real.lathe('r', [(1.3, 0), (0, .85)], tar, (x, y, z + 4.5))] + [real.lathe('h', [(1.17, 0), (1.17, .05), (1.13, .05), (1.13, 0), (1.17, 0)], iron, (x, y, z + 2.35 + k * .42)) for k in range(5)]
    P += [real.sweep('leg', [(x + a * .85, y + b * .85, z), (x + a * .75, y + b * .75, z + 2.2)], .07, iron) for a in (-1, 1) for b in (-1, 1)] + [real.sweep('brace', [(x + a * .85, y - .85 * a * c, z + .2), (x + a * .78 * c * -1 if False else x - a * .78, y - .78 * a * c, z + 2.0)], .03, iron) for a in (-1, 1) for c in (-1, 1)] + [real.lathe('deck', [(1.25, 0), (1.25, .1), (0, .1), (0, 0)], iron, (x, y, z + 2.12))]; real.join('Water tank', P)
def fire_escape(x, floors):
    P = []; G, S = 4.0, 3.3; w = 3.0
    for f in range(floors):
        z = G + f * S + .55; P += [real.box('slat', (w, .035, .02), (x, -.12 - k * .085, z), iron, 0) for k in range(12)] + [real.box('edge', (w, .05, .07), (x, -1.12, z), iron, 0)] + [real.sweep('bracket', [(x + s * w * .48, 0, z - .65), (x + s * w * .48, -1.08, z - .03)], .02, iron, sides=6) for s in (-1, 1)]
        P += [real.box('bar', (.016, .016, .95), (x - w / 2 + i * w / 20, -1.13, z + .48), iron, 0) for i in range(21)] + [real.box('bar', (.016, .016, .95), (x + s * w / 2, -.1 - i * .17, z + .48), iron, 0) for s in (-1, 1) for i in range(6)] + [real.sweep('rail', [(x - w / 2, 0, z + .97), (x - w / 2, -1.13, z + .97), (x + w / 2, -1.13, z + .97), (x + w / 2, 0, z + .97)], .02, iron, sides=6)]
        if f < floors - 1:
            for k in range(13): t = k / 12; P.append(real.box('tread', (.2, .5, .02), (x - 1.1 + t * 2.1, -.62, z + t * S), iron, 0))
            P += [real.sweep('string', [(x - 1.2, y, z), (x + 1.1, y, z + S)], .025, iron, sides=6) for y in (-.38, -.86)] + [real.sweep('hand', [(x - 1.2, -.88, z + .85), (x + 1.1, -.88, z + S + .85)], .015, iron, sides=6)]
    real.join('Fire escape', P)
x = -19.0; k = 0; tops = []
for w, fl, st, wl in [(7, 3, 0, brick[0]), (6, 4, 1, plaster[0]), (7.5, 5, 0, brick[1]), (5.5, 3, 2, plaster[1]), (7, 4, 1, brick[2]), (6, 3, 2, plaster[2])]: tops.append((x + w / 2, facade(f'House {k}', x + w / 2, w, fl, st, wl, frame[k % 3]), w, fl)); x += w; k += 1
fire_escape(tops[2][0] + .1, 5); tank(tops[2][0] - 1.4, 7, tops[2][1] - .35); tank(tops[0][0], 6, tops[0][1] - .35)

# The street: curb, lanes, crossing, patches, drains, manholes.
real.box('Road', (44, 11, .1), (0, -9.2, -.05), road, 0); real.box('Sidewalk', (44, 3.7, .16), (0, -1.85, .08), walk, .02); real.box('Curb', (44, .16, .17), (0, -3.76, .083), stone, .02); real.box('Far sidewalk', (44, 3, .16), (0, -16.2, .08), walk, .02); real.join('Paint', [real.box('l', (2.6, .13, .012), (-20 + i * 5, -9.2, .006), yellow, 0) for i in range(9)] + [real.box('z', (.5, 7.6, .012), (9.2 + i * .95, -9.2, .006), white, 0) for i in range(5)] + [real.box('s', (30, .1, .012), (-7, -6.1, .006), white, 0)])
patch = M('#6f7074', texture='Asphalt', repeat=1.1); [real.plate('Patch', real.rect(a, b, .1, (px, py)), .006, 'Z', (0, 0, 0), patch, 0) for a, b, px, py in ((3, 1.3, -8, -7.4), (1.2, 4, 2.5, -10.5), (2, 1, 15.5, -7))]
for mx, my in ((-3, -8), (6, -10.6)): real.plate('Manhole', real.circle(.36, (mx, my), 32), .012, 'Z', (0, 0, 0), iron, .002); real.join('Manhole bumps', [real.box('b', (.05, .05, .006), (mx + i * .1, my + j * .1, .014), iron, 0) for i in range(-3, 4) for j in range(-3, 4) if i * i + j * j < 10])
def lamp_post(x):
    y = -3.2; real.join('Street lamp', [real.lathe('base', [(.2, 0), (.2, .1), (.13, .25), (.1, .8), (.065, .9), (.05, 4.6), (.07, 4.65), (0, 4.7)], iron, (x, y, .16)), real.sweep('arm', real.curve([(x - .75, y, 4.6), (x - .55, y, 4.95), (x, y, 4.75), (x + .55, y, 4.95), (x + .75, y, 4.6)], 6), .028, iron)] + [real.lathe('hat', [(.03, .3), (.07, .26), (.22, .06), (.22, 0), (0, .06)], iron, (x + s * .75, y, 4.35)) for s in (-1, 1)] + [real.blob('bulb', (.3, .3, .34), (x + s * .75, y, 4.25), lamp, 2, 16) for s in (-1, 1)])
for lx in (-14, -1, 12): lamp_post(lx); real.light(name='Lamp light', light='Point', position=(lx, -3.6, 4.0), color='#FFC98A', brightness=2.2, range=9)
def tree(x, s):
    r = random.Random(s); y = -2.9; P = [real.sweep('t', [(x, y, .1), (x + .05, y, 1.6), (x, y + .05, 2.7), (x + .1, y, 3.6)], lambda t: .11 - .07 * t, M('#cdbba4', texture='Bark', repeat=.8))]; tips = []
    for i in range(13): a = r.uniform(0, 6.28); z = r.uniform(2.1, 3.4); q = (x + math.cos(a) * r.uniform(.6, 1.2), y + math.sin(a) * r.uniform(.6, 1.1), z + r.uniform(.6, 1.3)); P.append(real.sweep('b', [(x, y, z), ((x * 1.2 + q[0] * .8) / 2, (y * 1.2 + q[1] * .8) / 2, z + .25), q], lambda t: .035 - .025 * t, M('#cdbba4', texture='Bark', repeat=.8), sides=6)); tips += [q, ((x + q[0]) / 2, (y + q[1]) / 2, (z + q[2]) / 2 + .3)]
    real.join('Tree', P); me = bpy.data.meshes.new('l'); me.from_pydata([(0, 0, 0), (.05, .07, .01), (0, .17, -.01), (-.05, .07, .01)], [], [(0, 1, 2), (0, 2, 3)]); o = bpy.data.objects.new('l', me); bpy.context.collection.objects.link(o)
    real.copies('Leaves', o, [((q[0] + r.gauss(0, .3), q[1] + r.gauss(0, .3), q[2] + r.gauss(0, .26)), (r.uniform(-70, 40), r.uniform(-50, 50), r.uniform(0, 360)), r.uniform(.8, 1.3), r.randrange(3)) for q in tips for _ in range(85)], leafm); real.plate('Tree grate', real.rect(1.3, 1.3, .03, (x, y)), .02, 'Z', (0, 0, .155), iron, .003, holes=[real.circle(.2, (x, y), 20)] + [real.rect(.05, .5, 0, (x + i * .11, y + j * .33)) for i in (-5, -4, -3, 3, 4, 5) for j in (-1, 1)])
for tx in (-17.5, -7.5, 5.5, 16.5): tree(tx, int(tx * 2))
def bench(x):
    y = -2.6; P = [real.box('s', (1.7, .09, .035), (x, y + i * .11, .62), wood, .008) for i in range(4)] + [real.box('b', (1.7, .03, .1), (x, y + .42 + i * .03, .78 + i * .14), wood, .008, (-14, 0, 0)) for i in range(3)]
    for s in (-.7, .7): P.append(real.sweep('leg', real.curve([(x + s, y - .06, .16), (x + s, y, .4), (x + s, y - .04, .6), (x + s, y + .36, .6), (x + s, y + .5, 1.12)], 5), .022, iron)); P.append(real.sweep('leg', [(x + s, y + .42, .16), (x + s, y + .34, .6)], .022, iron))
    real.join('Bench', P)
bench(-4.4); bench(8.6)
red = M('#a3231d', .1, .4); real.join('Hydrant', [real.lathe('h', [(.17, 0), (.17, .05), (.11, .07), (.11, .5), (.14, .52), (.14, .57), (.1, .66), (.03, .72), (.03, .78), (0, .78)], red, (3.2, -3.3, .16))] + [real.lathe('n', [(.06, 0), (.06, .08), (.075, .08), (.075, .13), (0, .13)], red, (3.2 + s * .08, -3.3, .56), 'X' if s > 0 else '-X') for s in (-1, 1)])
real.join('Bin', [real.lathe('b', [(.2, 0), (.27, .85), (.29, .85), (.29, .9), (.25, .9), (.24, .3), (0, .3)], iron, (-10.4, -3.2, .16))] + [real.box('s', (.03, .01, .72), (-10.4 + .262 * math.cos(a), -3.2 + .262 * math.sin(a), .6), M('#39423f', .5, .5), 0, (0, 0, math.degrees(a) + 90)) for a in [2 * math.pi * i / 20 for i in range(20)]])
real.lighting(time_of_day=17.5, baseplate=False)
```

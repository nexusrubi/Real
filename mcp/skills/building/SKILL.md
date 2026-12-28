---
name: building
description: Houses, shops, towers and any single building, with real walls, windows and roofs.
---
# Buildings

Real sizes: a storey is 2.8 to 3.2 m, a door 2.05 by 0.9, a sill at 0.9, a stair step 0.17 high and 0.28 deep, a wall 0.25 to 0.4 thick, a railing 1.0.
1. Walls are plates with thickness and holes for every opening, so windows sit back 10 to 15 cm. Never paint windows onto a wall.
2. A window is an outer frame, sash, glazing bars, glass, sill with a drip edge and a lintel. Write one function and call it for each. Doors have a frame, panels pressed in, hinges, handle, threshold, step.
3. Roof: rafters that show under the eaves, 40 to 60 cm of overhang, ridge, tiles or shingles in rows with small random turns, gutter as a sweep of a half round with brackets, downpipes, chimney with a cap and flashing.
4. What makes it real: plinth, corner stones, cornice as a sweep, balcony with a railing, lamps, vents, cables, house number, mailbox, steps, paving, planting against the wall.
5. Use the texture op for brick, plaster, wood and tiles, with repeat set to the real size.
6. Inside, if it can be seen: floors, skirting, stairs, furniture, a lamp that glows.
Put repeated parts such as tiles and bricks into one mesh with bmesh or real.join.

## Example

A finished brick town house, from the plinth to the chimney pots. Copy this level of detail:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, math, random, real
random.seed(3)
W, D, H1, H2, T = 8.4, 7.0, 3.3, 2.9, .3                       # width, depth, storeys, wall thickness
H = H1 + H2; F = -D / 2                                       # wall height, front of the house
brick = real.mat('#f2e4da', texture='Brick', repeat=1.35)
stone = real.mat('#efe6d4', texture='Concrete', repeat=1.4)
slate = [real.mat(c, 0, .55) for c in ('#3b4149', '#454c55', '#31363d', '#4d5059')]
white = real.mat('#e9e5da', 0, .5); door = real.mat('#1d3b34', 0, .3); dark = real.mat('#17181a', .4, .5); brass = real.mat('#b98a3c', 1, .3)
glass = real.mat('#1a2a35', .2, .04); warm = real.mat('#ffcf8a', 0, .6, .55); cloth = real.mat('#e4dcc8', 0, .95); lead = real.mat('#7d8388', .8, .5)
leaf = real.mat('#3f5f2c', texture='Grass', repeat=.6); soil = real.mat(texture='Dirt', repeat=1); paving = real.mat('#d8d2c6', texture='Stone wall', repeat=2.2); grass = real.mat(texture='Grass', repeat=2.4)

def window(x, z, w, h, y=F, lit=False):
    """Set back in the wall: stone sill and lintel, frame, two sashes with bars, glass, curtains."""
    y0 = y + .13; p = []
    p.append(real.box('sill', (w + .3, .42, .09), (x, y + .1, z - .045), stone, .015)); p.append(real.box('drip', (w + .3, .05, .04), (x, y - .09, z - .1), stone, .008))
    lintel = [(x - w / 2 - .2, z + h), (x + w / 2 + .2, z + h), (x + w / 2 + .28, z + h + .28), (x - w / 2 - .28, z + h + .28)]
    p.append(real.plate('lintel', lintel, .12, 'Y', (0, y - .05, 0), stone, .012)); p.append(real.plate('key', [(x - .09, z + h - .03), (x + .09, z + h - .03), (x + .14, z + h + .34), (x - .14, z + h + .34)], .1, 'Y', (0, y - .09, 0), stone, .012))
    p.append(real.plate('frame', real.rect(w, h, 0, (x, z + h / 2)), .12, 'Y', (0, y0, 0), white, .006, holes=[real.rect(w - .12, h - .12, 0, (x, z + h / 2))]))
    for k in (0, 1):                                          # the upper sash sits in front of the lower one
        sh = (h - .12) / 2 + .02; cz = z + .06 + sh / 2 + k * ((h - .12) / 2 - .02); sy = y0 + .055 - k * .035; sw = w - .12
        p.append(real.plate('sash', real.rect(sw, sh, 0, (x, cz)), .035, 'Y', (0, sy, 0), white, .004, holes=[real.rect(sw - .1, sh - .1, 0, (x, cz))]))
        p.append(real.box('bar', (.022, .03, sh), (x, sy + .018, cz), white, .003)); p.append(real.box('bar', (sw, .03, .022), (x, sy + .018, cz), white, .003))
        p.append(real.box('glass', (sw - .06, .008, sh - .06), (x, sy + .026, cz), warm if lit else glass, 0))
    for s in (-1, 1) if not lit else ():
        p.append(real.sheet('curtain', lambda u, v, s=s: (x + s * (w / 2 - .06 - u * w * .27), y0 + .12 + .018 * math.sin(u * 26), z + .07 + v * (h - .14)), 26, 4, .004, cloth))
    return p

# Walls are plates with holes, so every opening has real depth.
wins = [(-2.45, .95, 1.25, 1.75, False), (2.6, .95, 1.25, 1.75, True), (-2.45, H1 + .55, 1.15, 1.6, False), (0, H1 + .55, .95, 1.6, False), (2.6, H1 + .55, 1.15, 1.6, False)]
holes = [real.rect(w, h, 0, (x, z + h / 2)) for x, z, w, h, _ in wins] + [real.rect(1.2, 2.75, 0, (0, .35 + 1.375))]
real.plate('Front wall', [(-W / 2, 0), (W / 2, 0), (W / 2, H), (-W / 2, H)], T, 'Y', (0, F, 0), brick, 0, holes=holes)
side = [(F + T, 0), (-F - T, 0), (-F - T, H), (0, H + 2.5), (F + T, H)]
sw = [(-1.3, .95, 1.0, 1.6), (1.5, .95, 1.0, 1.6), (-1.3, H1 + .55, 1.0, 1.5), (1.5, H1 + .55, 1.0, 1.5)]
for s in (-1, 1): real.plate('Side wall', side, T, 'X', (-W / 2 if s < 0 else W / 2 - T, 0, 0), brick, 0, holes=[real.rect(w, h, 0, (y, z + h / 2)) for y, z, w, h in sw])
real.plate('Back wall', [(-W / 2, 0), (W / 2, 0), (W / 2, H), (-W / 2, H)], T, 'Y', (0, -F - T, 0), brick, 0)
for i, (x, z, w, h, lit) in enumerate(wins): real.join(f'Window {i}', window(x, z, w, h, F, lit))
for s in (-1, 1):
    for i, (y, z, w, h) in enumerate(sw):
        o = real.join(f'Side window {i}', window(0, z, w, h, 0)); a, b, c = o.location; o.rotation_euler[2] = s * math.pi / 2; o.location = (s * (W / 2 - b), y + s * a, c)
real.box('Floor inside', (W - .5, D - .5, .1), (0, 0, H1), dark, 0)

# Stone: plinth, band between the storeys, corner blocks, cornice with brackets.
real.box('Plinth', (W + .16, D + .16, .42), (0, 0, .21), stone, .03); real.box('Band', (W + .12, D + .12, .16), (0, 0, H1 + .1), stone, .02)
q = []
for x in (-1, 1):
    for i in range(14): a = .5 if i % 2 else .32; q.append(real.box('q', (a, .82 - a, .37), (x * (W / 2 - a / 2 + .035), F + (.82 - a) / 2 - .035, .42 + i * .41 + .2), stone, .02))
real.join('Corner stones', q)
prof = [(0, 0), (.1, 0), (.12, .08), (.24, .12), (.26, .2), (.36, .24), (.36, .32), (0, .32)]
real.sweep('Cornice', [(-W / 2 - .02, F, H - .3), (W / 2 + .02, F, H - .3)], prof, stone)
real.join('Brackets', [real.plate('b', [(F, H - .32), (F - .22, H - .32), (F - .2, H - .4), (F - .06, H - .62), (F, H - .64)], .12, 'X', (-W / 2 + .3 + i * (W - .6) / 11 - .06, 0, 0), white, .01) for i in range(12)])

# Roof: every slate is there, in overlapping rows.
def slates(s):
    run, up = D / 2 + .42, 2.5 + .3; L = math.hypot(run, up); cy, cz = run / L, up / L; rows = int(L / .24); V, Fc, M = [], [], []
    for r in range(rows):
        for c in range(-1, int((W + .5) / .3) + 1):
            x = -(W + .5) / 2 + (c + (r % 2) * .5) * .3; a, b = max(x + .004, -(W + .5) / 2), min(x + .296, (W + .5) / 2)
            if b - a < .03: continue
            t0, t1, j = r * .24 + random.uniform(-.008, .008), min(r * .24 + .4, L), random.uniform(0, .006); k = len(V)
            for (t, lift) in ((t0, .05 + j), (t1, .02 + j)):
                for x1 in (a, b):
                    for th in (0, .016): V.append((x1, s * (run - t * cy + (lift + th) * cz), H - .18 + t * cz + (lift + th) * cy))
            Fc += [(k, k + 2, k + 6, k + 4), (k + 1, k + 5, k + 7, k + 3), (k, k + 1, k + 3, k + 2), (k + 4, k + 6, k + 7, k + 5), (k, k + 4, k + 5, k + 1), (k + 2, k + 3, k + 7, k + 6)]; M += [random.choice((0, 0, 1, 1, 2, 3))] * 6
    if s < 0: Fc = [f[::-1] for f in Fc]                      # corners run counter-clockwise seen from outside
    me = bpy.data.meshes.new('Slates'); me.from_pydata(V, [], Fc)
    for m in slate: me.materials.append(m)
    for f, m in zip(me.polygons, M): f.material_index = m
    o = bpy.data.objects.new('Slates', me); bpy.context.collection.objects.link(o)
for s in (-1, 1):
    slates(s)
    real.plate('Roof boards', [(s * (D / 2 + .4), H - .2), (0, H + 2.6), (0, H + 2.5), (s * (D / 2 + .36), H - .3)], W + .44, 'X', (-W / 2 - .22, 0, 0), white, 0)
    real.sweep('Gutter', [(-W / 2 - .3, s * (D / 2 + .5), H - .2), (W / 2 + .3, s * (D / 2 + .5), H - .22)], [(.075 * math.cos(a), .075 * math.sin(a)) for a in [math.pi + math.pi * i / 10 for i in range(11)]] + [(.062 * math.cos(a), .062 * math.sin(a)) for a in [2 * math.pi - math.pi * i / 10 for i in range(11)]], lead)
real.sweep('Ridge', [(-W / 2 - .27, 0, H + 2.62), (W / 2 + .27, 0, H + 2.62)], .09, lead)
real.sweep('Downpipe', [(W / 2 - .12, F - .5, H - .26), (W / 2 - .12, F - .42, H - .45), (W / 2 - .12, F - .12, H - .75), (W / 2 - .12, F - .12, .25), (W / 2 - .12, F - .3, .12)], .045, lead)
for x in (-W / 2 + .55, W / 2 - .55):
    z = H + 1.4; real.box('Chimney', (.75, 1.15, 2.3), (x, .1, z + .75), brick, .01); real.box('Chimney cap', (.95, 1.35, .12), (x, .1, z + 1.96), stone, .02); real.box('Chimney neck', (.84, 1.24, .1), (x, .1, z + 1.8), stone, .02)
    for y in (-.25, .1, .45): real.lathe('Chimney pot', [(.13, 0), (.12, .3), (.15, .34), (.15, .42), (.1, .42), (.09, .1), (0, .1)], real.mat('#a4573a', 0, .85), (x, y, z + 2.02))

# The door: columns, a hood, panels pressed in, lamp, steps.
y = F + .16
real.plate('Door frame', real.rect(1.2, 2.75, 0, (0, 1.725)), .14, 'Y', (0, y - .02, 0), white, .008, holes=[real.rect(.98, 2.1, 0, (0, 1.42)), real.rect(.98, .4, 0, (0, 2.79))])
real.box('Door', (.98, .05, 2.1), (0, y + .08, 1.42), door, .004)
for x in (-.24, .24):
    for z0, h in ((.55, .62), (1.32, .95)):
        c = (x, z0 + h / 2); real.plate('Panel rim', real.rect(.38, h, 0, c), .02, 'Y', (0, y + .037, 0), door, .008, holes=[real.rect(.31, h - .07, 0, c)]); real.box('Panel', (.27, .02, h - .11), (x, y + .05, z0 + h / 2), door, .008)
real.box('Fanlight', (.98, .01, .4), (0, y + .07, 2.79), warm, 0)
for a in (-50, -25, 0, 25, 50): real.box('Fan bar', (.018, .02, .42), (math.sin(math.radians(a)) * .2, y + .055, 2.6 + math.cos(math.radians(a)) * .2), white, .002, (0, a, 0))
real.lathe('Knob', [(0, 0), (.02, 0), (.014, .03), (.032, .05), (.028, .075), (0, .082)], brass, (.4, y + .055, 1.32), '-Y'); real.box('Letter plate', (.24, .012, .06), (0, y + .045, 1.25), brass, .004)
for x in (-.86, .86):
    real.box('Column base', (.3, .3, .18), (x, F - .16, .44), stone, .015); real.lathe('Column', [(.13, 0), (.13, .05), (.105, .09), (.1, .4), (.088, 2.1), (.12, 2.15), (.12, 2.2), (0, 2.2)], white, (x, F - .16, .53)); real.box('Column top', (.3, .3, .08), (x, F - .16, 2.77), white, .01)
real.box('Hood', (2.25, .55, .22), (0, F - .18, 2.92), white, .015); real.box('Hood slab', (2.45, .68, .08), (0, F - .21, 3.07), stone, .02)
for i in range(2): real.box('Step', (2.3 + .5 * (1 - i), .5 + .36 * (1 - i), .17), (0, F - .3 - .16 * (1 - i), .09 + i * .17), stone, .025)
for s in (-1, 1):
    x = s * 1.32; real.sweep('Lamp arm', [(x, F - .01, 2.1), (x, F - .16, 2.16), (x, F - .2, 2.05)], .012, dark); real.lathe('Lamp', [(0, 0), (.05, .01), (.085, .24), (.1, .25), (.04, .33), (0, .37)], dark, (x, F - .2, 1.72)); real.lathe('Lamp light', [(.02, 0), (.056, .02), (.088, .22), (.02, .23)], real.mat('#ffd59a', 0, .4, 2.5), (x, F - .2, 1.73), steps=6)

# The ground: lawn, path, railings, hedges and pots.
real.box('Lawn', (26, 22, .1), (0, -1.5, .0), grass, .0); real.box('Path', (1.7, 3.2, .08), (0, F - 2.4, .04), paving, .015); real.box('Pavement', (26, 2.2, .14), (0, F - 5.1, .03), paving, .03)
def hedge(x0, x1, y):
    pts = real.mat('#c7d6b4', texture='Grass', repeat=.5); o = real.blob('Hedge', (x1 - x0, .55, .85), ((x0 + x1) / 2, y, .45), pts, 7, 40)
    for v in o.data.vertices: v.co = [c + random.uniform(-.022, .022) for c in v.co]
hedge(-7.2, -1.1, F - 3.5); hedge(1.1, 7.2, F - 3.5)
r = []
for s in (-1, 1):
    r.append(real.box('post', (.09, .09, 1.15), (s * 1.0, F - 3.85, .62), dark, .01)); r.append(real.lathe('ball', [(0, 0), (.05, .02), (.06, .07), (.03, .12), (0, .16)], dark, (s * 1.0, F - 3.85, 1.19)))
    for z in (.3, 1.0): r.append(real.box('rail', (6.1, .03, .04), (s * 4.05, F - 3.85, z), dark, .004))
    for i in range(41): x = s * (1.12 + i * .15); r.append(real.box('bar', (.018, .018, 1.0), (x, F - 3.85, .62), dark, 0)); r.append(real.lathe('tip', [(0, 0), (.02, .02), (0, .08)], dark, (x, F - 3.85, 1.11), steps=5))
real.join('Railings', r)
for s in (-1, 1):
    x, yy = s * 1.55, F - .6; real.lathe('Pot', [(0, 0), (.2, 0), (.25, .4), (.29, .41), (.29, .47), (.24, .47), (.22, .4), (0, .4)], real.mat('#a8613f', 0, .85), (x, yy, .05)); o = real.blob('Box tree', (.62, .62, .66), (x, yy, .78), leaf, 2.1, 24)
    for v in o.data.vertices: v.co = [c + random.uniform(-.02, .02) for c in v.co]
real.lighting(time_of_day=16.4, baseplate=False)
```

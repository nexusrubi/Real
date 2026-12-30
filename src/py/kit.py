# Finished parts for Real: one line gives a whole house, tree or wheel with all its detail, and a big scene stays a short script.
import bpy, bmesh, math, random, real
from mathutils import Vector, Matrix
M = real.mat
def _made(name, was, at=(0, 0, 0), turn=0, scale=1):
    """Everything made since `was` becomes one object that stands at `at`."""
    l = [o for o in list(bpy.data.objects) if o.name not in was and o.type == 'MESH']; bpy.context.view_layer.update(); o = real.join(name, l) if len(l) > 1 else l[0]; o.name = name
    s = scale if hasattr(scale, '__len__') else (scale,) * 3; bpy.context.view_layer.update(); o.data.transform(o.matrix_world); o.matrix_world = Matrix.Identity(4)      # its middle is where it stands
    o.matrix_world = Matrix.Translation(tuple(at) + (0,) * (3 - len(at))) @ Matrix.Rotation(math.radians(turn), 4, 'Z') @ Matrix.Diagonal((*s, 1)); return o
def _was(): return set(o.name for o in bpy.data.objects)
def copy(object, at, turn=0, scale=1):
    """The same thing again somewhere else. It shares the mesh, so a hundred cost no more than one."""
    o = object.copy(); bpy.context.collection.objects.link(o); o.location = tuple(at) + (0,) * (3 - len(at)); o.rotation_euler = (0, 0, math.radians(turn)); o.scale = (scale,) * 3 if not hasattr(scale, '__len__') else scale; return o
def _level(ground, x, y, z=0): return ground(x, y) if callable(ground) else (ground or z)
_WALL = {'brick': ('#f2e4da', 'Brick', 1.35), 'stone': ('#e2ddd0', 'Stone wall', 1.9), 'plaster': ('#efe6d2', 'Plaster', 2.4), 'concrete': ('#dcdad4', 'Concrete', 2.4), 'wood': ('#d8c6ae', 'Siding', 1.6), 'log': ('#c9a982', 'Planks', 1.6)}
def wall_mat(kind, color=None):
    if kind not in _WALL: return M(kind if str(kind).startswith('#') else color, texture=None if str(kind).startswith('#') else kind)
    c, t, r = _WALL[kind]; return M(color or c, texture=t, repeat=r)
def _window(x, z, w, h, y, lit, stone, white, glass, warm, cloth):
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
def _windows(places, kit, made):
    """Windows of one size are made once and then copied. places: (x, y, z, w, h, lit, turn), y is the outside of the wall."""
    for x, y, z, w, h, lit, turn in places:
        k = (w, h, lit)
        if k not in made: made[k] = _made('Window', _was0(lambda: _window(0, 0, w, h, 0, lit, *kit)))
        c = copy(made[k], (x, y, z), turn)
def _was0(f): l = _was(); f(); return l
def _slates(s, W, D, H, R, slate):
    run, up = D / 2 + .42, R + .3; L = math.hypot(run, up); cy, cz = run / L, up / L; rows = int(L / .24); V, Fc, M = [], [], []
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
def house(at=(0, 0), turn=0, width=8.4, depth=7.0, floors=2, wall='brick', color=None, roof='#3b4149', door='#1d3b34', trim='#e9e5da', chimneys=2, porch=True, lit=.35, seed=1):
    """A finished house with its front to -Y: walls with real openings, sash windows, stone trim, a roof of single slates, gutters, chimneys, panel door, porch and steps. wall: brick, stone, plaster, wood, concrete, log. lit: share of windows with light."""
    was = _was(); keep = random.getstate(); random.seed(seed); W, D, T = width, depth, .3; S0, S = 3.3, 2.9; H = S0 + S * (floors - 1); F = -D / 2; R = min(3.2, D * .36)
    brick = wall_mat(wall, color); stone = M('#efe6d4', texture='Concrete', repeat=1.4); white = M(trim, 0, .5); door_ = M(door, 0, .3); dark = M('#17181a', .4, .5); brass = M('#b98a3c', 1, .3); glass = M('#1a2a35', .2, .04); warm = M('#ffcf8a', 0, .6, .55); cloth = M('#e4dcc8', 0, .95); lead = M('#7d8388', .8, .5); y = F + .16
    r, g, b_ = real._hex(roof); slate = [M((r * k, g * k, b_ * k), 0, .6) for k in (1, 1.18, .82, 1.3)]
    n = max(3, int(W / 2.7) | 1); xs = [(k - (n - 1) / 2) * (W - 1.7) / (n - 1) * 1.0 for k in range(n)]; wins = []
    for f in range(floors):
        for x in xs:
            if f == 0 and abs(x) < .1: continue
            wins.append((x, .95 if f == 0 else S0 + (f - 1) * S + .55, 1.2 if f == 0 else 1.05, 1.75 if f == 0 else 1.55, random.random() < lit))
    holes = [real.rect(w, h, 0, (x, z + h / 2)) for x, z, w, h, _ in wins] + [real.rect(1.2, 2.75, 0, (0, .35 + 1.375))]
    real.plate('Front wall', [(-W / 2, 0), (W / 2, 0), (W / 2, H), (-W / 2, H)], T, 'Y', (0, F, 0), brick, 0, holes=holes); m = 2 if D > 5.6 else 1; ys = [(k - (m - 1) / 2) * D * .4 for k in range(m)]
    sw = [(yy, .95 if f == 0 else S0 + (f - 1) * S + .55, 1.0, 1.55) for f in range(floors) for yy in ys]
    for s in (-1, 1): real.plate('Side wall', [(F + T, 0), (-F - T, 0), (-F - T, H), (0, H + R), (F + T, H)], T, 'X', (-W / 2 if s < 0 else W / 2 - T, 0, 0), brick, 0, holes=[real.rect(w, h, 0, (yy, z + h / 2)) for yy, z, w, h in sw])
    bw = [(x, z, w, h, l) for x, z, w, h, l in wins if z > 1] or wins; real.plate('Back wall', [(-W / 2, 0), (W / 2, 0), (W / 2, H), (-W / 2, H)], T, 'Y', (0, -F - T, 0), brick, 0, holes=[real.rect(w, h, 0, (x, z + h / 2)) for x, z, w, h, _ in bw])
    kit = (stone, white, glass, warm, cloth)
    made = {}; l = [(x, F, z, w, h, l, 0) for x, z, w, h, l in wins] + [(x, -F, z, w, h, l, 180) for x, z, w, h, l in bw] + [(q * W / 2, yy, z, w, h, random.random() < lit, q * 90) for q in (-1, 1) for yy, z, w, h in sw]
    _windows(l, kit, made); [bpy.data.objects.remove(o) for o in made.values()]
    for f in range(1, floors): real.box('Floor inside', (W - .62, D - .62, .1), (0, 0, S0 + (f - 1) * S), dark, 0)
    real.box('Ceiling', (W - .62, D - .62, .1), (0, 0, H - .06), dark, 0); real.box('Plinth', (W + .16, D + .16, .42), (0, 0, .21), stone, .03)
    if wall in ('brick', 'stone', 'plaster'):
        for f in range(1, floors): real.box('Band', (W + .12, D + .12, .16), (0, 0, S0 + (f - 1) * S + .1), stone, .02)
        for x in (-1, 1):
            for yy in (-1, 1):
                for i in range(int((H - .85) / .41)): a = .5 if i % 2 else .32; real.box('q', (a, .82 - a, .37), (x * (W / 2 - a / 2 + .035), yy * (-F - (.82 - a) / 2 + .035), .42 + i * .41 + .2), stone, .02)
    else:
        for x in (-1, 1):
            for yy in (-1, 1): real.box('Corner board', (.16, .16, H - .42), (x * (W / 2 - .05), yy * (D / 2 - .05), .42 + (H - .42) / 2), white, .01)
    prof = [(0, 0), (.1, 0), (.12, .08), (.24, .12), (.26, .2), (.36, .24), (.36, .32), (0, .32)]; real.sweep('Cornice', [(-W / 2 - .02, F, H - .3), (W / 2 + .02, F, H - .3)], prof, stone); real.sweep('Cornice', [(W / 2 + .02, -F, H - .3), (-W / 2 - .02, -F, H - .3)], prof, stone); nb = int(W / .7)
    for i in range(nb): real.plate('b', [(F, H - .32), (F - .22, H - .32), (F - .2, H - .4), (F - .06, H - .62), (F, H - .64)], .12, 'X', (-W / 2 + .3 + i * (W - .6) / (nb - 1) - .06, 0, 0), white, .01)
    for s in (-1, 1):
        _slates(s, W, D, H, R, slate); real.plate('Roof boards', [(s * (D / 2 + .4), H - .2), (0, H + R + .1), (0, H + R), (s * (D / 2 + .36), H - .3)], W + .44, 'X', (-W / 2 - .22, 0, 0), white, 0)
        real.sweep('Gutter', [(-W / 2 - .3, s * (D / 2 + .5), H - .2), (W / 2 + .3, s * (D / 2 + .5), H - .22)], [(.075 * math.cos(a), .075 * math.sin(a)) for a in [math.pi + math.pi * i / 10 for i in range(11)]] + [(.062 * math.cos(a), .062 * math.sin(a)) for a in [2 * math.pi - math.pi * i / 10 for i in range(11)]], lead)
    real.sweep('Ridge', [(-W / 2 - .27, 0, H + R + .12), (W / 2 + .27, 0, H + R + .12)], .09, lead); q = W / 2 - .12; real.sweep('Downpipe', [(q, F - .5, H - .26), (q, F - .42, H - .45), (q, F - .12, H - .75), (q, F - .12, .25), (q, F - .3, .12)], .045, lead)
    for x in (W / 2 - .55, -W / 2 + .55)[:chimneys]:
        z = H + R - 1.1; real.box('Chimney', (.75, 1.15, 2.3), (x, .1, z + .75), brick, .01); real.box('Chimney cap', (.95, 1.35, .12), (x, .1, z + 1.96), stone, .02); real.box('Chimney neck', (.84, 1.24, .1), (x, .1, z + 1.8), stone, .02)
        for yy in (-.25, .1, .45): real.lathe('Chimney pot', [(.13, 0), (.12, .3), (.15, .34), (.15, .42), (.1, .42), (.09, .1), (0, .1)], M('#a4573a', 0, .85), (x, yy, z + 2.02))
    real.plate('Door frame', real.rect(1.2, 2.75, 0, (0, 1.725)), .14, 'Y', (0, y - .02, 0), white, .008, holes=[real.rect(.98, 2.1, 0, (0, 1.42)), real.rect(.98, .4, 0, (0, 2.79))])
    real.box('Door', (.98, .05, 2.1), (0, y + .08, 1.42), door_, .004)
    for x in (-.24, .24):
        for z0, h in ((.55, .62), (1.32, .95)):
            c = (x, z0 + h / 2); real.plate('Panel rim', real.rect(.38, h, 0, c), .02, 'Y', (0, y + .037, 0), door_, .008, holes=[real.rect(.31, h - .07, 0, c)]); real.box('Panel', (.27, .02, h - .11), (x, y + .05, z0 + h / 2), door_, .008)
    real.box('Fanlight', (.98, .01, .4), (0, y + .07, 2.79), warm, 0)
    for a in (-50, -25, 0, 25, 50): real.box('Fan bar', (.018, .02, .42), (math.sin(math.radians(a)) * .2, y + .055, 2.6 + math.cos(math.radians(a)) * .2), white, .002, (0, a, 0))
    real.lathe('Knob', [(0, 0), (.02, 0), (.014, .03), (.032, .05), (.028, .075), (0, .082)], brass, (.4, y + .055, 1.32), '-Y'); real.box('Letter plate', (.24, .012, .06), (0, y + .045, 1.25), brass, .004)
    if porch:
        for x in (-.86, .86):
            real.box('Column base', (.3, .3, .18), (x, F - .16, .44), stone, .015); real.lathe('Column', [(.13, 0), (.13, .05), (.105, .09), (.1, .4), (.088, 2.1), (.12, 2.15), (.12, 2.2), (0, 2.2)], white, (x, F - .16, .53)); real.box('Column top', (.3, .3, .08), (x, F - .16, 2.77), white, .01)
        real.box('Hood', (2.25, .55, .22), (0, F - .18, 2.92), white, .015); real.box('Hood slab', (2.45, .68, .08), (0, F - .21, 3.07), stone, .02)
    for i in range(2): real.box('Step', (2.3 + .5 * (1 - i), .5 + .36 * (1 - i), .17), (0, F - .3 - .16 * (1 - i), .09 + i * .17), stone, .025)
    for s in (-1, 1):
        x = s * 1.32; real.sweep('Lamp arm', [(x, F - .01, 2.1), (x, F - .16, 2.16), (x, F - .2, 2.05)], .012, dark); real.lathe('Lamp', [(0, 0), (.05, .01), (.085, .24), (.1, .25), (.04, .33), (0, .37)], dark, (x, F - .2, 1.72)); real.lathe('Lamp light', [(.02, 0), (.056, .02), (.088, .22), (.02, .23)], real.mat('#ffd59a', 0, .4, 2.5), (x, F - .2, 1.73), steps=6)
    random.setstate(keep); return _made('House', was, at, turn)
def _city():
    return M('#efe8da', texture='Concrete', repeat=1.6), M('#1f2326', .6, .5), M('#77777a', texture='Asphalt', repeat=1.6), M('#1b2935', .4, .05), M('#e0a45c', 0, .8, .3), [M('#ffcf8c', 0, .5, .7), M('#ffe2b4', 0, .5, .6), M('#cfe2f2', 0, .5, .45)], M('#d9d0bb', 0, .95), [M('#e6e0d2', 0, .5), M('#27322f', 0, .45), M('#5b2a22', 0, .45)], [M(k, texture='Plaster', repeat=2.5) for k in ('#efe3c8', '#cfd6d2', '#d8b79c')]
def _facade(name, x, w, floors, style, wall, fr, d=11.0):
    stone, iron, tar, glass, shop, lit, shade, frame, plaster = _city()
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
    P += [real.box('goods', (random.uniform(.2, .5), .05 + .012 * i, random.uniform(.3, 1.0)), (random.uniform(lo + .4, hi - .4), F + .34 - (.05 + .012 * i) / 2, .75 + random.uniform(.05, .4)), random.choice(plaster + frame), .01) for i in range(7)]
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
    return H
def shop(at=(0, 0), turn=0, width=7, floors=4, depth=11, wall='brick', color=None, frame='#27322f', style=0, escape=False, tank=False, seed=1):
    """A city house with a shop below: display windows, awning, sign board, windows set back in the wall, cornice with brackets, roof with vents. style 0 has arches, 1 flat heads, 2 frames and no awning."""
    was = _was(); keep = random.getstate(); random.seed(seed); H = _facade('Shop', 0, width, floors, style, wall_mat(wall, color), M(frame, 0, .45), depth); iron = _city()[1]
    if escape: _fire_escape(.1, floors, iron)
    if tank: _tank(-width * .2, depth * .6, H - .35, iron)
    random.setstate(keep); return _made('Shop', was, at, turn)
def _tank(x, y, z, iron):
    tar = _city()[2]
    P = [real.lathe('t', [(1.15, 0), (1.12, 2.3), (0, 2.3), (0, 0)], M('#b99872', texture='Planks', repeat=1.2, along='Z'), (x, y, z + 2.2)), real.lathe('r', [(1.3, 0), (0, .85)], tar, (x, y, z + 4.5))] + [real.lathe('h', [(1.17, 0), (1.17, .05), (1.13, .05), (1.13, 0), (1.17, 0)], iron, (x, y, z + 2.35 + k * .42)) for k in range(5)]
    P += [real.sweep('leg', [(x + a * .85, y + b * .85, z), (x + a * .75, y + b * .75, z + 2.2)], .07, iron) for a in (-1, 1) for b in (-1, 1)] + [real.sweep('brace', [(x + a * .85, y - .85 * a * c, z + .2), (x + a * .78 * c * -1 if False else x - a * .78, y - .78 * a * c, z + 2.0)], .03, iron) for a in (-1, 1) for c in (-1, 1)] + [real.lathe('deck', [(1.25, 0), (1.25, .1), (0, .1), (0, 0)], iron, (x, y, z + 2.12))]
def _fire_escape(x, floors, iron):
    P = []; G, S = 4.0, 3.3; w = 3.0
    for f in range(floors):
        z = G + f * S + .55; P += [real.box('slat', (w, .035, .02), (x, -.12 - k * .085, z), iron, 0) for k in range(12)] + [real.box('edge', (w, .05, .07), (x, -1.12, z), iron, 0)] + [real.sweep('bracket', [(x + s * w * .48, 0, z - .65), (x + s * w * .48, -1.08, z - .03)], .02, iron, sides=6) for s in (-1, 1)]
        P += [real.box('bar', (.016, .016, .95), (x - w / 2 + i * w / 20, -1.13, z + .48), iron, 0) for i in range(21)] + [real.box('bar', (.016, .016, .95), (x + s * w / 2, -.1 - i * .17, z + .48), iron, 0) for s in (-1, 1) for i in range(6)] + [real.sweep('rail', [(x - w / 2, 0, z + .97), (x - w / 2, -1.13, z + .97), (x + w / 2, -1.13, z + .97), (x + w / 2, 0, z + .97)], .02, iron, sides=6)]
        if f < floors - 1:
            for k in range(13): t = k / 12; P.append(real.box('tread', (.2, .5, .02), (x - 1.1 + t * 2.1, -.62, z + t * S), iron, 0))
            P += [real.sweep('string', [(x - 1.2, y, z), (x + 1.1, y, z + S)], .025, iron, sides=6) for y in (-.38, -.86)] + [real.sweep('hand', [(x - 1.2, -.88, z + .85), (x + 1.1, -.88, z + S + .85)], .015, iron, sides=6)]
def street(length=40, at=(0, 0), turn=0, lanes=2, crossing=True):
    """A road along X with curbs, sidewalks 3.6 wide, worn lines, patches and manholes. Houses facing it stand with their front at y = lanes * 1.75 + 3.8, or at the minus of that with turn=180."""
    was = _was(); L = length; w = lanes * 3.5; road = M('#a8a8ac', texture='Asphalt', repeat=1.8); walk = M('#cfcac0', texture='Pavement', repeat=1.5); stone, iron = _city()[:2]; white = M('#c9c7bf', 0, .8); yellow = M('#c79a2b', 0, .8); rnd = random.Random(L)
    real.box('Road', (L, w, .1), (0, 0, -.05), road, 0)
    for s in (-1, 1): real.box('Sidewalk', (L, 3.6, .16), (0, s * (w / 2 + 1.96), .08), walk, .02); real.box('Curb', (L, .16, .17), (0, s * (w / 2 + .08), .083), stone, .02); real.box('l', (L, .1, .012), (0, s * (w / 2 - .4), .006), white, 0)
    for k in range(1, lanes):
        for i in range(int(L / 5)): real.box('l', (2.6, .13, .012), (-L / 2 + 2.5 + i * 5, k * 3.5 - w / 2, .006), yellow if k * 2 == lanes else white, 0)
    if crossing:
        for i in range(5): real.box('z', (.5, w - 1, .012), (L * .3 + i * .95, 0, .0065), white, 0)
    for i in range(int(L / 9)): real.plate('Patch', real.rect(rnd.uniform(1, 3), rnd.uniform(1, 2.4), .1, (rnd.uniform(-L / 2 + 2, L / 2 - 2), rnd.uniform(-w / 3, w / 3))), .005, 'Z', (0, 0, 0), M('#6f7074', texture='Asphalt', repeat=1.1), 0)
    for i in range(max(1, int(L / 18))): real.plate('Manhole', real.circle(.36, (-L * .35 + i * 15, w * .2), 32), .012, 'Z', (0, 0, 0), iron, .002)
    return _made('Street', was, at, turn)
def street_lamp(at=(0, 0), turn=0, height=4.7, light=False):
    """An old street lamp with two arms. light=True adds a real light, for lamps near the camera: at most 8 are drawn."""
    was = _was(); iron = M('#1f2326', .6, .5); k = height / 4.7
    real.lathe('base', [(.2, 0), (.2, .1), (.13, .25), (.1, .8), (.065, .9), (.05, 4.6), (.07, 4.65), (0, 4.7)], iron); real.sweep('arm', real.curve([(-.75, 0, 4.4), (-.55, 0, 4.78), (0, 0, 4.58), (.55, 0, 4.78), (.75, 0, 4.4)], 6), .028, iron)
    for s in (-1, 1): real.lathe('hat', [(.03, .3), (.07, .26), (.22, .06), (.22, 0), (0, .06)], iron, (s * .75, 0, 4.16)); real.blob('bulb', (.3, .3, .34), (s * .75, 0, 4.06), M('#ffdca6', 0, .3, 2.5), 2, 16)
    if light: real.light(name='Lamp light', light='Point', position=(at[0], at[1], (at[2] if len(at) > 2 else 0) + 3.8 * k), color='#FFC98A', brightness=2.2, range=9)
    return _made('Street lamp', was, at, turn, k)
def bench(at=(0, 0), turn=0, length=1.7):
    """A park bench that faces -Y."""
    was = _was(); wood = M('#9a7a58', texture='Wood', repeat=.8, vary=True); iron = M('#1f2326', .6, .5); x = y = 0
    for i in range(4): real.box('s', (length, .09, .035), (0, i * .11, .46), wood, .008)
    for i in range(3): real.box('b', (length, .03, .1), (0, .42 + i * .03, .62 + i * .14), wood, .008, (-14, 0, 0))
    for s in (-length * .41, length * .41): real.sweep('leg', real.curve([(s, -.06, 0), (s, 0, .24), (s, -.04, .44), (s, .36, .44), (s, .5, .96)], 5), .022, iron); real.sweep('leg', [(s, .42, 0), (s, .34, .44)], .022, iron)
    return _made('Bench', was, at, turn)
def hydrant(at=(0, 0), turn=0, color='#a3231d'):
    was = _was(); red = M(color, .1, .4); real.lathe('h', [(.17, 0), (.17, .05), (.11, .07), (.11, .5), (.14, .52), (.14, .57), (.1, .66), (.03, .72), (.03, .78), (0, .78)], red)
    for s in (-1, 1): real.lathe('n', [(.06, 0), (.06, .08), (.075, .08), (.075, .13), (0, .13)], red, (s * .08, 0, .4), 'X' if s > 0 else '-X')
    return _made('Hydrant', was, at, turn)
def bin(at=(0, 0), turn=0):
    was = _was(); iron = M('#1f2326', .6, .5); real.lathe('b', [(.2, 0), (.27, .85), (.29, .85), (.29, .9), (.25, .9), (.24, .3), (0, .3)], iron)
    for i in range(20): a = math.pi * i / 10; real.box('s', (.03, .01, .72), (.262 * math.cos(a), .262 * math.sin(a), .44), M('#39423f', .5, .5), 0, (0, 0, math.degrees(a) + 90))
    return _made('Bin', was, at, turn)
def fence(points, height=1.1, kind='iron', ground=None):
    """A fence through [x, y] points. kind: iron, wood or picket."""
    was = _was(); iron = M('#17181a', .4, .5); wood = M('#a68a6c' if kind == 'wood' else '#efebe2', *(() if kind == 'wood' else (0, .6)), texture='Wood' if kind == 'wood' else None, repeat=.7, along='Z' if kind == 'wood' else None, vary=True); m = iron if kind == 'iron' else wood; V = []; bar = []
    for a, b in zip(points, points[1:]):
        L = math.dist(a, b); d = ((b[0] - a[0]) / L, (b[1] - a[1]) / L); turn = math.degrees(math.atan2(d[1], d[0])); n = max(1, round(L / (2.2 if kind != 'iron' else 2.6))); g = lambda s: _level(ground, a[0] + d[0] * s, a[1] + d[1] * s)
        for i in range(n + 1): s = L * i / n; real.box('post', (.1, .1, height + .12), (a[0] + d[0] * s, a[1] + d[1] * s, g(s) + height / 2 + .02), m, .01, (0, 0, turn))
        for i in range(n):
            s0, s1 = L * i / n, L * (i + 1) / n
            for z in ((.18, .88) if kind != 'wood' else (.3, .62, .92)): real.sweep('rail', [(a[0] + d[0] * s, a[1] + d[1] * s, g(s) + z * height) for s in (s0, s1)], .02 if kind == 'iron' else [(-.02, -.05), (.02, -.05), (.02, .05), (-.02, .05)], m, sides=6)
        if kind != 'wood':
            step = .15 if kind == 'iron' else .17
            for i in range(1, int(L / step)): s = i * step; bar.append(((a[0] + d[0] * s, a[1] + d[1] * s, g(s) + .06), (0, 0, turn), (1, 1, height - .06)))
    if bar:
        o = real.box('bar', (.018, .018, 1), (0, 0, .5), m, 0) if kind == 'iron' else real.plate('bar', [(-.045, 0), (.045, 0), (.045, .92), (0, 1), (-.045, .92)], .02, 'Y', (0, -.045, 0), m); o = real.join('bar', o); bpy.ops.object.select_all(action='DESELECT'); o.select_set(True); bpy.context.view_layer.objects.active = o; bpy.ops.object.transform_apply(location=True, rotation=True, scale=True); real.copies('Bars', o, bar)
    return _made('Fence', was)
def _oak(name, height, seed, greens, bark, leaves):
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
    leaf = bpy.data.meshes.new('leaf'); leaf.from_pydata([(0, 0, 0), (.3, .4, .06), (.22, .8, .02), (0, 1.1, -.06), (-.22, .8, .02), (-.3, .4, .06), (0, .5, 0)], [], [(0, 1, 6), (1, 2, 6), (2, 3, 6), (3, 4, 6), (4, 5, 6), (5, 0, 6)]); leaf = bpy.data.objects.new('leaf', leaf); bpy.context.collection.objects.link(leaf)
    places = [(p + Vector((rnd.gauss(0, 1), rnd.gauss(0, 1), rnd.gauss(.1, .75))) * height * .047, (rnd.uniform(-60, 35), rnd.uniform(-50, 50), rnd.uniform(0, 360)), height * rnd.uniform(.017, .029), rnd.choice((0, 0, 1, 1, 2, 3))) for p, d in tips for _ in range(leaves)]
    real.copies(name + ' leaves', leaf, places, greens)
_GREEN = {'green': ('#5c8a35', '#74a03f', '#8fb650', '#4a7a30'), 'dark': ('#3c6b34', '#4f8240', '#2f5a2c', '#5e9149'), 'autumn': ('#c9772c', '#b9502a', '#d9a33a', '#a13d22'), 'blossom': ('#f0b9c8', '#e79ab0', '#f7d5dd', '#dc7f9b')}
def tree(at=(0, 0), height=6, kind='oak', color='green', seed=1, leaves=70, turn=0):
    """A tree with real branches and thousands of leaves. kind: oak, birch, pine, palm, dead. color: green, dark, autumn, blossom. For a forest make 3 and copy them with kit.copy."""
    was = _was(); rnd = random.Random(seed); greens = [M(k, 0, .75) for k in _GREEN.get(color, _GREEN['green'])]; bark = M({'birch': '#e8e4da', 'palm': '#c2a888'}.get(kind, '#d9c9b4'), texture='Birch' if kind == 'birch' else 'Bark', repeat=1.1, along='Z')
    if kind == 'pine':
        greens = [M(k, 0, .85) for k in ('#2f5a3a', '#3b6b42', '#27482f')]; real.sweep('b', [(0, 0, -.1), (rnd.uniform(-.05, .05), 0, height * .5), (0, 0, height)], lambda t: height * .024 * (1 - t * .93) * (1 + .6 * math.exp(-t * 16)), bark, sides=10); P = []; n = int(height * 7)
        for i in range(n):
            t = i / n; z = height * (.16 + .83 * t); a = i * 2.4 + rnd.uniform(-.3, .3); L = height * .23 * (1 - t) ** .8 + .1; dr = -.28 + .5 * t; c, s = math.cos(a), math.sin(a); tip = (c * L, s * L, z + dr * L); real.sweep('b', [(0, 0, z), (c * L * .6, s * L * .6, z + dr * L * .5), tip], lambda u: height * .0045 * (1 - .8 * u), bark, sides=4)
            for k in range(int(8 + L * 26)): u = rnd.uniform(.12, 1.04); sd = rnd.choice((-1, 1)); P.append(((c * L * u, s * L * u, z + dr * L * u * (.8 + .2 * u)), (rnd.uniform(-22, 12), 0, math.degrees(a) - 90 + sd * rnd.uniform(20, 62)), (1, .5 + L * .55 * (1.15 - u * .6), 1), rnd.randrange(3)))
        me = bpy.data.meshes.new('spray'); V, F = [(0, 0, 0)], []
        for i in range(7):
            for sd in (-1, 1): y = .06 + i * .1; k = len(V); V += [(0, y - .012, 0), (0, y + .012, 0), (sd * (.17 - .013 * i), y + .13, -.02)]; F.append((k, k + 1, k + 2) if sd < 0 else (k, k + 2, k + 1))
        V += [(-.012, 0, 0), (.012, 0, 0), (0, .85, -.02)]; F.append((len(V) - 3, len(V) - 2, len(V) - 1)); me.from_pydata(V, [], F); o = bpy.data.objects.new('spray', me); bpy.context.collection.objects.link(o); real.copies('Needles', o, P, greens)
    elif kind == 'palm':
        greens = [M(k, 0, .6) for k in ('#5f8f3a', '#79a548', '#4b7a30')]; top = (height * .16, 0, height * .92); real.sweep('b', real.curve([(0, 0, -.1), (height * .02, 0, height * .3), (height * .08, 0, height * .65), top], 8), lambda t: height * .026 * (1.15 - .45 * t) * (1 + .05 * math.sin(t * 150)) + height * .03 * math.exp(-t * 22), bark, sides=12)
        for i in range(17):
            a = i * 2.4; up = 1.0 - i * .1; L = height * .42; c, s = math.cos(a), math.sin(a); path = [(top[0] + c * L * u * (.96 - .2 * u), top[1] + s * L * u * (.96 - .2 * u), top[2] + L * (up * u * .75 - .95 * u * u * (.9 + i * .02))) for u in [k / 12 for k in range(13)]]; real.sweep('r', path, lambda t: height * .005 * (1 - .8 * t), greens[1], sides=5); V, F = [], []
            for k in range(44):
                u = .12 + .87 * k / 44; q = u * 12; j = min(11, int(q)); p = [path[j][e] + (path[j + 1][e] - path[j][e]) * (q - j) for e in range(3)]; w = height * .085 * math.sin(math.pi * min(1, u * .9 + .1)) ** .6
                for sd in (-1, 1): b = len(V); f = height * .008; V += [(p[0] - c * f, p[1] - s * f, p[2]), (p[0] + c * f, p[1] + s * f, p[2]), (p[0] - s * w * sd + c * w * .5, p[1] + c * w * sd + s * w * .5, p[2] - w * .45)]; F.append((b, b + 1, b + 2) if sd > 0 else (b, b + 2, b + 1))
            me = bpy.data.meshes.new('frond'); me.from_pydata(V, [], F); me.materials.append(greens[i % 3]); o = bpy.data.objects.new('frond', me); bpy.context.collection.objects.link(o)
        for i in range(5): real.blob('Coconut', (height * .035,) * 3, (top[0] + math.cos(i * 1.3) * height * .03, math.sin(i * 1.3) * height * .03, top[2] - height * .02), M('#5b3d26', 0, .8), 2, 12)
    else: _oak('Tree', height, seed, greens, bark, 0 if kind == 'dead' else leaves)
    return _made({'pine': 'Pine', 'palm': 'Palm', 'birch': 'Birch', 'dead': 'Dead tree'}.get(kind, 'Oak'), was, at, turn)
def rock(at=(0, 0), size=1, seed=1, color=None, moss=False):
    """A ball cut by random planes, then roughened: flat faces with broken edges."""
    m = M(color or ('#a9b48a' if moss else '#d4d0c6'), texture='Mossy rock' if moss else 'Rock', repeat=max(.6, size * 1.6)); s = size; rnd = random.Random(seed); bm = bmesh.new(); bmesh.ops.create_icosphere(bm, subdivisions=4, radius=1); planes = [(Vector((rnd.gauss(0, 1), rnd.gauss(0, 1), rnd.gauss(0, .8))).normalized(), rnd.uniform(.58, .86)) for _ in range(13)]
    for v in bm.verts:
        for n, d in planes:
            o = v.co.dot(n) - d
            if o > 0: v.co -= n * o * .94
        v.co *= 1 + .02 * math.sin(v.co.x * 9 + seed) * math.sin(v.co.y * 11) + .012 * math.sin(v.co.z * 23 + v.co.x * 17)
    me = bpy.data.meshes.new('Rock'); bm.to_mesh(me); me.materials.append(m); me.shade_smooth(); me.set_sharp_from_angle(angle=.5); o = bpy.data.objects.new('Rock', me); bpy.context.collection.objects.link(o); o.scale = (s * 1.25, s, s * .8); o.rotation_euler = (0, 0, rnd.uniform(0, 6)); o.location = (at[0], at[1], (at[2] if len(at) > 2 else 0) + s * .18); return o
def _tuft():
    rnd = random.Random(2); me = bpy.data.meshes.new('tuft'); V, F = [], []
    for i in range(9):
        a = i * 2.4; r = .03 + .012 * i; c, q = math.cos(a), math.sin(a); k = len(V); t = rnd.uniform(.7, 1.1); V += [(r * c - q * .02, r * q + c * .02, 0), (r * c + q * .02, r * q - c * .02, 0), (r * c * 3 + q * .015, r * q * 3 - c * .015, .6 * t), (r * c * 3 - q * .015, r * q * 3 + c * .015, .6 * t), (r * c * 6, r * q * 6, .95 * t)]; F += [(k, k + 1, k + 2, k + 3), (k + 3, k + 2, k + 4)]
    me.from_pydata(V, [], F); o = bpy.data.objects.new('tuft', me); bpy.context.collection.objects.link(o); return o
def grass(area, ground=0, count=2500, height=.25, keep=None, seed=1, flowers=0, color='#7f9f48'):
    """Tufts of grass over area (x0, y0, x1, y1), in patches. ground: a height or your ground(x, y). keep(x, y) gives False where none should grow, such as roads. flowers: how many."""
    rnd = random.Random(seed); x0, y0, x1, y1 = area; P, i = [], 0; r, g, b = real._hex(color)
    while len(P) < count and i < count * 8:
        i += 1; x, y = rnd.uniform(x0, x1), rnd.uniform(y0, y1)
        if rnd.random() > .5 + .4 * (math.sin(x * 1.3 + 2) * math.sin(y * 1.1) + math.sin(x * .5 - y * .7)) or keep and not keep(x, y): continue
        P.append(((x, y, _level(ground, x, y) - .02), (rnd.uniform(-8, 8), rnd.uniform(-8, 8), rnd.uniform(0, 360)), height * rnd.uniform(.6, 1.3), rnd.randrange(3)))
    o = real.copies('Grass', _tuft(), P, [M((r * k, g * k, b * k), 0, .9) for k in (1, 1.3, .75)])
    if flowers:
        Q, H, i = [], [], 0; k = (y1 - y0 + x1 - x0) / 2 * .09
        spots = [(rnd.uniform(x0, x1), rnd.uniform(y0, y1)) for _ in range(max(1, flowers // 14))]
        while len(Q) < flowers and i < flowers * 9:
            i += 1; c = rnd.choice(spots); x, y = c[0] + rnd.gauss(0, k), c[1] + rnd.gauss(0, k)
            if not (x0 < x < x1 and y0 < y < y1) or keep and not keep(x, y): continue
            h = height * rnd.uniform(.8, 1.4); z = _level(ground, x, y); Q.append(((x, y, z), None, (1, 1, h))); H.append(((x, y, z + h), (rnd.uniform(-25, 25), rnd.uniform(-25, 25), 0), rnd.uniform(.8, 1.4), rnd.randrange(4)))
        if Q: s = real.sweep('stem', [(0, 0, 0), (0, 0, 1)], .005, '#5c8a35', sides=4); real.copies('Stems', s, Q); s = real.lathe('flower', [(0, -.01), (.045, .015), (.035, .02), (0, .008)], '#ffffff', steps=7); real.copies('Flowers', s, H, [M(q, 0, .6) for q in ('#f3efe2', '#e8c33f', '#c65a78', '#7a6cc9')])
    return o
def terrain(size, ground, texture='Grass', repeat=2.4, color='#ffffff', cells=110, at=(0, 0)):
    """Land from a height function ground(x, y). size: a number or (x, y). Use the same function for all that stands on it."""
    a, b = (size, size) if not hasattr(size, '__len__') else size; return real.sheet('Ground', lambda u, v: (at[0] + (u - .5) * a, at[1] + (v - .5) * b, ground(at[0] + (u - .5) * a, at[1] + (v - .5) * b)), cells, max(4, round(cells * b / a)), 0, M(color, texture=texture, repeat=repeat), 80)
def path(points, width=2.4, ground=0, texture='Dirt', color='#ffffff', edge=False):
    """A path or road through [x, y] points that lies on the ground. edge=True adds curbs."""
    p = real.curve([tuple(q) for q in points], 10); L, R = [], []
    for i, q in enumerate(p): a, b = p[max(0, i - 1)], p[min(len(p) - 1, i + 1)]; d = math.hypot(b[0] - a[0], b[1] - a[1]) or 1; nx, ny = -(b[1] - a[1]) / d, (b[0] - a[0]) / d; w = width / 2 * (1 + .06 * math.sin(i * 1.7)); L.append((q[0] + nx * w, q[1] + ny * w)); R.append((q[0] - nx * w, q[1] - ny * w))
    def f(u, v): t = v * (len(p) - 1); i = min(len(p) - 2, int(t)); t -= i; x, y = [(L[i][k] * (1 - t) + L[i + 1][k] * t) * (1 - u) + (R[i][k] * (1 - t) + R[i + 1][k] * t) * u for k in (0, 1)]; return (x, y, _level(ground, x, y) + .035 - .05 * (2 * u - 1) ** 6)
    o = real.sheet('Path', f, 8, (len(p) - 1) * 2, 0, M(color, texture=texture, repeat=1.8), 80)
    if edge: [real.sweep('Curb', [(x, y, _level(ground, x, y) + .03) for x, y in s], [(-.08, -.1), (.08, -.1), (.08, .1), (-.08, .1)], M('#d9d4c8', texture='Concrete', repeat=1.2)) for s in (L, R)]
    return o
def hedge(a, b, height=.9, width=.6):
    L = math.dist(a, b); o = real.blob('Hedge', (L, width, height), ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, height / 2), M('#c7d6b4', texture='Hedge', repeat=.9), 7, 40); rnd = random.Random(L)
    for v in o.data.vertices: v.co = [c + rnd.uniform(-.022, .022) for c in v.co]
    o.rotation_euler[2] = math.atan2(b[1] - a[1], b[0] - a[0]); return o
def wheel(at=(0, 0, .35), radius=.35, width=.245, turn=0, rim='#a9adb3', caliper='#b3161b', brakes=True):
    """A finished car wheel with tread, spokes, bolts, drilled disc and caliper. The axle runs along X with the outside to +X; use turn=180 for the other side. Make one and use kit.copy for the rest."""
    was = _was(); at_ = at
    R, W, RIM = .35, .245, .235                                   # tire radius, tire width, rim radius. The axle runs along X, the outside is +X
    rubber = real.mat('#1b1b1c', 0, .86, base='#ffffff', repeat=.2, layers=[{'kind': 'Speckle', 'color': '#cfcfcf', 'scale': [8, 8], 'opacity': .35, 'cover': .1}]); soft = real.mat('#141415', 0, .7); alloy = real.mat(rim, 1, .2); face = real.mat('#e4e6ea', 1, .12); steel = real.mat('#9a9da1', 1, .32); cast = real.mat('#55585c', .8, .62); red = real.mat(caliper, .2, .28); black = real.mat('#121314', .3, .4); white = real.mat('#c9c9c6', 0, .7)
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
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); bm.to_mesh(me); bm.free()
    for r, w in ((RIM + .024, .0016), (RIM + .034, .001), (RIM + .094, .0014)): real.lathe('Sidewall ring', [(r - .002, 0), (r - .0012, w), (r + .0012, w), (r + .002, 0), (r - .002, 0)], soft, (h - .0035, 0, 0), 'X', steps=128)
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
    if False: real.sweep('Brake hose', real.curve([(-.03, .185, .0), (-.06, .2, .03), (-.1, .17, .09), (-.13, .1, .12)], 6), .0055, black)
    return _made('Wheel', was, at_, turn, (width / .245, radius / .35, radius / .35))
def crate(at=(0, 0), turn=0, size=1, color='#a68a6c'):
    """A wooden crate with boards, frame, braces and nails."""
    was = _was(); rnd = random.Random(5); w = M(color, texture='Wood', repeat=.8, along='X', vary=True); wz = M(color, texture='Wood', repeat=.8, along='Z', vary=True); dark = M('#2a2320', 0, 1); nail = M('#8d8d8d', .8, .5); real.box('core', (.9, .9, .92), (0, 0, .5), dark, 0)
    for f in range(4):
        P = [real.box('b', (.98, .025, .18), (0, -.47, .1 + i * .2), w, .005) for i in range(5)] + [real.box('p', (.1, .04, 1), (s * .45, -.49, .5), wz, .006) for s in (-1, 1)] + [real.box('r', (.82, .04, .1), (0, -.49, z), w, .006) for z in (.05, .95)] + [real.box('d', (1.12, .034, .09), (0, -.488, .5), w, .006, (0, -45 if f % 2 else 45, 0))] + [real.lathe('n', [(0, .003), (.009, .002), (.011, 0), (0, 0)], nail, (s * .45, -.51, z), '-Y', steps=8) for s in (-1, 1) for z in (.05, .35, .65, .95)]; bpy.context.view_layer.update()
        for o in P: o.matrix_world = Matrix.Rotation(math.pi / 2 * f, 4, 'Z') @ o.matrix_world
    for i in range(5): real.box('t', (.98, .18, .025), (0, -.4 + i * .2, .985), w, .005)
    return _made('Crate', was, at, turn, size)
def barrel(at=(0, 0), height=.95, color='#a68362', turn=0):
    was = _was(); wood = M(color, texture='Planks', repeat=.9, along='Z'); iron = M('#8e8a86', .75, .6, texture='Rusty metal', repeat=.6); h = 1; r = lambda t: .3 + .07 * math.sin(math.pi * t)
    V = [(r(i / 16) + .004 * 0, i / 16) for i in range(17)]; real.lathe('b', [(0, .05), (.27, .05), (.27, 0)] + V + [(.27, 1), (.27, .95), (0, .95)], wood, steps=36)
    for t in (.06, .24, .76, .94): real.lathe('h', [(r(t) + .002, t - .03), (r(t) + .012, t - .03), (r(t) + .012, t + .03), (r(t) + .002, t + .03), (r(t) + .002, t - .03)], iron, steps=36)
    return _made('Barrel', was, at, turn, height)
def well(at=(0, 0), turn=0):
    """An old stone well with a tiled roof, drum, rope and bucket."""
    was = _was(); keep = random.getstate(); random.seed(8); at_ = at
    stone_ = [M(c, texture='Rock', repeat=.8, vary=True) for c in ('#d6d0c4', '#b9b4aa', '#c9bda6', '#a3a39c')]
    mossy = M('#c8c8b4', 0, .95, base='#8d8878', repeat=.9, vary=True, layers=[{'kind': 'Noise', 'color': '#6f6b5d', 'scale': [4, 4], 'opacity': .6, 'cover': .5, 'height': .4}, {'kind': 'Speckle', 'color': '#b4ae9b', 'scale': [26, 26], 'opacity': .4, 'cover': .2, 'height': .2}, {'kind': 'Noise', 'color': '#55702f', 'scale': [3, 3], 'opacity': .9, 'cover': .42, 'sharp': .55, 'warp': .7, 'height': .5}])
    oak = M('#b79c80', texture='Wood', repeat=.7, along='Z', vary=True); beam = M('#a68a6c', texture='Wood', repeat=.7, along='X', vary=True); boards = M('#9c8468', texture='Wood', repeat=.8, along='X', vary=True); end = M('#c8ad88', texture='Wood', repeat=.25)
    tile = [M(c, 0, .8, base='#b5654a', repeat=.5, vary=True, layers=[{'kind': 'Noise', 'color': '#8a4532', 'scale': [4, 4], 'opacity': .5, 'cover': .5, 'height': .3}, {'kind': 'Speckle', 'color': '#5c3a2c', 'scale': [22, 22], 'opacity': .45, 'cover': .14}, {'kind': 'Noise', 'color': '#6d7446', 'scale': [2, 2], 'opacity': .5, 'cover': .22, 'sharp': .4, 'warp': .6}]) for c in ('#ffffff', '#e2cfc4', '#ffdccb')]
    iron = M('#8e8a86', .75, .6, texture='Rusty metal', repeat=.6); water = M('#1c3a3c', .1, .05); rope = M('#c2a878', 0, 1, base='#c2a878', repeat=.12, layers=[{'kind': 'Stripes', 'color': '#7e6843', 'scale': [1, 6], 'opacity': .8, 'cover': .45, 'height': -.7}])
    # Ring of cut stones, no two alike, over a dark core.
    def stone(a, r, z, w, d, h, m):
        o = real.box('Stone', (w, d, h), (0, 0, 0), m, .03); m3 = o.modifiers
        for v in o.data.vertices: v.co = [c + random.uniform(-.012, .012) for c in v.co]
        o.location = (r * math.sin(a), -r * math.cos(a), z); o.rotation_euler[2] = a; return o
    S = []; z = 0
    for row, (n, h) in enumerate([(13, .24), (12, .21), (14, .2), (13, .19)]):
        t = random.random()
        for i in range(n): S.append(stone(2 * math.pi * (i + t) / n, .9, z + h / 2, 2 * math.pi * .99 / n - .02, .32 + random.uniform(-.02, .03), h - .014, mossy if row == 0 or random.random() < .18 else random.choice(stone_)))
        z += h
    for i in range(10): S.append(stone(2 * math.pi * i / 10, .9, z + .055, 2 * math.pi * 1.04 / 10 - .012, .44, .11, random.choice(stone_)))
    real.join('Ring', S); real.lathe('Mortar', [(1.02, 0), (1.02, z), (.78, z), (.78, 0), (1.02, 0)], M('#6f695e', texture='Concrete', repeat=1)); real.lathe('Water', [(.79, 0), (0, .001), (0, -.05), (.79, -.05), (.79, 0)], water, (0, 0, .45)); top = z + .11
    # Oak frame: posts, braces, a turned drum with rope and a crank.
    for s in (-1, 1):
        real.box('Post', (.15, .15, 2.35), (s * 1.02, 0, 1.3), oak, .012); real.box('Post cap', (.2, .2, .05), (s * 1.02, 0, top + .025), iron, .006)
        for y in (-1, 1): b = real.box('Brace', (.08, .08, .72), (s * 1.02, y * .27, 2.12), oak, .008, (y * -42, 0, 0))
    real.box('Tie', (2.5, .12, .14), (0, 0, 2.42), beam, .012)
    real.lathe('Drum', [(0, -.8), (.085, -.8), (.11, -.76), (.11, .76), (.085, .8), (0, .8)], beam, (0, 0, 1.55), 'X'); real.lathe('Axle', [(0, -1.2), (.022, -1.2), (.022, 1.2), (0, 1.2)], iron, (0, 0, 1.55), 'X'); real.sweep('Crank', real.curve([(1.18, 0, 1.55), (1.24, 0, 1.55), (1.25, -.05, 1.5), (1.25, -.24, 1.3), (1.28, -.27, 1.27), (1.48, -.27, 1.27)], 5), .017, iron); real.lathe('Grip', [(0, 0), (.026, .01), (.032, .08), (.026, .17), (0, .18)], end, (1.33, -.27, 1.27), 'X')
    pts = [(-.3 + i * .0045, .125 * math.cos(i * .42), 1.55 + .125 * math.sin(i * .42)) for i in range(150)]; real.sweep('Rope on the drum', pts, .016, rope, sides=8); real.sweep('Rope', [(.0, -.126, 1.55), (.01, -.127, 1.3), (0, -.126, 1.2)], .014, rope, sides=8)
    # Bucket of staves with iron hoops, hanging in the opening.
    B = []; bz = .82
    for i in range(16): a = 2 * math.pi * i / 16; o = real.box('Stave', (.062, .018, .3), (0, 0, 0), oak, .003); o.location = (.15 * math.sin(a), -.126 - .15 * math.cos(a), bz + .15); o.rotation_euler = (math.radians(5), 0, a); B.append(o)
    B += [real.lathe('Hoop', [(r + .004, 0), (r + .007, .024), (r, .024), (r - .003, 0), (r + .004, 0)], iron, (0, -.126, bz + h)) for r, h in ((.152, .04), (.166, .22))] + [real.lathe('Bottom', [(.142, 0), (.142, .02), (0, .02), (0, 0)], end, (0, -.126, bz + .02))]; real.join('Bucket', B)
    real.sweep('Bucket handle', real.curve([(-.166, -.126, bz + .27), (-.13, -.126, bz + .37), (0, -.126, bz + .41), (.13, -.126, bz + .37), (.166, -.126, bz + .27)], 6), .007, iron)
    # Roof: boards under rows of curved clay tiles that overlap. Each tile is a mesh; copies keep it light and vary keeps it different.
    pitch = math.radians(40); run = 1.02; ridge = 3.28; L = run / math.cos(pitch)
    for s in (-1, 1):
        for i in range(7): t = (i + .5) / 7; real.box('Roof board', (2.9, L / 7 - .006, .025), (0, s * run * t, ridge - run * t * math.tan(pitch)), boards, .003, (-s * 40, 0, 0))
        for x in (-1.3, 0, 1.3): real.box('Rafter', (.07, L, .09), (x, s * run / 2, ridge - .06 - run / 2 * math.tan(pitch)), M('#a68a6c', texture='Wood', repeat=.7, along='Y', vary=True), .006, (-s * 40, 0, 0))
    prof = [(.095 * math.cos(math.pi * i / 10) * 1.0, .05 * math.sin(math.pi * i / 10)) for i in range(11)]; prof += [(x * .84, y * .8 - .004) for x, y in prof[::-1]]
    t = real.loft('Tile', [[(x * k, y, z * k) for x, z in prof] for y, k in ((-.17, 1.06), (.17, .92))], tile[0]); places = []
    rows, cols = 7, 15
    for s in (-1, 1):
        for r in range(rows):
            d = (r + .5) / rows * run * 1.03; zz = ridge + .035 - d * math.tan(pitch)
            for c in range(cols): places.append((((c - (cols - 1) / 2) * .196 + random.uniform(-.006, .006), s * d, zz + random.uniform(0, .008)), (40 + 4 if s < 0 else 40 + 4, random.uniform(-2, 2), (0 if s < 0 else 180) + random.uniform(-2, 2)), 1, random.randrange(3)))
    real.copies('Clay tiles', t, places, tile)
    rt = real.loft('Ridge tile', [[(x, y * 1.25 * k, z * 1.5 * k) for y, z in prof] for x, k in ((-.21, 1), (.21, .9))], tile[1]); real.copies('Ridge', rt, [((-1.32 + i * .33, 0, ridge + .05), (0, 0, random.uniform(-2, 2)), 1, i % 3) for i in range(9)], tile)
    random.setstate(keep); return _made('Well', was, at_, turn)
def cloth(color='#5f7a72', repeat=.35): return M(color, texture='Linen', repeat=repeat)
def sofa(at=(0, 0), turn=0, length=2.25, color='#5f7a72', pillows=True):
    """A sofa or, with length 1, an armchair: soft cushions with piping, turned legs. It faces -Y."""
    was = _was(); at_, turn_ = at, turn; sofa = cloth(color); r, g, b = real._hex(color); piping = M((r * .6, g * .6, b * .6), 0, .9); rust = cloth('#b4623c', .25); mustard = cloth('#c9983a', .25); walnut = M('#80573a', texture='Wood', repeat=.8, along='X', vary=True)
    SX, SY, SW = 0, 0, length
    def pad(name, size, at, m, turn=(0, 0, 0), power=5.0, seam=True):
        """A cushion: soft box, a little saggy, with a cord around its middle."""
        o = real.blob(name, size, (0, 0, 0), m, power, 40); w, d, h = (a / 2 for a in size); flat = min(range(3), key=lambda i: size[i]); P = [o]
        for v in o.data.vertices: x, y, z = v.co; v.co = [c + .006 * math.sin(x * 19 + at[0] * 9) * math.sin(y * 23 + z * 17) for c in v.co]
        if seam:
            ax = [a for a in range(3) if a != flat]; ring = []
            for i in range(56): a = 6.283 * i / 56; c, s = math.cos(a), math.sin(a); p = [0, 0, 0]; r = lambda t: math.copysign(abs(t) ** (2 / power), t); p[ax[0]] = r(c) * size[ax[0]] / 2; p[ax[1]] = r(s) * size[ax[1]] / 2; ring.append(p)
            P.append(real.sweep('cord', ring, .006, piping if m is sofa else m, closed=True, sides=8))
        bpy.context.view_layer.update(); T = Matrix.Translation(at) @ Matrix.Rotation(math.radians(turn[2]), 4, 'Z') @ Matrix.Rotation(math.radians(turn[1]), 4, 'Y') @ Matrix.Rotation(math.radians(turn[0]), 4, 'X')
        for q in P: q.matrix_world = T @ q.matrix_world
        return o
    real.box('Sofa frame', (SW, .82, .2), (SX, SY, .24), sofa, .03); real.blob('Sofa back', (SW, .2, .62), (SX, SY + .33, .55), sofa, 7, 40)
    for s in (-1, 1): real.blob('Sofa arm', (.2, .86, .46), (SX + s * (SW / 2 + .02), SY, .4), sofa, 5, 40); real.sweep('Arm cord', [(SX + s * (SW / 2 + .02) + .086 * math.cos(a) * 1.05, SY - .4, .4 + .2 * math.sin(a)) for a in [6.283 * k / 40 for k in range(40)]], .005, piping, closed=True)
    n = max(1, round(SW / .75)); cw = (SW - .16) / n
    for i in [k - (n - 1) / 2 for k in range(n)]: pad('Seat cushion', (cw + .01, .72, .19), (SX + i * cw, SY - .07, .42), sofa); pad('Back cushion', (cw, .2, .5), (SX + i * cw, SY + .2, .72), sofa, (-11, random.uniform(-2, 2), 0), 4.2)
    for s in (-1, 1):
        for y in (-.32, .32): real.lathe('Leg', [(.014, 0), (.024, .13), (.03, .15), (0, .15)], walnut, (SX + s * (SW / 2 - .1), SY + y, 0))
    if pillows:
        e = SW / 2 - .3; pad('Cushion', (.44, .16, .44), (-e, 0, .72), rust, (-20, 12, 14), 3.2); pad('Cushion', (.42, .15, .42), (e, -.02, .7), mustard, (-22, -14, -12), 3.2)
    return _made('Sofa', was, at_, turn_)
def table(at=(0, 0), turn=0, size=(1.6, .85, .75), color='#a8784c', round=False):
    """A table with rounded top, apron and tapered legs."""
    was = _was(); w, d, h = size; wood = M(color, texture='Wood', repeat=1, along='X', vary=True); wz = M(color, texture='Wood', repeat=.8, along='Z', vary=True); real.plate('Top', real.circle(w / 2, (0, 0), 64) if round else real.rect(w, d, .05), .034, 'Z', (0, 0, h - .034), wood, .01); a, b = (w * .3, w * .3) if round else (w / 2 - .09, d / 2 - .09)
    for s in (-1, 1): real.box('Apron', (a * 2, .022, .08), (0, s * b, h - .075), wood, .003); real.box('Apron', (.022, b * 2, .08), (s * a, 0, h - .075), wood, .003)
    for x in (-1, 1):
        for y in (-1, 1): real.sweep('Leg', [(x * a * 1.03, y * b * 1.03, 0), (x * a, y * b, h - .034)], lambda t: .017 + .011 * t, wz, sides=16)
    return _made('Table', was, at, turn)
def chair(at=(0, 0), turn=0, color='#a8784c', seat='#5f7a72'):
    """A dining chair with bent back and padded seat. It faces -Y."""
    was = _was(); wz = M(color, texture='Wood', repeat=.8, along='Z', vary=True); real.blob('Seat', (.45, .44, .07), (0, 0, .455), cloth(seat, .25), 5, 32); real.plate('Frame', real.rect(.43, .42, .05), .035, 'Z', (0, 0, .4), wz, .006)
    for x in (-1, 1): real.sweep('Front leg', [(x * .19, -.2, 0), (x * .18, -.17, .42)], lambda t: .014 + .006 * t, wz, sides=12); real.sweep('Back leg', real.curve([(x * .19, .24, 0), (x * .18, .18, .42), (x * .185, .22, .7), (x * .19, .29, .9)], 6), .017, wz, sides=12)
    for z, h in ((.86, .075), (.72, .05), (.6, .05)): real.loft('Rail', [[(x, .205 + (z - .6) * .22 + .035 * (1 - (x / .19) ** 2) + e, z + g) for e, g in ((-.009, -h / 2), (-.009, h / 2), (.009, h / 2), (.009, -h / 2))] for x in [-.19 + .38 * i / 14 for i in range(15)]], wz, bevel=.004)
    return _made('Chair', was, at, turn)
def books(at, length=.8, seed=1, turn=0):
    """A row of different books on a shelf, backs to -Y. at is the left end, on top of the shelf."""
    was = _was(); rnd = random.Random(seed); x = 0
    while x < length:
        t, h, d = rnd.uniform(.018, .045), rnd.uniform(.17, .27), rnd.uniform(.12, .16); real.box('Spine', (t, d, h), (x + t / 2, d / 2, h / 2), M(rnd.choice(('#2f4858', '#b5502f', '#d9b25a', '#6b7f5a', '#e6ddc8', '#7a2f35', '#39424a', '#a88b6a')), 0, .75), .002); rnd.random() < .5 and real.box('Label', (t * .7, .002, .03), (x + t / 2, -.001, h * .75), '#b98a3c', 0); x += t + .0015
    return _made('Books', was, at, turn)
def shelf(at=(0, 0), turn=0, size=(1.0, .3, 1.9), rows=5, color='#a8784c', full=.8, seed=1):
    """A bookcase that faces -Y, filled with books."""
    was = _was(); w, d, h = size; m = M(color, texture='Wood', repeat=.9, along='X', vary=True); mz = M(color, texture='Wood', repeat=.9, along='Z', vary=True); rnd = random.Random(seed)
    for s in (-1, 1): real.box('Side', (.022, d, h), (s * (w / 2 - .011), 0, h / 2), mz, .003)
    real.box('Back', (w - .04, .008, h - .06), (0, d / 2 - .006, h / 2), mz, 0); real.box('Plinth', (w - .04, .018, .06), (0, -d / 2 + .02, .03), m, .002)
    for i in range(rows + 1):
        z = .07 + (h - .085) * i / rows; real.box('Shelf', (w - .042, d - .012, .02), (0, 0, z), m, .003)
        if i < rows and rnd.random() < full: L = (w - .07) * rnd.uniform(.45, .92); books((-w / 2 + .03 if rnd.random() < .6 else w / 2 - .06 - L, -d / 2 + .06, z + .011), L, seed * 9 + i)
    return _made('Bookcase', was, at, turn)
def lamp(at=(0, 0), height=1.6, color='#f0e2c0', light=True):
    """A floor lamp, or a table lamp with height .5, and its light."""
    was = _was(); brass = M('#c39a4e', 1, .28); k = min(1, .45 + height * .35); real.lathe('Foot', [(0, 0), (.14 * k, 0), (.14 * k, .012), (.02, .025), (.01, .05), (.01, height), (0, height)], brass); real.lathe('Shade', [(.09 * k, .24 * k), (.19 * k, 0), (.186 * k, 0), (.086 * k, .24 * k), (.09 * k, .24 * k)], M(color, 0, .9, .5), (0, 0, height - .2 * k), steps=40); real.blob('Bulb', (.07 * k, .07 * k, .09 * k), (0, 0, height - .02), M('#ffe0a8', 0, .3, 3), 2, 16)
    for i in range(3): a = i * 2.094; real.sweep('arm', [(0, 0, height - .19 * k), (math.cos(a) * .187 * k, math.sin(a) * .187 * k, height - .19 * k)], .003, brass, sides=5)
    if light: real.light(name='Lamp glow', light='Point', position=(at[0], at[1], (at[2] if len(at) > 2 else 0) + height - .25), color='#FFC98A', brightness=1.6, range=3.4)
    return _made('Lamp', was, at)
def plant(at=(0, 0), height=1.4, seed=1):
    """A potted plant with big bent leaves."""
    was = _was(); leafm = [M(c, 0, .45) for c in ('#3c6b34', '#54823f', '#2e5a30')]; pot = M('#c9bfae', 0, .85); rnd = random.Random(seed); real.lathe('Pot', [(0, 0), (.14, 0), (.19, .3), (.19, .33), (.17, .33), (.165, .28), (0, .28)], pot); real.lathe('Soil', [(.165, 0), (0, .01), (0, -.01), (.165, 0)], M(texture='Dirt', repeat=.4), (0, 0, .285))
    for i in range(15):
        a = i * 2.4; r = rnd.uniform(.16, .42); z = rnd.uniform(.55, 1.05) * height; c, s = math.cos(a), math.sin(a); tip = (c * r, s * r, z); real.sweep('stalk', real.curve([(c * .03, s * .03, .28), (c * r * .35, s * r * .35, z * .7), tip], 6), lambda t: .008 - .004 * t, leafm[1], sides=6); L = rnd.uniform(.24, .36)
        def leaf(u, v, tip=tip, L=L, c=c, s=s): w = L * .36 * math.sin(math.pi * min(1, v * .93 + .05)) ** .7 * (1 - .28 * v); q = (u - .5) * 2 * w; f = v * L; return (tip[0] + c * f * .9 - s * q, tip[1] + s * f * .9 + c * q, tip[2] + .1 * L * math.sin(v * 3) - L * .75 * v * v + abs(q) * .35)
        real.sheet('leaf', leaf, 8, 12, .0015, leafm[i % 3])
    return _made('Plant', was, at)
def floorboards(size, at=(0, 0, 0), color='#c79c6c', width=.14):
    """A floor of single boards, its top at the height of at."""
    was = _was(); rnd = random.Random(1); W, D = size; r, g, b = real._hex(color); oak = [M((r * k, g * k, b * k), texture='Wood', repeat=.9, along='X', vary=True) for k in (1, .86, 1.12)]; real.box('Below', (W, D, .04), (0, 0, -.036), M('#1d1510', 0, 1), 0)
    for i in range(int(D / width)):
        y = -D / 2 + (i + .5) * width; x = -W / 2 - rnd.uniform(0, 1.2)
        while x < W / 2:
            L = rnd.uniform(.9, 1.6); a, e = max(x, -W / 2), min(x + L, W / 2); x += L
            if e - a > .05: real.box('b', (e - a - .003, width - .003, .02), ((a + e) / 2, y, -.01 + rnd.uniform(-.0006, .0006)), rnd.choice(oak), .0015)
    return _made('Floorboards', was, at)
def room(size=(5.2, 4.4, 2.75), at=(0, 0), wall='#c9cfc4', floor='#c79c6c', window=True):
    """Two walls and a floor, open to the front (-Y) and the left: boards, skirting, crown, and a window with curtains in the +X wall. Furniture against the back wall stands at y = size[1] / 2 minus half its depth."""
    was = _was(); W, D, H = size; at_ = at; wm = M(wall, texture='Plaster', repeat=2.2); white = M('#eeeae1', 0, .5); linen = cloth('#efe9db', .3); brass = M('#c39a4e', 1, .28); floorboards((W, D), color=floor); real.box('Back wall', (W + .4, .2, H), (.2, D / 2 + .1, H / 2), wm, 0); ww, wh, z0 = min(1.9, D * .43), min(1.6, H - 1.1), .75; wy = -.08 * D
    real.plate('Window wall', [(-D / 2, 0), (D / 2 + .2, 0), (D / 2 + .2, H), (-D / 2, H)], .3, 'X', (W / 2, 0, 0), wm, 0, holes=[real.rect(ww, wh, 0, (wy, z0 + wh / 2))] if window else ())
    for z, pr in ((0, [(0, 0), (.018, 0), (.018, .09), (.012, .11), (.006, .12), (0, .12)]), (H - .1, [(0, 0), (.02, 0), (.05, .03), (.08, .07), (.08, .1), (0, .1)])): real.sweep('Trim', [(-W / 2, D / 2, z), (W / 2, D / 2, z)], pr, white); real.sweep('Trim', [(W / 2, D / 2, z), (W / 2, -D / 2, z)], pr, white)
    if window:
        X = W / 2 + .12; real.plate('f', real.rect(ww, wh, 0, (wy, z0 + wh / 2)), .09, 'X', (X, 0, 0), white, .006, holes=[real.rect(ww / 2 - .1, wh - .13, 0, (wy + s * (ww / 4 - .01), z0 + wh / 2)) for s in (-1, 1)]); real.box('sill', (.34, ww + .16, .04), (W / 2 + .05, wy, z0 - .02), white, .01); real.box('Day', (.01, ww, wh), (X + .1, wy, z0 + wh / 2), M('#dcebf5', 0, 1, 1.2), 0)
        for s in (-1, 1):
            for t in (.36, .68): real.box('g', (.03, ww / 2 - .1, .022), (X + .05, wy + s * (ww / 4 - .01), z0 + wh * t), white, .003)
        top = min(H - .2, z0 + wh + .17); real.sweep('Rail', [(W / 2 - .1, wy - ww * .76, top), (W / 2 - .1, wy + ww * .76, top)], .013, brass)
        for s in (-1, 1): real.sheet('Curtain', lambda u, v, s=s: (W / 2 - .1 + (.045 + .02 * (1 - v)) * math.sin(u * 60 + s), wy + s * (ww * .73 - u * (.42 + .05 * math.sin(v * 3))), .03 + v * (top - .05)), 90, 14, .004, linen)
    return _made('Room', was, at_)
def scatter(objects, area, count, ground=0, scale=(.8, 1.25), gap=2, keep=None, seed=1):
    """Copies of the given objects at random over area (x0, y0, x1, y1), gap apart: forests, rocks. The originals move to the first places."""
    l = list(objects) if hasattr(objects, '__len__') else [objects]; rnd = random.Random(seed); x0, y0, x1, y1 = area; at, i, out = [], 0, []
    while len(at) < count and i < count * 60:
        i += 1; x, y = rnd.uniform(x0, x1), rnd.uniform(y0, y1)
        if any(math.dist((x, y), q) < gap for q in at) or keep and not keep(x, y): continue
        k = len(at); at.append((x, y)); o = l[k] if k < len(l) else copy(l[k % len(l)], (0, 0)); s = rnd.uniform(*scale); o.location = (x, y, _level(ground, x, y)); o.rotation_euler = (0, 0, rnd.uniform(0, 6.283)); o.scale = (s * l[k % len(l)].scale[0] if k < len(l) else s,) * 3; out.append(o)
    return out

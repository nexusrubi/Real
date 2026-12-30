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
    """A tree with real branches and thousands of leaves. kind: oak, birch, pine, palm, dead. color: green, dark, autumn, blossom. For a forest make 3 and copy them with real.copy."""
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
def wheel(at=(0, 0, .35), radius=.35, width=.245, turn=0, rim='#a9adb3', caliper='#b3161b', brakes=True, style='sport'):
    """A finished wheel. style: sport has thin spokes over a drilled disc and caliper, offroad has chunky lugs, a deep dish and a bolted ring. The axle runs along X with the outside to +X; use turn=180 for the other side. Make one and use real.copy for the rest."""
    was = _was(); at_ = at
    rough = style == 'offroad'; brakes = brakes and not rough
    R, W, RIM = .35, .245, .205 if rough else .235                                   # tire radius, tire width, rim radius. The axle runs along X, the outside is +X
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
    def add(x0, x1, a0, a1, lean, top=R): v, f = block(x0, x1, a0, a1, lean, top); m = len(V); V.extend(v); F.extend([tuple(j + m for j in q) for q in f])
    if rough:                                                     # big lugs: two staggered middle rows and shoulders that wrap down the sidewall
        n = 30
        for i in range(n):
            a = 2 * math.pi * i / n; g = 2 * math.pi / n
            add(-.052, -.006, a + g * .10, a + g * .74, 1.6, R + .004); add(.006, .052, a + g * .60, a + g * 1.24, 1.6, R + .004)
            for q in (-1, 1):
                l = .5 if q > 0 else 0; long = .60 if i % 2 else .48; x0, x1 = sorted((q * .064, q * (h + .002))); add(x0, x1, a + g * l, a + g * (l + long), -q * .5, R + .004); r0, r1 = R - (.060 if i % 2 else .044), R - .006; m = len(V)
                for x in (q * (h - .012), q * (h + .006)):
                    for r in (r0, r1):
                        for t in (a + g * l, a + g * (l + long)): V.append((x, r * math.sin(t), r * math.cos(t)))
                F.extend([(m, m + 1, m + 3, m + 2), (m + 4, m + 6, m + 7, m + 5), (m, m + 4, m + 5, m + 1), (m + 2, m + 3, m + 7, m + 6), (m, m + 2, m + 6, m + 4), (m + 1, m + 5, m + 7, m + 3)])
    else:
        for x0, x1, n, lean in [(-h + .008, -.066, 60, 1.4), (-.058, -.024, 48, -2.6), (-.017, .017, 48, 0), (.024, .058, 48, 2.6), (.066, h - .008, 60, -1.4)]:
            for i in range(n): a = 2 * math.pi * i / n; gap = (.0045 if lean or i % 2 == 0 else .0015) / R; add(x0, x1, a + gap / 2, a + 2 * math.pi / n - gap / 2, lean)
    me = bpy.data.meshes.new('Tread'); me.from_pydata(V, [], F); me.materials.append(soft); o = bpy.data.objects.new('Tread', me); bpy.context.collection.objects.link(o)
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); bm.to_mesh(me); bm.free()
    for r, w in ((RIM + .024, .0016), (RIM + .034, .001), (RIM + .094, .0014)): real.lathe('Sidewall ring', [(r - .002, 0), (r - .0012, w), (r + .0012, w), (r + .002, 0), (r - .002, 0)], soft, (h - .0035, 0, 0), 'X', steps=128)
    # Rim: barrel with lips and a drop center, then ten twin spokes with real depth, polished on the face.
    real.lathe('Barrel', [(RIM - .002, -h + .03), (RIM + .008, -h + .03), (RIM + .009, -h + .036), (RIM - .006, -h + .042), (RIM - .012, -.05), (RIM - .034, -.03), (RIM - .034, .01), (RIM - .012, .035), (RIM - .008, h - .046), (RIM + .009, h - .036), (RIM + .009, h - .029), (RIM + .002, h - .026), (RIM - .008, h - .032), (RIM - .017, h - .05), (RIM - .02, .03), (RIM - .042, .01), (RIM - .042, -.032), (RIM - .02, -.055), (RIM - .012, -h + .034), (RIM - .002, -h + .03)], alloy, axis='X', steps=120, smooth=30)
    real.lathe('Lip', [(RIM + .0025, 0), (RIM + .0095, -.002), (RIM + .0085, .003), (RIM + .002, .0035), (RIM - .004, .001), (RIM + .0025, 0)], face, (h - .029, 0, 0), 'X', steps=120)
    if rough:
        # A deep dish with eight windows, a hub with a cap, and a clamped ring with bolts all around.
        x = h - .075; hole = [[(r * math.cos(t), r * math.sin(t)) for r, t in ((.086, c - .15), (RIM - .040, c - .24), (RIM - .034, c - .08), (RIM - .034, c + .08), (RIM - .040, c + .24), (.086, c + .15), (.080, c))] for c in [math.tau * i / 8 for i in range(8)]]
        real.plate('Dish', real.circle(RIM - .012, (0, 0), 72), .016, 'X', (x, 0, 0), alloy, .004, holes=hole + [real.circle(.036, (0, 0), 32)]); real.lathe('Dish back', [(0, 0), (RIM - .02, 0), (RIM - .02, .006), (0, .006)], black, (x - .07, 0, 0), 'X', steps=48)
        for i in range(8): a = math.tau * (i + .5) / 8; real.loft('Rib', [[(x + .014 + d * k, r * math.sin(a) + e * w_ * math.cos(a), r * math.cos(a) - e * w_ * math.sin(a)) for d, e in ((-.004, -1), (.012, -.6), (.012, .6), (-.004, 1))] for r, w_, k in ((.055, .018, 1), (.12, .013, 1), (RIM - .022, .017, .6))], alloy, smooth=30)
        real.lathe('Hub ring', [(.034, 0), (.062, 0), (.062, .014), (.056, .020), (.040, .020), (.034, .014), (.034, 0)], alloy, (x + .008, 0, 0), 'X', steps=48); real.lathe('Cap', [(0, 0), (.032, 0), (.032, .034), (.026, .042), (0, .044)], black, (x + .006, 0, 0), 'X', steps=36)
        for i in range(6): a = math.tau * i / 6; real.lathe('Lug nut', [(0, .026), (.0065, .026), (.0085, .022), (.0085, 0), (0, 0)], steel, (x + .012, .072 * math.sin(a), .072 * math.cos(a)), 'X', steps=6, smooth=0)
        real.lathe('Clamp ring', [(RIM - .024, 0), (RIM + .012, 0), (RIM + .013, .010), (RIM + .008, .016), (RIM - .018, .016), (RIM - .024, .010), (RIM - .024, 0)], alloy, (h - .034, 0, 0), 'X', steps=96); P, G = [], []
        for i in range(24):                                       # the ring's bolts, as one mesh
            a = math.tau * i / 24; c = (0, (RIM - .005) * math.sin(a), (RIM - .005) * math.cos(a)); m = len(P)
            for e in (h - .021, h - .010): P += [(e, c[1] + .0062 * math.sin(math.tau * j / 6), c[2] + .0062 * math.cos(math.tau * j / 6)) for j in range(6)]
            G += [tuple(m + 6 + j for j in range(5, -1, -1)), tuple(m + j for j in range(6))] + [(m + j, m + 6 + j, m + 6 + (j + 1) % 6, m + (j + 1) % 6) for j in range(6)]
        me = bpy.data.meshes.new('Ring bolts'); me.from_pydata(P, [], G); me.materials.append(steel); o = bpy.data.objects.new('Ring bolts', me); bpy.context.collection.objects.link(o); bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); bm.to_mesh(me); bm.free()
    else:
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

    if not brakes: real.lathe('Drum', [(0, -.1), (.12, -.1), (.13, -.09), (.13, 0), (0, 0)], cast, axis='X', steps=40); return _made('Wheel', was, at_, turn, (width / .245, radius / .35, radius / .35))
    # Behind it: a vented disc with drilled rows and a wavy edge of slots, its bell, a six piston caliper, hub.
    rows = [real.circle(.0036, (r * math.cos(a), r * math.sin(a)), 10) for k in range(12) for j, r in enumerate((.112, .134, .156)) for a in [2 * math.pi * (k + j * .33) / 12]]
    for x in (-.004, .016): real.plate('Disc', real.circle(.172, (0, 0), 72), .008, 'X', (x, 0, 0), steel, 0, holes=[real.circle(.092, (0, 0), 48)] + (rows if x > 0 else []))
    real.join('Vanes', [real.box('v', (.017, .07, .004), (.010, .132 * math.sin(a), .132 * math.cos(a)), cast, 0, (math.degrees(-a) + 65, 0, 0)) for a in [2 * math.pi * i / 40 for i in range(40)]])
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

# ---------------------------------------------------------------- Shaping: the pieces a real vehicle is made of
V = Vector
def facing(o, at, d):
    """Stands something made around Z at `at`, with its Z pointing along d."""
    d = V(d).normalized(); x = V((0, 0, 1)).cross(d); x = x.normalized() if x.length > 1e-4 else V((1, 0, 0)); y = d.cross(x); a = V(at)
    o.matrix_world = Matrix(((x.x, y.x, d.x, a.x), (x.y, y.y, d.y, a.y), (x.z, y.z, d.z, a.z), (0, 0, 0, 1))); return o
def turned(name, profile, material, at, d, steps=36): return facing(real.lathe(name, profile, material, steps=steps), at, d)
_OUT = {'-Y': V((0, -1, 0)), '+Y': V((0, 1, 0)), '+X': V((1, 0, 0)), '-X': V((-1, 0, 0)), '+Z': V((0, 0, 1))}
def _ccw(o, side):
    a = sum(o[i - 1][0] * o[i][1] - o[i][0] * o[i - 1][1] for i in range(len(o))); return list(o) if a > 0 else list(o)[::-1]
def _mesh(name, pts, faces, material, smooth=30):
    me = bpy.data.meshes.new(name); me.from_pydata([tuple(p) for p in pts], [], faces); me.materials.append(M(material) if isinstance(material, str) else material); me._angle = float(smooth); o = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(o); return o
def pocket(s, body, outline, side, depth=.12, material=None, cover=None, shrink=.9, seal=True, name='Pocket'):
    """Cuts a hole in a body and lines it: walls going in, a back, a clear cover flush with the body and a rubber seal. For lamps, intakes, vents and screens. Gives a function that finds a place inside: place(u, v, how deep)."""
    outline = _ccw(outline, side); d = _OUT[side]; dark = material or M('#17191b', .3, .4); fine = real._fine(outline, .04, True); e = [p for p, n in s.hits(fine, side)]
    if cover: s.split(body, outline, side, name + ' cover', .0025, .005, cover, .002)
    else: s.split(body, outline, side, name + ' gone', .002, .004, dark, .002); bpy.data.objects.remove(bpy.data.objects[max((o.name for o in bpy.data.objects if o.name.startswith(name + ' gone')), key=lambda n: (len(n), n))])
    n = len(e); c = sum(e, V((0, 0, 0))) / n; k = []
    for p in e: q = c + (p - c) * shrink; k.append(p - d * depth + (q - p) - d * (q - p).dot(d))
    # The outside of the lining is a thin wall too, so it is closed.
    m = sum(k, V((0, 0, 0))) / n; e = [p - d * .003 for p in e]; I = e + k + [m]; mid = c - d * depth * .4; O = [p + (p - mid).normalized() * .004 for p in I]; N = len(I)
    F = [(i, (i + 1) % n, (i + 1) % n + n, i + n) for i in range(n)] + [(i + n, (i + 1) % n + n, 2 * n) for i in range(n)]
    a, b, g = I[0], I[1], I[1 + n]; flip = (b - a).cross(g - a).dot(mid - a) < 0
    if flip: F = [t[::-1] for t in F]
    R = [(i, i + N, (i + 1) % n + N, (i + 1) % n) for i in range(n)]
    _mesh(name, I + O, F + [tuple(i + N for i in t[::-1]) for t in F] + (R if not flip else [t[::-1] for t in R]), dark, 40)
    if seal: s.trim(outline, side, .006, M('#0c0d0e', 0, .7), name + ' seal', True, flat=.8)
    return lambda u, v, deep=0: s.at(u, v, side) - d * deep
def _span(o, v):
    """How far an outline reaches from side to side at height v."""
    x = []
    for a, b in zip(o, o[1:] + o[:1]):
        if (a[1] <= v) != (b[1] <= v): x.append(a[0] + (b[0] - a[0]) * (v - a[1]) / (b[1] - a[1]))
    return (min(x), max(x)) if len(x) > 1 else None
def headlight(s, body, outline, side='-Y', kind='led', depth=.13, lit=1.0):
    """A whole headlight sunk into a body: dark housing, chrome bowls with glass projector lenses, a light tube, cooling fins, an amber cell and a clear cover that follows the body. kind: led, projector, round, truck. s = real.on(body) from before the first cut."""
    o = _ccw(outline, side); us, vs = [p[0] for p in o], [p[1] for p in o]; w, h = max(us) - min(us), max(vs) - min(vs); inn = 1 if abs(min(us)) < abs(max(us)) else -1; d = _OUT[side]
    chrome, dark, glass, led, amber, black = M('#d5d9dc', 1, .08), M('#1a1c1f', .4, .35), M('#9fb4c4', .1, .02, 0, .45), M('#f3f8ff', 0, .2, 1.5 * lit), M('#e8871e', .1, .2), M('#0b0c0d', .2, .3)
    at = pocket(s, body, o, side, depth, dark, M('#e6eef2', 0, .02, 0, .10), .9, name='Headlight')
    def lens(u, v, r):
        c = at(u, v, depth * .52)
        turned('Reflector', [(r * .45, -r * .55), (r * .72, -r * .42), (r * .92, -r * .12), (r, r * .28), (r * 1.06, r * .28), (r * .98, -r * .2), (r * .76, -r * .52), (r * .45, -r * .62), (r * .45, -r * .55)], chrome, c, d, 40)
        turned('Lens ring', [(r * .62, 0), (r * .74, .0), (r * .76, r * .16), (r * .70, r * .24), (r * .62, r * .2), (r * .62, 0)], black, c, d, 40)
        turned('Lens', [(0, -r * .1), (r * .62, -r * .1), (r * .63, r * .1), (r * .55, r * .3), (r * .38, r * .45), (r * .18, r * .53), (0, r * .55)], glass, c, d, 36); turned('Light source', [(0, -r * .4), (r * .36, -r * .4), (r * .36, -r * .14), (0, -r * .14)], led, c, d, 20)
    n = {'round': 1, 'truck': 2, 'projector': 2, 'led': 3}.get(kind, 2); tall = h > w * .8
    if kind == 'round' or w < h * 1.25 and not tall: lens((min(us) + max(us)) / 2, (min(vs) + max(vs)) / 2, min(w, h) * .40)
    else:
        for i in range(n):
            if tall:
                v = min(vs) + h * (i + .5) / n; q = _span(o, v); t = .36 if w > h * .7 else .5; u = q[0] + (q[1] - q[0]) * (t if inn > 0 else 1 - t); lens(u, v, min(h / n * .41, (q[1] - q[0]) * .34))
                if t < .5:
                    for j in range(4): e = q[0] + (q[1] - q[0]) * ((.68 + j * .045) if inn > 0 else (.32 - j * .045)); facing(real.box('Reflector step', (w * .036, h / n * .62, .02), (0, 0, 0), chrome, .003), at(e, v, depth * (.62 - j * .05)), d)
                continue
            t = (.17 + .27 * i) if n == 3 else (.24 + .34 * i); u = (min(us) + w * t) if inn > 0 else (max(us) - w * t); q = sorted(p for p in [min(vs) + h * j / 24 for j in range(25)] if (lambda a: a and a[0] < u < a[1])(_span(o, p)))
            if len(q) > 2: lens(u, (q[0] + q[-1]) / 2, max(.014, min((q[-1] - q[0]) * .36, w * .125)))
        # Fins and the amber cell at the outer end.
        for i in range(6):
            t = .82 + i * .022; u = (min(us) + w * t) if inn > 0 else (max(us) - w * t); q = [p for p in [min(vs) + h * j / 24 for j in range(25)] if (lambda a: a and a[0] < u < a[1])(_span(o, p))]
            if len(q) > 6: real.sweep('Amber cell', [at(u, q[2], depth * .4), at(u, q[-3], depth * .4)], .0045, amber, sides=8)
    if kind != 'round':
        ring = [p for p in real._fine(real._inset(o, min(w, h) * .09), .02, True)]; low = min(vs) + h * (.42 if kind == 'led' else 2); run = [at(u, v, .022) for u, v in ring if v <= low] if kind == 'led' else [at(u, v, .022) for u, v in ring if v >= max(vs) - h * .45 or (abs(u) < min(abs(min(us)), abs(max(us))) + w * .18)]
        far = [i for i in range(1, len(run)) if (run[i] - run[i - 1]).length > .06]; run = run[far[0]:] + run[:far[0]] if far else run
        if len(run) > 3: real.sweep('Light tube', run, min(.0075, h * .06), led, sides=10); real.sweep('Tube bed', [p - d * .010 for p in run], min(.012, h * .09), black, sides=8)
def taillight(s, body, outline, side='+Y', depth=.07, lit=.5):
    """A rear lamp sunk into a body: dark housing, a loop of light, rows of red cells, a white and an amber part, all under a red cover."""
    o = _ccw(outline, side); us, vs = [p[0] for p in o], [p[1] for p in o]; w, h = max(us) - min(us), max(vs) - min(vs); d = _OUT[side]; red, glow, white, amber = M('#8d0d10', .2, .18), M('#ff2418', 0, .2, 1.1 * lit), M('#e9eef0', .1, .1), M('#d97a18', .1, .2)
    at = pocket(s, body, o, side, depth, M('#1b0c0d', .3, .35), M('#a80f14', .05, .03, 0, .34), .92, name='Tail lamp'); ring = [at(u, v, .018) for u, v in real._fine(real._inset(o, min(w, h) * .13), .02, True)]; real.sweep('Tail tube', ring, min(.007, h * .06), glow, closed=True, sides=10)
    a = real._inset(o, min(w, h) * .27); nx, ny = max(3, int(w / .028)), max(1, int(h / .034))
    for j in range(ny):
        v = min(p[1] for p in a) + (max(p[1] for p in a) - min(p[1] for p in a)) * (j + .5) / ny; q = _span(a, v)
        if q:
            for i in range(nx): u = q[0] + (q[1] - q[0]) * (i + .5) / nx; k = (q[1] - q[0]) / nx * .42; m = white if ny > 1 and j == 0 else amber if ny > 2 and j == 1 else red; facing(real.box('Cell', (k * 2, min(.024, h / ny * .55), .012), (0, 0, 0), m, .003), at(u, v, depth * .55), d)
def grille(s, body, outline, side='-Y', kind='bars', depth=.07, frame=None, color=None, count=0):
    """An opening with real depth: a dark back, bars, mesh or honeycomb that follows the nose, and a frame. kind: bars, upright, mesh, honeycomb, open."""
    o = _ccw(outline, side); us, vs = [p[0] for p in o], [p[1] for p in o]; w, h = max(us) - min(us), max(vs) - min(vs); fr = frame or M('#1a1b1d', .5, .25); m = color or M('#131416', .4, .35); at = pocket(s, body, o, side, depth, M('#08090a', .1, .8), None, .96, False, 'Grille')
    if kind == 'bars':
        for i in range(count or max(2, int(h / .035))):
            v = min(vs) + h * (i + .5) / (count or max(2, int(h / .035))); q = _span(o, v)
            if q and q[1] - q[0] > .04: n = max(4, int((q[1] - q[0]) / .05)); real.sweep('Bar', [at(q[0] + (q[1] - q[0]) * j / n, v, .016) for j in range(n + 1)], real.rect(.022, .011, .004) , m, sides=8)
    elif kind != 'open':
        turn = [(p[1], p[0]) for p in o]; g = .026 if kind == 'mesh' else .034 if kind == 'honeycomb' else .05
        if kind == 'honeycomb':
            # Six sided cells as one sheet: each wall is drawn once.
            r = g * .58; done = set(); dx, dy = r * 1.732, r * 1.5
            for j in range(int(h / dy) + 2):
                for i in range(int(w / dx) + 2):
                    c = (min(us) + i * dx + (dx / 2 if j % 2 else 0), min(vs) + j * dy)
                    for k in (0, 1, 2):
                        a, b = [(c[0] + r * math.sin(math.pi / 3 * t), c[1] + r * math.cos(math.pi / 3 * t)) for t in (k, k + 1)]
                        if real._within(o, *a) and real._within(o, *b): done.add((a, b))
            _wires(s, side, done, .0032, .012, m)
        else:
            L = set()
            for i in range(1, int(w / g) + 1):
                u = min(us) + w * i / (int(w / g) + 1); q = _span(turn, u)
                if q: L.add(((u, q[0]), (u, q[1])))
            if kind == 'mesh':
                for i in range(1, int(h / g) + 1):
                    v = min(vs) + h * i / (int(h / g) + 1); q = _span(o, v)
                    if q: n = max(1, int((q[1] - q[0]) / .06)); [L.add(((q[0] + (q[1] - q[0]) * j / n, v), (q[0] + (q[1] - q[0]) * (j + 1) / n, v))) for j in range(n)]
            _wires(s, side, L, .0028 if kind == 'mesh' else .007, .012, m)
    s.trim(o, side, .009, fr, 'Grille frame', True, flat=.8); return at
def _wires(s, side, lines, r, deep, material):
    """Many thin square bars as one mesh."""
    L = list(lines); d = _OUT[side]; p = [h[0] - d * deep for h in s.hits([q for l in L for q in l], side)]; P, F = [], []
    for i in range(0, len(p), 2):
        a, b = p[i], p[i + 1]; t = (b - a).normalized(); n = t.cross(d).normalized() * r; k = d * r * 1.6; m = len(P)
        for e in (a, b): P += [e + n + k, e - n + k, e - n - k, e + n - k]
        F += [(m, m + 1, m + 5, m + 4), (m + 1, m + 2, m + 6, m + 5), (m + 2, m + 3, m + 7, m + 6), (m + 3, m, m + 4, m + 7), (m + 3, m + 2, m + 1, m), (m + 4, m + 5, m + 6, m + 7)]
    if P: _mesh('Mesh', P, F, material, 20)
def arch(body, at, radius, side=1, depth=.34, flare=.014, material=None, lip=None, clear=0):
    """A round wheel arch: cuts the body, lines the well and adds a lip that stands out. at is the middle of the wheel."""
    x, y, z = at; s = real.on(body); k = '+X' if side > 0 else '-X'; ang = [math.radians(-28 + 236 * i / 40) for i in range(41)]
    ring = [(y + math.cos(a) * radius * 1.012, z + math.sin(a) * radius * 1.012) for a in ang if z + math.sin(a) * radius > clear + .01]; s.trim(ring, k, flare, lip or M('#17181a', .1, .55), 'Arch lip', flat=.55, lift=-.001, step=.03)
    real.cut(body, real.circle(radius, (y, z), 64), 'X', (x - .22, x + .30) if side > 0 else (x - .30, x + .22))
    P, F = [], []; X = [x + side * .10 - side * depth, x + side * .075]; m = len(ang)
    for t in (0, .006):
        for q in X: P += [(q, y + math.cos(a) * (radius + .004 + t), z + math.sin(a) * (radius + .004 + t)) for a in ang]
    for i in range(m - 1): F += [(i, i + 1, m + i + 1, m + i), (2 * m + i, 3 * m + i, 3 * m + i + 1, 2 * m + i + 1), (i, 2 * m + i, 2 * m + i + 1, i + 1), (m + i, m + i + 1, 3 * m + i + 1, 3 * m + i)]
    F += [(0, m, 3 * m, 2 * m), (m - 1, 3 * m - 1, 4 * m - 1, 2 * m - 1)]; o = _mesh('Wheel well', P, F, material or M('#111213', 0, .85)); bm = bmesh.new(); bm.from_mesh(o.data); bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:]); bm.to_mesh(o.data); bm.free()

# ---------------------------------------------------------------- Inside a vehicle
def _hide(color): return M('#ffffff', 0, .52, base=color, repeat=.15, layers=[{'kind': 'Cracks', 'color': '#000000', 'scale': [60, 60], 'opacity': .16, 'cover': .12, 'height': -.3}, {'kind': 'Noise', 'color': '#000000', 'scale': [5, 5], 'opacity': .12, 'cover': .5}])
def _rug(color): return M('#ffffff', 0, .97, base=color, repeat=.12, layers=[{'kind': 'Speckle', 'color': '#000000', 'scale': [30, 30], 'opacity': .5, 'cover': .5}, {'kind': 'Speckle', 'color': '#8a8c90', 'scale': [36, 36], 'opacity': .18, 'cover': .4}])
def seat(at=(0, 0, 0), turn=0, color='#2b2c2f', stitch='#8d8f92', sport=False, width=.52, belt=True):
    """A car seat with bolsters, sewn channels, headrest, rails, levers and belt buckle. at is the floor under its middle, it faces -Y."""
    was = _was(); at_ = at; hide, thread, plas = _hide(color), M(stitch, 0, .6), M('#17181a', 0, .55); steel = M('#8d9094', 1, .3); w = width / 2; b = .055 if sport else .036
    def ring(y, z, hw, th, bol, up, fw):          # a cross section: hollow in the middle, bolsters at the sides
        p = [(-hw, -.3), (-hw * 1.02, .35), (-hw * .93, 1), (-hw * .78, 1), (-hw * .60, .25), (-hw * .3, .06), (0, 0), (hw * .3, .06), (hw * .60, .25), (hw * .78, 1), (hw * .93, 1), (hw * 1.02, .35), (hw, -.3), (hw * .8, -1), (0, -1), (-hw * .8, -1)]; out = []
        for x, k in p: t = bol * k if k >= 0 else th * k; out.append((x, y + fw[0] * t, z + fw[1] * t))
        return out
    c = [(-.27, .335, .86, .030, .3), (-.265, .365, .94, .055, .5), (-.22, .385, 1, .085, .7), (-.10, .375, 1, .10, 1), (.05, .355, 1, .10, 1), (.17, .345, .97, .09, .9), (.22, .345, .93, .07, .6)]
    real.loft('Cushion', [ring(y, z, w * k, th, b * q, 0, (0, 1)) for y, z, k, th, q in c], hide, smooth=50)
    k = [(.36, .93, .06, .5), (.42, 1, .085, 1), (.55, 1.02, .095, 1.25), (.70, .98, .09, 1.2), (.82, .88, .075, .7), (.90, .74, .06, .3), (.935, .62, .035, .1)]; lean = lambda z: .20 + (z - .36) * .36
    real.loft('Backrest', [ring(lean(z), z, w * q, th, b * j, 0, (-.94, .34)) for z, q, th, j in k], hide, smooth=50)
    y = lean(1.06); real.blob('Headrest', (.27, .10, .17), (0, y - .01, 1.055), hide, 3.2, 24); [real.sweep('Headrest post', [(x, lean(.90), .90), (x, y, 1.02)], .006, steel, sides=8) for x in (-.06, .06)]
    for i in range(5): yy = -.20 + i * .085; zz = .385 - max(0, yy + .22) * .10; real.sweep('Stitch', [(x * w, yy, zz + .003 + abs(x) ** 2 * b * .55) for x in (-.55, -.3, 0, .3, .55)], .0032, thread if sport else plas, sides=6)
    for i in range(6): z = .46 + i * .075; real.sweep('Stitch', [(x * w, lean(z) - .002 - abs(x) ** 2 * b * .55, z) for x in (-.55, -.3, 0, .3, .55)], .0032, thread if sport else plas, sides=6)
    for q in (-1, 1):
        real.sweep('Piping', real.curve([(q * w * .80, -.265, .372 + b * .35), (q * w * .84, -.15, .385 + b), (q * w * .84, .05, .36 + b), (q * w * .80, .17, .35 + b * .9)], 4), .0035, thread, sides=6); real.sweep('Piping', real.curve([(q * w * .84, lean(.43) - b * .95, .43), (q * w * .86, lean(.56) - b * 1.2, .57), (q * w * .82, lean(.71) - b * 1.12, .73), (q * w * .72, lean(.84) - b * .6, .85)], 4), .0035, thread, sides=6)
        real.box('Seat rail', (.035, .52, .035), (q * w * .72, 0, .035), steel, .004); real.box('Side shield', (.03, .42, .10), (q * w * .98, .02, .27), plas, .012)
        for yy in (-.17, .17): real.box('Seat leg', (.028, .05, .22), (q * w * .72, yy, .15), plas, .004)
    turned('Recline wheel', [(0, 0), (.035, 0), (.035, .014), (.028, .02), (0, .02)], plas, (w + .012, .17, .30), (1, 0, 0), 20)
    if belt: real.box('Buckle', (.022, .035, .09), (-w - .02, .12, .42), plas, .005, (-12, 0, 0)); real.box('Buckle button', (.018, .024, .008), (-w - .02, .111, .466), M('#c0141a', 0, .4), .002, (-12, 0, 0)); real.sweep('Buckle strap', [(-w - .02, .16, .22), (-w - .02, .13, .38)], .008, plas, sides=6)
    return _made('Seat', was, at_, turn)
def steering_wheel(at=(0, 0, 0), radius=.185, tilt=24, color='#1a1b1d', accent='#a9adb2', sport=False):
    """A steering wheel with a fat rim, spokes, airbag pad, buttons, paddles and stalks on its column. It faces +Y, to the driver."""
    was = _was(); at_ = at; hide, plas, met = _hide(color), M('#141517', 0, .5), M(accent, 1, .25); R = radius
    rim = [(math.cos(a) * R, 0, max(math.sin(a) * R, -R * (.86 if sport else 2))) for a in [math.tau * i / 64 for i in range(64)]]; real.sweep('Rim', rim, real.circle(.0155, steps=12, squash=.85), hide, closed=True, up=(0, 1, 0), smooth=60)
    for a in (-8, 188): real.loft('Spoke', [[(t * math.cos(math.radians(a)) + y * 0, -.010 + d - .022 * (1 - t / R), t * math.sin(math.radians(a)) + z) for d, z in ((0, -h), (.014, -h * .7), (.014, h * .7), (0, h), (-.008, h * .7), (-.008, -h * .7))] for t, h, y in ((R * .3, .034, 0), (R * .62, .024, 0), (R * .97, .017, 0))], plas, smooth=40)
    real.loft('Lower spoke', [[(x, -.012 + d - .02 * (1 - t / R), -t) for x, d in ((-h, 0), (-h * .7, .012), (h * .7, .012), (h, 0), (h * .7, -.008), (-h * .7, -.008))] for t, h in ((R * .3, .04), (R * .6, .024), (R * (.84 if sport else .97), .03))], met, smooth=40)
    real.blob('Airbag pad', (R * .92, .06, R * .72), (0, -.012, -.004), hide, 3.4, 28); turned('Emblem', [(0, 0), (.020, 0), (.020, .002), (.017, .004), (0, .004)], met, (0, .0165, 0), (0, 1, 0), 28)
    for q in (-1, 1):
        real.plate('Button pad', real.rect(.046, .034, .008, (q * R * .60, -.004)), .008, 'Y', (0, -.004, 0), plas, .002)
        for i in range(4): real.box('Button', (.016, .004, .010), (q * R * .60 + (-.010 if i % 2 else .010), .0055, (-.012 if i < 2 else .004)), M('#26282b', 0, .4), .0015)
        real.box('Paddle', (.040, .005, .062), (q * R * .60, -.036, .02), plas, .002, (0, q * 12, 0)); real.sweep('Stalk', [(q * .03, -.075, .01), (q * .13, -.068, .025), (q * .165, -.064, .03)], .0075, plas, sides=10)
    turned('Column', [(0, 0), (.044, 0), (.050, .05), (.052, .16), (.04, .36), (0, .36)], plas, (0, -.03, -.005), (0, -1, -.05), 24); return _tilt(was, at_, tilt)
def _tilt(was, at, tilt): o = _made('Steering wheel', was); o.matrix_world = Matrix.Translation(tuple(at)) @ Matrix.Rotation(math.radians(tilt), 4, 'X'); return o
def dashboard(at=(0, 0, 0), width=1.42, driver=1, color='#1b1c1f', trim='#8f9296', wood=None, screen=True, lit=1.0):
    """A dashboard: padded top, driver's hood with gauges, center screen, vents with blades, climate knobs, glove box, trim line. at is the middle of its front edge toward the seats, at the height of its top. It faces +Y."""
    was = _was(); hide, plas, met, dark = _hide(color), M('#151618', 0, .55), M(trim, 1, .28), M('#050607', .1, .12); w = width / 2; deco = M(wood, 0, .3, texture='Oak planks', repeat=.7) if wood else met; dx = driver * w * .52
    secs = []
    for i in range(25):
        x = -w + width * i / 24; c = max(0, 1 - ((x - dx) / .25) ** 2); up = .042 * c ** .5 if c else 0; e = (abs(x) / w) ** 6; f = -.055 * e
        secs.append([(x, y + (f if y > -.2 else 0), z) for y, z in ((-.62, .03), (-.30, .012 + up * .4), (-.12, .012 + up), (-.045, .004 + up), (-.030, -.014 + up), (-.045, -.032 + up * .7), (-.080, -.080), (-.052, -.125), (-.012, -.150), (-.010, -.185), (-.060, -.235), (-.09, -.36), (-.20, -.40), (-.62, -.38))])
    real.loft('Dash', secs, hide, smooth=38)
    # The trim runs the whole width and carries the vents.
    y0 = lambda x: -.055 * (abs(x) / w) ** 6
    real.sweep('Trim line', [(x, y0(x) - .008, -.168) for x in [-w * .97 + w * 1.94 * i / 24 for i in range(25)]], real.rect(.020, .010, .004), deco, up=(0, 0, 1))
    def vent(x, vw, h=.058):
        z, y = -.104, y0(x) - .052; real.plate('Vent box', real.rect(vw, h, .010, (x, z)), .03, 'Y', (0, y, 0), dark, .002); real.sweep('Vent frame', [(x + a, y + .032, z + b) for a, b in real.rect(vw, h, .010)], .004, met, closed=True, up=(0, 1, 0), sides=8)
        for i in range(4): real.box('Vent blade', (vw - .012, .012, .0035), (x, y + .032, z - h / 2 + h * (i + .7) / 4.4), plas, .001, (18, 0, 0))
        real.box('Vent tab', (.012, .012, .010), (x, y + .038, z), met, .002)
    for x in (-w * .88, w * .88, -.10, .10): vent(x, .14 if abs(x) > .2 else .15)
    # Gauges under the hood, or a wide screen in the middle.
    y = y0(dx) - .060; real.plate('Cluster', real.rect(.34, .105, .02, (dx, -.040)), .014, 'Y', (0, y, 0), dark, .003); ink, need = M('#dfe8f0', 0, .4, .9 * lit), M('#ff3a24', 0, .4, 1.2 * lit)
    for q in (-1, 1):
        cx, cz, r = dx + q * .095, -.040, .046; turned('Gauge ring', [(r - .004, 0), (r, 0), (r, .008), (r - .003, .009), (r - .004, 0)], met, (cx, y + .014, cz), (0, 1, 0), 36); P, F = [], []
        for i in range(19): a = math.radians(225 - 270 * i / 18); k = r * (.70 if i % 3 == 0 else .80); t = .0011; n = len(P); c, sn = math.cos(a), math.sin(a); P += [(cx - (c * a_ - sn * b_), y + .0148 + e_, cz + sn * a_ + c * b_) for e_ in (0, .0012) for a_, b_ in ((k, -t), (r * .9, -t), (r * .9, t), (k, t))]; F += [(n, n + 1, n + 2, n + 3), (n + 7, n + 6, n + 5, n + 4), (n, n + 4, n + 5, n + 1), (n + 1, n + 5, n + 6, n + 2), (n + 2, n + 6, n + 7, n + 3), (n + 3, n + 7, n + 4, n)]
        _mesh('Gauge marks', P, [f[::-1] for f in F], ink); real.sweep('Needle', [(cx, y + .018, cz), (cx + q * r * .55, y + .018, cz + r * .5)], .0013, need, sides=6); turned('Needle hub', [(0, 0), (.007, 0), (.006, .004), (0, .005)], plas, (cx, y + .015, cz), (0, 1, 0), 16)
    real.plate('Trip screen', real.rect(.058, .07, .004, (dx, -.040)), .002, 'Y', (0, y + .013, 0), M('#2c5f86', 0, .3, .7 * lit), .0005)
    if screen:
        real.plate('Screen', real.rect(.29, .165, .012, (0, .060)), .012, 'Y', (0, -.045, 0), dark, .003); real.box('Screen foot', (.10, .05, .05), (0, -.06, -.01), plas, .006); f = -.0325
        for a, b, ww, hh, c, g in ((-.085, .066, .10, .125, '#1d4a63', .5), (.052, .102, .155, .052, '#24506b', .5), (.014, .040, .078, .056, '#5a2d56', .5), (.096, .040, .070, .056, '#2f5c48', .5)): real.plate('Screen tile', real.rect(ww, hh, .006, (a, b)), .0012, 'Y', (0, f, 0), M(c, 0, .3, g * lit), .0003)
        real.sweep('Map road', [(-.12, f + .002, .015), (-.10, f + .002, .05), (-.07, f + .002, .07), (-.055, f + .002, .12)], .0018, ink, sides=6); real.sweep('Map way', [(-.13, f + .002, .09), (-.10, f + .002, .05), (-.045, f + .002, .035)], .0012, need, sides=6)
    real.plate('Climate panel', real.rect(.30, .052, .01, (0, -.222)), .012, 'Y', (0, -.056, 0), dark, .002)
    for x in (-.112, .112): turned('Knob', [(0, 0), (.021, 0), (.021, .014), (.018, .018), (0, .018)], plas, (x, -.045, -.222), (0, 1, 0), 28); turned('Knob ring', [(.0195, 0), (.023, 0), (.023, .005), (.0195, .005), (.0195, 0)], met, (x, -.045, -.222), (0, 1, 0), 28)
    for i in range(6): real.box('Climate key', (.022, .005, .016), (-.0625 + i * .025, -.042, -.222), plas, .002)
    gx = -driver * w * .52; real.plate('Glove box', real.rect(w * .74, .13, .016, (gx, -.285)), .014, 'Y', (0, -.078, 0), hide, .004); real.box('Glove latch', (.07, .010, .016), (gx, -.062, -.245), met, .003); return _made('Dashboard', was, at)
def cabin(at=(0, 0, .30), length=2.3, width=1.5, height=1.1, rows=2, color='#2b2c2f', stitch='#8d8f92', trim='#8f9296', wood=None, driver=1, sport=False, lit=1.0, carpet='#1c1d1f'):
    """A whole vehicle interior: carpet floor with tunnel, dashboard, steering wheel, pedals, front seats, console with shifter and cup holders, rear bench, belts and mirror. at is the middle of the floor at the firewall, which is its front end; it reaches `length` toward +Y. driver=1 sits at +X."""
    was = _was(); w = width / 2; plas, met, rug = M('#151618', 0, .55), M(trim, 1, .28), _rug(carpet); hide = _hide(color); low = min(1, height / 1.21); height = max(height, 1.21); dz = .68; sx = driver * w * .52
    real.loft('Floor', [[(-w, y, .0), (-w, y, .03), (-.17, y, .03), (-.11, y, .15 + r), (.11, y, .15 + r), (.17, y, .03), (w, y, .03), (w, y, 0)] for y, r in ((0, .12), (.35, .05), (length * .7, .02), (length, .02))], rug, smooth=25)
    dashboard((0, .52, dz), width * .98, driver, trim=trim, wood=wood, lit=lit); steering_wheel((sx, .70, dz - .035), .185, 24, accent=trim, sport=sport)
    real.plate('Firewall', [(-w, .02), (w, .02), (w, dz), (-w, dz)], .02, 'Y', (0, .02, 0), plas, .002)
    for i, (x, pw) in enumerate(((.10, .045), (-.02, .075))): real.box('Pedal', (pw, .012, .11 if i == 0 else .06), (sx - driver * x, .25, .16), met, .004, (-28, 0, 0)); real.sweep('Pedal arm', [(sx - driver * x, .235, .17), (sx - driver * x, .16, .34), (sx - driver * x, .10, .42)], .009, plas, sides=8); [real.box('Pedal rib', (pw * .8, .005, .004), (sx - driver * x, .258 + k * .009, .16 - k * .017), plas, .001, (-28, 0, 0)) for k in (-1, 0, 1)]
    a = seat((w * .52, 1.13, .03), 0, color, stitch, sport); copy(a, (-w * .52, 1.13, .03))
    # Console between the seats.
    real.loft('Console', [[(-k, y, .05), (-k, y, z - .012), (-k + .012, y, z), (k - .012, y, z), (k, y, z - .012), (k, y, .05)] for y, z, k in ((.44, .36, .115), (.60, .32, .11), (.95, .30, .10), (1.0, .36, .10), (1.40, .37, .10), (1.44, .33, .095))], plas, smooth=25)
    real.box('Armrest', (.185, .40, .045), (0, 1.20, .388), hide, .016); real.plate('Console trim', real.rect(.165, .40, .03, (0, .77)), .006, 'Z', (0, 0, .312), M(wood, 0, .3, texture='Oak planks', repeat=.7) if wood else M('#0c0d0e', .2, .15), .002); real.lathe('Shift boot', [(.045, 0), (.034, .02), (.022, .05), (.012, .075), (0, .075)], hide, (0, .72, .314), steps=20); real.sweep('Shift rod', [(0, .72, .36), (0, .725, .425)], .006, met, sides=10); real.blob('Shift knob', (.042, .056, .062), (0, .727, .445), hide, 3, 20)
    for x in (-.038, .038): real.lathe('Cup holder', [(.036, .003), (.040, .003), (.040, .010), (.035, .010), (.035, -.0), (.036, .003)], met, (x, .90, .308), steps=28); real.lathe('Cup base', [(0, .0), (.035, .0), (.035, .004), (0, .004)], plas, (x, .90, .312), steps=24)
    # Belts from the pillar to the seat.
    for q in (-1, 1):
        x = q * w * .93; real.box('Belt guide', (.02, .05, .07), (x, 1.42, height * .80), plas, .005); real.sweep('Belt', [(x - q * .012, 1.42, height * .80 - .02), (x - q * .014, 1.40, .42), (x - q * .02, 1.36, .10)], real.rect(.044, .002, .0005), M('#1b1c1e', 0, .85), up=(1, 0, 0))
    if rows > 1:
        y = min(length - .38, 2.05); bw = w * 1.72
        def b(y_, z, k, th): return [(-bw / 2 * k, y_, z - th), (-bw / 2 * k, y_, z - .02), (-bw / 2 * k * .96, y_, z), (-bw * .16, y_, z - .012), (0, y_, z + .004), (bw * .16, y_, z - .012), (bw / 2 * k * .96, y_, z), (bw / 2 * k, y_, z - .02), (bw / 2 * k, y_, z - th)]
        real.loft('Rear cushion', [b(y - .28, .34, .95, .06), b(y - .25, .385, 1, .13), b(y - .05, .38, 1, .13), b(y + .20, .36, .98, .13)], hide, smooth=50)
        def r(z, k, th): yy = y + .15 + (z - .34) * .34; return [(-bw / 2 * k, yy + th, z), (-bw / 2 * k, yy + .02, z), (-bw / 2 * k * .96, yy, z), (-bw * .16, yy + .012, z), (0, yy - .004, z), (bw * .16, yy + .012, z), (bw / 2 * k * .96, yy, z), (bw / 2 * k, yy + .02, z), (bw / 2 * k, yy + th, z)]
        top = min(.90, height * .80); real.loft('Rear backrest', [r(.36, .97, .10), r(.5, 1, .11), r(top - .12, 1, .10), r(top - .02, .97, .07), r(top, .94, .03)], hide, smooth=50)
        real.box('Bench base', (bw * .94, .42, .28), (0, y - .02, .16), plas, .01)
        for x in (-bw * .32, 0, bw * .32):
            if height > .98: real.blob('Rear headrest', (.23, .085, .13), (x, y + .17 + (top - .34) * .34, top + .055), hide, 3.2, 20)
        for x in (-bw * .17, bw * .17): real.sweep('Rear seam', [(x, y - .24, .378), (x, y, .372), (x, y + .13, .366)], .003, M(stitch, 0, .6), sides=6); real.sweep('Rear seam', [(x, y + .15 + (z - .34) * .34 + .008, z) for z in (.40, .55, top - .03)], .003, M(stitch, 0, .6), sides=6)
    return _made('Cabin', was, at, 0, (1, 1, low))

# ---------------------------------------------------------------- Whole vehicles
# length, width, height, clearance, wheelbase, front overhang, tire radius, tire width, hood front, hood back, belt, then distances from the nose: windshield foot, windshield top, roof end, rear glass foot; then trunk height, tail height, roof width
_CARS = {
    'sedan':  (4.80, 1.86, 1.44, .16, 2.86, .86, .345, .235, .74, .97, .99, 1.42, 2.20, 3.28, 4.12, 1.10, 1.07, 1.18),
    'coupe':  (4.62, 1.90, 1.33, .13, 2.74, .86, .350, .255, .72, .92, .95, 1.50, 2.26, 2.95, 4.08, 1.04, 1.03, 1.12),
    'sports': (4.52, 1.96, 1.21, .11, 2.65, .98, .350, .285, .60, .82, .87, 1.36, 2.18, 2.70, 3.92, .97, .96, 1.10),
    'hatch':  (4.25, 1.80, 1.47, .15, 2.63, .83, .325, .215, .78, .99, 1.01, 1.28, 1.98, 3.72, 4.10, 1.08, 1.02, 1.18),
    'suv':    (4.86, 1.98, 1.76, .22, 2.92, .89, .385, .265, .96, 1.12, 1.16, 1.34, 2.04, 4.24, 4.66, 1.22, 1.14, 1.34),
    'offroad':(4.55, 1.96, 1.90, .28, 2.80, .80, .420, .290, 1.10, 1.20, 1.24, 1.42, 1.78, 4.30, 4.48, 1.30, 1.24, 1.42),
    'pickup': (5.80, 2.02, 1.92, .27, 3.62, .96, .410, .280, 1.10, 1.24, 1.29, 1.58, 2.34, 3.70, 3.92, 1.30, 1.30, 1.38),
    'van':    (5.30, 2.00, 2.10, .18, 3.20, .92, .350, .235, .96, 1.16, 1.18, 1.05, 1.95, 4.98, 5.16, 1.25, 1.15, 1.62)}
def car(at=(0, 0), turn=0, style='sedan', color='#8f1518', rim='#a9adb3', inside='#2b2c2f', stitch=None, black_roof=False, lights=True, name=None):
    """A whole finished car with an interior. style: sedan, coupe, sports, hatch, suv, offroad, pickup, van. It gives the parts back as a dict: body, wheels (front right, front left, rear right, rear left as seen from the driver), so the car op can drive it."""
    if style not in _CARS: raise ValueError('style is one of ' + ', '.join(_CARS))
    L, W, H, CL, WB, FO, R, TW, HF, HR, BE, WF, WT, RR, RB, DK, TL, RW = _CARS[style]; was = _was(); w = W / 2; Y = lambda d: d - L / 2; box = style in ('offroad',); sport = style in ('sports', 'coupe'); lit = 1.0 if lights else .15; tough = style in ('offroad', 'suv', 'pickup')
    paint = M(color, .35, .16); trim, gloss, rub, chrome, dark = M('#17181a', .1, .5), M('#0b0c0d', .3, .10), M('#0e0f10', 0, .7), M('#cfd3d6', 1, .12), M('#0d0e0f', .1, .8); glass = M('#1a2126', .1, .02, 0, .52)
    yf, yr = Y(FO), Y(FO + WB); mid = (RR + WT) / 2; nose = .4 if box else 1.0; bed = style == 'pickup'
    # Guide lines from the sill to the roof. Every column of points is one place along the car, from the middle of the nose around the side to the middle of the tail.
    D = [0, 0, .14 * nose + .03, .42, FO, max(WF - .02, FO + .12), (WF + WT) / 2, WT, mid, RR, (RR + RB) / 2, min(RB + .03, L - .42), min((RB + L) / 2 + .03, L - .27), L - .13, L, L]; Dt = list(D); D[9] = min(RR, L - .85); D[10] = min(D[10], L - .62); D[8] = (WT + D[9]) / 2
    Du = Dt[:11] + [RB + .03, (RB + L) / 2 + .03 if L - RB > .3 else RB + .06]; end_ = lambda d, k: max(d, Du[12] + k * .018)
    def low(z, x, front, back, wide=1.0):
        fx = [0, .52, .90 if not box else .95, .985, 1, 1, 1, 1, 1, 1, 1, 1, .995, .93, .52, 0]; return [(w * x * k, Y(d + (front if i < 2 else front * .7 if i == 2 else 0) + (.03 * nose if i == 1 else 0) - (back if i > 13 else back * .7 if i == 13 else 0) - (.03 if i == 14 else 0)), z(i) if callable(z) else z) for i, (d, k) in enumerate(zip(D, fx))]
    up = lambda a, b, c: (lambda i: a + (b - a) * min(1, max(0, (i - 1) / 4)) if i < 6 else b + (c - b) * max(0, (i - 9) / 5))
    l0 = low(CL + .02, .925, .10, .10); l1 = low(CL + (.10 if not tough else .14), .985, .02, .03); l2 = low(up((CL + HF) * .52, (CL + BE) * .52, (CL + TL) * .52), .985, 0, 0); l3 = low(up(HF - .10, BE - .15, TL - .13), .998, .02, .02); l4 = low(up(HF, BE, TL), .955 if not box else .975, .05 * nose + .02, .035)
    xs = [0, .50, .80, .84, .84, .84, (.84 + RW / W) / 2, RW / W, RW / W + .02, RW / W, (.80 + RW / W) / 2, .80, .80, .78, .50, 0]; hz = lambda d: HF + .03 + (HR - HF - .02) * min(1, d / WF) ** .7; rise = [0, 0, 0, 0, 0, 0, (H - .055 + HR) / 2 + .02, H - .055, H - .035, H - .06, (H - .06 + DK) / 2 + .015, DK, (DK + TL) / 2 + .005, TL + .012, TL + .01, TL + .01]
    dd = [.10 * nose + .03, .11 * nose + .03, .19 * nose + .03, .45] + Du[4:13] + [end_(L - .16, 1), end_(L - .09, 2), end_(L - .085, 2.3)]; l5 = [(w * k, Y(d), rise[i] if i > 5 else hz(d)) for i, (k, d) in enumerate(zip(xs, dd))]
    de = [.20, .22, .30, .52, D[4], WF - .05, (WF + WT) / 2 - .10, WT - .10, mid, RR + .05, (RR + RB) / 2 + .05, RB + .05, Du[12] + .01, end_(L - .20, 1), end_(L - .16, 2), end_(L - .15, 2.3)]
    top = [hz(d) + .035 for d in de[:6]] + [(H - .01 + HR) / 2 + .03, H - .012, H, H - .02, (H - .02 + DK) / 2 + .02, DK + .015, (DK + TL) / 2 + .02, TL + .025, TL + .02, TL + .02]; l6 = [(0, Y(d), z) for d, z in zip(de, top)]
    fl = .055 if style == 'sports' else .035 if not box else .0
    def swell(p):
        if fl and abs(p[0]) > w * .6 and p[2] < BE + .02:
            for y in (yf, yr): k = math.exp(-((p[1] - y) / (R * 1.35)) ** 2) * max(0, min(1, (p[2] - CL) / .25)) * fl * (1.25 if y == yr else 1); p[0] += k if p[0] > 0 else -k
            if not tough: q = (p[2] - (CL + BE) * .47) / .14; p[0] -= (1 if p[0] > 0 else -1) * .020 * math.exp(-q * q) * max(0, 1 - ((p[1] - (yf + yr) / 2) / (WB * .42)) ** 4)       # the hollow along the doors
        return p
    body = real.body('Body', [l0, l1, l2, l3, l4, l5, l6], paint, 7, 6, (3, 4) if not box else (1, 3, 4, 5), swell, .02, 32)
    # Inside, the shell is lined, so no paint shows from the seats.
    body.data.materials.append(M('#1d1e20', 0, .85))
    half = len(body.data.vertices) // 2           # the outer skin's corners come first
    for p in body.data.polygons:
        if min(p.vertices) >= half: p.material_index = 1
    s = real.on(body); f, b = '-Y', '+Y'; SIDE = (('+X', 1), ('-X', -1))
    mir = lambda l: list(l) + [(-x, y) for x, y in reversed(l) if abs(x) > 1e-6]
    # Glass first: windshield, rear window, side windows.
    c0, c1 = .84 * w, RW / 2; WS = mir([(0, Y(WF + .03)), (c0 * .55, Y(WF + .05)), (c0 - .05, Y(WF + .12)), (c1 - .045, Y(WT - .06)), (0, Y(WT - .12))]); s.split(body, WS, '+Z', 'Windshield', .004, .006, glass, .005); s.trim(WS, '+Z', .009, rub, 'Windshield seal', True, flat=.5)
    if RB - RR > .3 and not bed: RG = mir([(0, Y(RR + .10)), (c1 - .06, Y(RR + .07)), (w * .74, Y(RB - .05)), (0, Y(RB - .01))]); s.split(body, RG, '+Z', 'Rear window', .004, .006, glass, .005); s.trim(RG, '+Z', .009, rub, 'Rear seal', True, flat=.5)
    else: zt = H - .14; RG = mir([(0, DK + .10 if not bed else BE + .08), (w * .68, DK + .11 if not bed else BE + .08), (c1 * .92, zt - .02), (0, zt)]); s.split(body, RG, b, 'Rear window', .004, .006, glass, .005); s.trim(RG, b, .009, rub, 'Rear seal', True, flat=.5)
    two = style in ('coupe', 'sports'); pb = WF + (1.38 if two else 1.26) + (.12 if style == 'van' else 0); zb, zt = BE + .035, H - (.125 if H > 1.3 else .115); a0 = WF + (.42 if not box else .22); a1 = WT + (.10 if not box else .06)
    def win(p): return [(Y(d), z) for d, z in p]
    wins = [('Front window', win([(a0, zb), (pb, zb + .005), (pb, zt), (a1 + .10, zt - .005), (a1 - .04, zt - .05)]))]
    if two: wins.append(('Quarter window', win([(pb + .06, zb + .01), (RR + .52, zb + .035), (RR + .06, zt - .045), (pb + .06, zt - .005)])))
    else:
        pc = min(pb + .06 + (.98 if style != 'pickup' else .86), RR - .02 if style in ('sedan', 'pickup') else 9); wins.append(('Rear door window', win([(pb + .06, zb + .005), (pc, zb + .02), (min(pc, RR + .02), zt - .02), (pb + .06, zt)])))
        if style == 'sedan': wins.append(('Quarter window', win([(pc + .05, zb + .03), (RR + .40, zb + .045), (RR + .05, zt - .06), (pc + .05, zt - .03)])))
        elif style not in ('pickup',): wins.append(('Rear side window', win([(pc + .06, zb + .02), (RB - .14, zb + .05), (RR - .04, zt - .05), (pc + .06, zt - .02)])))
    for k, q in SIDE:
        for n, o in wins:
            if max(p[0] for p in o) - min(p[0] for p in o) > .12: s.split(body, o, k, n, .004, .005, glass, .005); s.trim(o, k, .008, rub if tough else gloss, 'Window seal', True, flat=.5)
        lo, hi = wins[0][1][0][0] - .06, max(p[0] for p in wins[-1][1]) + .02; s.trim([(lo, zb - .018), (hi, max(p[1] for p in wins[-1][1][:2]) - .018)], k, .007, chrome if style in ('sedan', 'suv') else gloss, 'Belt trim', flat=.6)
    # Nose: lamps, grille, bumper openings.
    hw = w * .985; lz = HF - (.075 if not tough else .13); lh = {'sports': .085, 'coupe': .095, 'sedan': .105, 'hatch': .125, 'suv': .13, 'van': .16}.get(style, .19); gw = {'sports': .0, 'sedan': .44, 'coupe': .46, 'suv': .50, 'pickup': .56, 'offroad': .50, 'van': .42, 'hatch': .40}[style]
    for q in (1, -1):
        if box: o = real.circle(.105, (q * w * .74, HF - .20), 32); headlight(s, body, o, f, 'round', .12, lit)
        elif style == 'pickup': headlight(s, body, [(q * x, z) for x, z in ((w * .62, lz - .15), (w * .90, lz - .13), (w * .90, lz + .07), (w * .62, lz + .07))], f, 'truck', .14, lit)
        else: headlight(s, body, [(q * x, z) for x, z in ((w * .50, lz - lh * .50), (w * .72, lz - lh * .62), (w * .90, lz - lh * .45), (w * .925, lz + lh * .42), (w * .80, lz + lh * .40), (w * .54, lz + lh * .10))], f, 'led' if not style == 'hatch' else 'projector', .12, lit)
    gz = HF - .10; low0 = CL + .15
    if gw and box:
        for i in range(-3, 4): grille(s, body, real.rect(.062, .26, .03, (i * .105, HF - .20)), f, 'open', .05, paint)
    elif gw: gh = {'sedan': .20, 'coupe': .15, 'suv': .27, 'pickup': .30, 'van': .16, 'hatch': .12}[style]; o = mir([(0, gz - gh), (gw * .72, gz - gh), (gw, gz - gh * .30), (gw * .96, gz + .02), (0, gz + .025)]); grille(s, body, o, f, 'honeycomb' if style in ('coupe', 'hatch') else 'bars' if style != 'suv' else 'mesh', .07, chrome if style in ('sedan', 'pickup') else gloss, gloss); c = s.at(0, gz - gh * .42, f); turned('Badge', [(0, 0), (.050, 0), (.050, .008), (.044, .012), (.040, .009), (0, .009)], chrome, c + V((0, .012, 0)), (0, -1, 0), 40); turned('Badge middle', [(0, 0), (.036, 0), (.030, .005), (0, .006)], gloss, c + V((0, .003, 0)), (0, -1, 0), 32)
    else: s.panel(real.circle(.036, (0, HF - .035), 28), f, .004, .003, chrome, 'Badge', .001)
    top = (gz - gh - .055) if gw and not box else HF - (.17 if not box else .42); bot = CL + (.075 if not box else .10)
    if top - bot > .06: o = mir([(0, bot), (w * .50, bot), (w * .60, bot + (top - bot) * .5), (w * .52, top), (0, top)]); grille(s, body, o, f, 'mesh' if not tough else 'bars', .08, trim)
    for q in (1, -1):
        if not box: o = [(q * x, z) for x, z in ((w * .68, bot + .01), (w * .86, bot + .03), (w * .88, min(lz - lh * .5 - .07, top + .02)), (w * .74, top - .02))]; grille(s, body, o, f, 'upright' if sport else 'open', .07, trim); c = s.at(q * w * .78, (bot + top) / 2, f) + V((0, .03, 0)); turned('Fog lamp', [(0, -.01), (.030, -.01), (.036, 0), (.036, .008), (.030, .010), (0, .013)], M('#dfe8ee', .3, .06, .25 * lit), c, (0, -1, 0), 28); turned('Fog ring', [(.035, -.004), (.042, -.004), (.042, .010), (.035, .012), (.035, -.004)], chrome, c, (0, -1, 0), 28)
    lip = [s.at(x, CL + .035, f) for x in [w * .72 * (i / 12 - 1) for i in range(25)]]; real.sweep('Front lip', [p + V((0, -.004, -.012)) for p in lip], [(-.030, -.010), (.030, -.012), (.034, .0), (.02, .010), (-.030, .008)], trim if not sport else gloss, up=(0, 0, 1))
    # Tail: lamps, plate, bumper, exhaust.
    tz = TL - (.10 if not tough else .14)
    for q in (1, -1):
        if style in ('suv', 'hatch', 'van', 'pickup', 'offroad'): o = [(q * x, z) for x, z in ((w * .72, tz - .20), (w * .90, tz - .20), (w * .915, tz + .06), (w * .70, tz + .06))]
        else: o = [(q * x, z) for x, z in ((w * .34, tz - .012), (w * .70, tz - .052), (w * .90, tz - .055), (w * .915, tz + .035), (w * .70, tz + .038), (w * .36, tz + .028))]
        taillight(s, body, o, b, .07, lit)
    pz = (CL + TL) * .50 + (.06 if tough else 0); s.panel(real.rect(.56, .17, .02, (0, pz)), b, -.004, .012, trim, 'Plate recess', .003); s.panel(real.rect(.50, .115, .012, (0, pz)), b, .012, .004, M('#e4e6e3', 0, .35), 'Plate', .002); s.letters('REAL 01', (0, pz), b, .062, M('#1c2a44', 0, .5), .014); s.bolts([(x, pz + .038) for x in (-.18, .18)], b, .010, chrome, 'round', 'Plate bolts'); s.panel(real.circle(.036, (0, TL - .055), 28), b, .005, .003, chrome, 'Badge', .001)
    o = mir([(0, CL + .055), (w * .70, CL + .055), (w * .76, CL + .15), (w * .60, CL + .19), (0, CL + .19)]); s.panel(o, b, .006, .004, trim, 'Diffuser', .003); [s.trim([(x * w * .16, CL + .06), (x * w * .16, CL + .18)], b, .008, trim, 'Diffuser fin', lift=.018) for x in range(-3, 4)] if sport else None; s.seam([(-w * .90, CL + .30), (0, CL + .295), (w * .90, CL + .30)], b, .005, rub, 'Bumper seam')
    for q in ((1, -1) if not tough else (1,)): c = s.at(q * w * .60, CL + .105, b); turned('Exhaust tip', [(.034, -.14), (.040, -.14), (.042, .030), (.038, .036), (.035, .030), (.034, -.14)], chrome, c, (0, 1, .02), 32); turned('Exhaust inside', [(0, -.10), (.034, -.10), (.034, -.09), (0, -.09)], dark, c, (0, 1, .02), 24)
    # Hood, trunk or bed, doors: every one is its own part with a real gap.
    HO = mir([(0, Y(.235)), (w * .55, Y(.25)), (w * .76, Y(.36)), (w * .80, Y(WF - .16)), (w * .50, Y(WF - .045)), (0, Y(WF - .06))]); s.split(body, HO, '+Z', 'Hood', .005, .016, paint)
    for q in (1, -1): s.trim([(q * w * .30, Y(.34)), (q * w * .42, Y(WF - .20))], '+Z', .013, paint, 'Hood crease', lift=-.004, flat=.45); s.trim([(q * .02 - .20, Y(WF - .01 + .05)), (q * .02 + .28, Y(WF + .13))] if q > 0 else [(-.62, Y(WF + .05)), (-.10, Y(WF + .10))], '+Z', .007, rub, 'Wiper', lift=.012)
    if bed:
        o = real.rect(W * .74, L - RB - .24, .03, (0, Y((RB + L) / 2 + .02))); y0, y1 = Y(RB + .14), Y(L - .10); s.split(body, o, '+Z', 'Bed cut', .002, .01, dark); bpy.data.objects.remove(bpy.data.objects['Bed cut']); s.trim(o, '+Z', .016, trim, 'Bed rail', True, flat=.6); z0 = CL + .42; line = M('#1b1c1e', 0, .8); xx = W * .37
        real.box('Bed floor', (xx * 2 + .02, y1 - y0 + .02, .02), (0, (y0 + y1) / 2, z0), line, .003); [real.box('Bed rib', (.05, y1 - y0 - .04, .018), (x * .16, (y0 + y1) / 2, z0 + .016), line, .006) for x in range(-4, 5)]; [real.box('Bed side', (.02, y1 - y0 + .02, DK - z0), (q * xx, (y0 + y1) / 2, (DK + z0) / 2), line, .003) for q in (1, -1)]; [real.box('Bed end', (xx * 2, .02, DK - z0), (0, y, (DK + z0) / 2), line, .003) for y in (y0, y1)]
        s.seam([(-w * .70, CL + .34), (-w * .70, TL - .02), (w * .70, TL - .02), (w * .70, CL + .34)], b, .007, rub, 'Tailgate gap')
    elif L - RB > .3: o = mir([(0, Y(RB + .06)), (w * .74, Y(RB + .05)), (w * .76, Y(L - .19)), (0, Y(L - .115))]); s.split(body, o, '+Z', 'Trunk lid', .005, .016, paint)
    else: s.seam([(-w * .68, CL + .30), (-w * .68, TL + .02), (-w * .64, DK + .02)], b, .006, rub, 'Hatch gap'); s.seam([(w * .68, CL + .30), (w * .68, TL + .02), (w * .64, DK + .02)], b, .006, rub, 'Hatch gap')
    if style in ('sports', 'coupe'): z = [s.at(x, Y(L - .17), '+Z') for x in [w * .74 * (i / 10 - 1) for i in range(21)]]; real.sweep('Spoiler', [p + V((0, .02, .012)) for p in z], [(-.055, -.014), (.045, .016), (.050, .024), (-.04, .004)], gloss, up=(0, 0, 1))
    ar = R + (.055 if not tough else .075); d0 = max(FO + ar + .05, WF - .06 if style != 'van' else 0); end = FO + WB; doors = [(d0, pb + .03)] + ([] if two else [(pb + .03, end - .02)]); zlo = CL + (.12 if not tough else .16)
    for k, q in SIDE:
        for i, (a, e) in enumerate(doors):
            o = [(Y(a), zlo), (Y(e - (0 if i == 0 else ar * .86 + .06)), zlo), (Y(e - (0 if i == 0 else ar * .62 + .04)), zlo + .20), (Y(e), min(BE - .10, R + ar + .12)), (Y(e), BE + .012), (Y(a), BE + .004)]
            if i == 0: o = [(Y(a), zlo), (Y(e), zlo), (Y(e), BE + .012), (Y(a), BE + .004)]
            s.split(body, o, k, 'Door', .0045, .016, paint); hy, hz_ = Y(e - .17), BE - .085; s.panel(real.rect(.20, .052, .024, (hy, hz_)), k, .002, .002, gloss, 'Handle cup'); p = [s.at(hy + d, hz_, k, l) for d, l in ((-.095, .006), (-.075, .030), (.075, .030), (.095, .006))]; real.sweep('Handle', real.curve(p, 5), real.circle(.012, steps=12, squash=.7), paint if not tough else trim)
        s.seam([(Y(pb + .03), BE + .02), (Y(pb + .03), zt + .01)], k, .008, rub, 'Pillar gap'); s.panel([(Y(FO + ar * 1.0 + .015), CL + .02), (Y(FO + WB - ar - .015), CL + .02), (Y(FO + WB - ar - .025), CL + .085), (Y(FO + ar + .025), CL + .085)], k, .010, .004, trim, 'Side skirt', .003)
        # Mirror: arm, shell, glass, turn signal.
        c = s.at(Y(a0 - .03), BE + .045, k); m = c + V((q * .155, -.01, .045)); real.loft('Mirror arm', [[tuple(p + V((0, y, z))) for y, z in ((-.03, -.010), (.03, -.010), (.03, .010), (-.03, .010))] for p in (c - V((q * .01, 0, 0)), c + V((q * .06, -.003, .005)), m + V((-q * .04, 0, -.045)))], gloss); real.blob('Mirror shell', (.21, .11, .135), m, paint, 3.2, 30); real.blob('Mirror base', (.20, .105, .05), m + V((0, .004, -.046)), gloss, 3.4, 24); real.plate('Mirror glass', real.rect(.165, .098, .03, (m.x, m.z + .003)), .005, 'Y', (0, m.y + .049, 0), M('#b9c5cd', 1, .03), .001); real.sweep('Mirror signal', [m + V((q * (.02 + .016 * i), -.054 + .0016 * i * i, .0)) for i in range(5)], .004, M('#e8871e', 0, .2, .3 * lit), sides=8)
    if black_roof: s.panel(mir([(0, Y(WT - .06)), (c1 - .05, Y(WT - .01)), (c1 - .05, Y(RR - .01)), (0, Y(RR + .05))]), '+Z', .002, .002, gloss, 'Black roof')
    if style in ('suv', 'offroad', 'van'):
        for q in (1, -1): p = [s.at(q * (c1 - .10), Y(WT + .22 + (RR - WT - .40) * i / 8), '+Z') for i in range(9)]; real.sweep('Roof rail', [p[0]] + [a + V((0, 0, .045)) for a in p[1:-1]] + [p[-1]], .013, chrome if style == 'suv' else trim, sides=12)
    fin = s.at(0, Y(RR - .10), '+Z'); real.loft('Fin antenna', [[(x * k, fin.y + y0 * 1.0, fin.z - .004 + z) for x, y0 in ((-.022, -.06 + z), (0, -.075 + z * 1.6), (.022, -.06 + z), (.020, .05), (-.020, .05))] for z, k in ((0, 1), (.03, .55), (.055, .16))], paint)
    # Arches, wheels, floor, cabin.
    for y in (yf, yr):
        for k, q in SIDE: arch(body, (q * (w - .10), y, R), ar, q, .36, .016 if tough else .008, None, trim if tough else paint, CL)
    wl = wheel((w - TW / 2 - .005 + (.018 if fl else 0), yf, R), R, TW, 0, rim, style='offroad' if box or style == 'pickup' else 'sport'); x = wl.location.x; ws = [wl, copy(wl, (-x, yf, R), 180), copy(wl, (x, yr, R)), copy(wl, (-x, yr, R), 180)]
    real.box('Floor pan', (W * .80, L * .88, .03), (0, 0, CL + .05), dark, .006); real.sweep('Exhaust pipe', [(w * .30, yf + .5, CL + .02), (w * .30, yr - .5, CL + .02), (w * .60 if not tough else w * .6, yr + .35, CL + .06), (w * .60, Y(L - .16), CL + .10)], .028, M('#77797c', 1, .4), sides=14)
    for y in (yf, yr): real.sweep('Axle', [(-x + .10, y, R), (x - .10, y, R)], .032, trim, sides=14)
    fz = CL + .075; rows = 1 if two and style == 'sports' else 2; cabin((0, Y(WF + .12), fz), (RR if not bed else RR - .05) - WF + (.28 if style == 'sedan' else .05 if bed else 0), W * .80, H - fz - .03, rows, inside, stitch or '#8d8f92', sport=sport, lit=lit)
    # Door cards and the headliner close the view in.
    card, cloth_ = _hide(inside), M('#6f7174', 0, .9)
    for k, q in SIDE:
        for i, (a, e) in enumerate(doors):
            a = max(a, WF + .2); e = e if i == 0 else min(e, end - ar * .98); n = 7; P = []
            for t in (.055, .070): P += [s.at(Y(a + .05 + (e - a - .10) * j / n), z, k) - V((q * t, 0, 0)) for z in (fz + .18, BE - .30, BE - .02) for j in range(n + 1)]
            m = 3 * (n + 1); F = [(j + r * (n + 1), j + 1 + r * (n + 1), j + 1 + (r + 1) * (n + 1), j + (r + 1) * (n + 1)) for r in (0, 1) for j in range(n)]; E_ = [j for j in range(n + 1)] + [2 * n + 1, 3 * n + 2] + [2 * (n + 1) + j for j in range(n - 1, -1, -1)] + [n + 1]; F = F + [tuple(v + m for v in t[::-1]) for t in F] + [(E_[(j + 1) % len(E_)], E_[j], E_[j] + m, E_[(j + 1) % len(E_)] + m) for j in range(len(E_))]
            _mesh('Door card', P, F if q > 0 else [t[::-1] for t in F], card); c = s.at(Y((a + e) / 2 + .04), BE - .24, k) - V((q * .10, 0, 0)); real.box('Door armrest', (.075, .40, .045), c, card, .014); real.sweep('Door pull', [c + V((-q * .02, -.14, .02)), c + V((-q * .03, -.12, .05)), c + V((-q * .03, .02, .05)), c + V((-q * .02, .04, .02))], .009, chrome, sides=10); turned('Speaker', [(0, 0), (.075, 0), (.075, .006), (.066, .010), (0, .007)], trim, s.at(Y(a + .22), fz + .30, k) - V((q * .066, 0, 0)), (-q, 0, 0), 32)
    real.box('Inside mirror', (.20, .025, .06), (0, Y(WT - .04), H - .13), rub, .010); real.sweep('Mirror stem', [(0, Y(WT - .04), H - .11), (0, Y(WT - .08), H - .045)], .007, rub, sides=8)
    # One object for the car and four wheels, so it can be moved, driven and edited.
    hold = {o.name for o in ws}; l = [o for o in list(bpy.data.objects) if o.name not in was and o.type == 'MESH' and o.name not in hold]; bpy.context.view_layer.update(); o = real.join(name or style.capitalize(), l); o.name = name or style.capitalize(); o.data.transform(o.matrix_world); T = Matrix.Translation(tuple(at) + (0,) * (3 - len(at))) @ Matrix.Rotation(math.radians(turn), 4, 'Z'); o.matrix_world = T
    for i, x in enumerate(ws): x.name = o.name + ' wheel ' + ('FL', 'FR', 'RL', 'RR')[i]; x.matrix_world = T @ x.matrix_world; x.parent = o; x.matrix_parent_inverse = o.matrix_world.inverted()
    return {'body': o, 'wheels': ws}

THINGS = {n: globals()[n] for n in ('car', 'wheel', 'cabin', 'seat', 'dashboard', 'steering_wheel', 'house', 'shop', 'street', 'street_lamp', 'bench', 'hydrant', 'bin', 'fence', 'hedge', 'tree', 'rock', 'grass', 'terrain', 'path', 'crate', 'barrel', 'well', 'sofa', 'table', 'chair', 'books', 'shelf', 'lamp', 'plant', 'floorboards', 'room')}
def make(thing, *a, **k):
    """A finished, detailed thing in one line, for example make('car', (0, 0), style='suv')."""
    t = str(thing).strip().lower().replace(' ', '_')
    if t in _CARS: k.setdefault('style', t); t = 'car'
    if t not in THINGS: raise ValueError('Real can make: ' + ', '.join(sorted(THINGS)) + '. ' + ', '.join(_CARS) + ' are cars.')
    return THINGS[t](*a, **{n: tuple(v) if isinstance(v, list) and n != 'points' else v for n, v in k.items()})

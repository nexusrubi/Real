---
name: vfx
description: Fire, smoke, explosions, magic, weather, sparks, portals, muzzle flashes and other particle effects.
---
# Effects

Always the effect op, never meshes. Start from a preset, or leave preset out and give only your own layers.

1. Break the real thing into jobs, one layer each. An explosion: a flash (0.1 s, huge, pale, glow 1), a fireball (0.4 s, orange to dark red), sparks (fast, stretched, falling), smoke (2 to 3 s, glow 0, growing, rising), a dust ring along the ground.
2. Timing sells it. The brightest moment is the first 0.05 s. Use burst and delay for hits, rate for things that go on.
3. Over life: fast things shrink, smoke grows two to four times. Opacity starts and ends at 0, except for a flash. Hot colors go pale yellow, orange, deep red, dark grey.
4. Forces: fire has gravity 1 to 3 and swirl about 1. Sparks have gravity -9.8 and drag 0.5. Smoke has drag 2 and gravity 0.5. Snow has gravity -0.6 and swirl 1.
5. Stretch only for what is fast: sparks 0.5 to 1.5, rain 2.
6. Contrast: something bright on something dark. Put dark smoke behind a flame. Try it at time_of_day 20.
7. Add a light at the same place in the same color, brightness 2 to 5, so the ground and walls glow with it. Add sound at the same moment.
8. Look at 0.05, 0.2, 0.6 and 1.5 s. A flame should never look like a row of balls: raise the rate and lower the opacity.
9. For games stay under about 600 particles alive in one effect: rate times life, plus bursts.

## Pattern

A small blast with a flash, fire, sparks, smoke and light:

```json
[
  {"op": "effect", "name": "Blast", "position": [0, 0, 0.3], "length": 3, "layers": [
    {"name": "Flash", "look": "Soft", "source": "Point", "rate": 0, "burst": 3, "life": [0.08, 0.12], "speed": [0, 0], "size": [2.5, 4, 3], "colors": ["#FFFFFF", "#FFE9B0", "#FF9A3C"], "opacity": [1, 0.8, 0], "glow": 1},
    {"name": "Fireball", "look": "Flame", "source": "Ball", "area": [0.5, 0.5, 0.5], "rate": 0, "burst": 45, "life": [0.3, 0.7], "speed": [1.5, 5], "spread": 100, "drag": 4, "gravity": 2, "spin": 90, "size": [0.5, 1.4, 0.6], "colors": ["#FFF0B0", "#FF7A1E", "#5A1208"], "opacity": [0.9, 0.7, 0], "glow": 0.8},
    {"name": "Sparks", "look": "Spark", "source": "Point", "rate": 0, "burst": 70, "life": [0.5, 1.3], "speed": [5, 14], "spread": 85, "gravity": -9.8, "drag": 0.6, "stretch": 1, "size": [0.07, 0.05, 0], "colors": ["#FFFFFF", "#FFC04A", "#FF4A10"], "opacity": [1, 1, 0], "glow": 1},
    {"name": "Smoke", "look": "Smoke", "source": "Ball", "area": [1, 1, 0.5], "rate": 0, "burst": 26, "delay": 0.12, "life": [1.4, 2.6], "speed": [0.6, 2.2], "spread": 70, "drag": 2, "gravity": 0.6, "swirl": 0.6, "spin": 25, "size": [0.8, 2.2, 3.2], "colors": ["#4A4038", "#3A3632", "#22201E"], "opacity": [0, 0.5, 0], "glow": 0}]},
  {"op": "light", "name": "Blast light", "light": "Point", "position": [0, 0, 1.2], "color": "#FF9A4A", "brightness": 4, "range": 12}
]
```

## A whole scene

A campfire at night: modeled ring, logs and embers, five layers of effect, and the light it gives:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, math, random, real
random.seed(5)
M = real.mat
# The fire is an effect. What it burns in, lights up and falls on is modeled, or it floats in nothing.
char = M('#4a3a30', texture='Bark', repeat=.4, along='Z', vary=True); cut = M('#a5825c', texture='Wood', repeat=.15); stone = [M(c, texture='Rock', repeat=.5, vary=True) for c in ('#c0bab0', '#9b968e', '#b0a794')]; ember = M('#ff5a1a', 0, .8, 2.2); ash = M('#4c4744', 0, 1)
real.sheet('Ground', lambda u, v: ((u - .5) * 9, (v - .5) * 9, .05 * math.sin(u * 13) * math.cos(v * 11) - .03 - .06 * math.exp(-(((u - .5) * 9) ** 2 + ((v - .5) * 9) ** 2) / .2)), 50, 50, 0, M('#b7a58c', texture='Dirt', repeat=1.6))
S = []
for i in range(13):
    a = 2 * math.pi * i / 13; r = .52 + random.uniform(-.03, .03); o = real.blob('Stone', [random.uniform(.2, .28), random.uniform(.17, .22), random.uniform(.15, .22)], (0, 0, 0), random.choice(stone), 2.7, 18)
    for v in o.data.vertices: v.co *= 1 + .08 * math.sin(v.co.x * 41 + i * 3) * math.cos(v.co.z * 37 + i)
    o.location = (r * math.cos(a), r * math.sin(a), .05); o.rotation_euler = (random.uniform(-.2, .2), random.uniform(-.2, .2), a); S.append(o)
real.join('Fire ring', S)
def log(a, b, r):
    n = 9; d = [b[k] - a[k] for k in range(3)]; o = real.sweep('Log', [tuple(a[k] + d[k] * i / n + random.uniform(-.006, .006) for k in range(3)) for i in range(n + 1)], lambda t: r * (1 + .07 * math.sin(t * 19)), char, sides=14); return o
for i in range(6): a = 2 * math.pi * i / 6 + .3; log((.36 * math.cos(a), .36 * math.sin(a), .03), (-.05 * math.cos(a), -.05 * math.sin(a), .42 + .02 * (i % 3)), .042)
c = real.blob('Ember', (.05, .045, .035), (0, 0, 0), ember, 3, 8); real.copies('Embers', c, [((random.gauss(0, .11), random.gauss(0, .11), .0 + random.uniform(-.02, .03)), [random.uniform(0, 360) for _ in range(3)], random.uniform(.5, 1.3), random.choice((0, 0, 1))) for _ in range(110)], [ember, ash])
for a, l in ((2.5, 1.5), (.5, 1.4)): x, y = 1.55 * math.cos(a), 1.55 * math.sin(a); q = a + math.pi / 2; o = log((x - l / 2 * math.cos(q), y - l / 2 * math.sin(q), .13), (x + l / 2 * math.cos(q), y + l / 2 * math.sin(q), .14), .15)
# Layers from hot to cold. Each has its own job, size and speed, and all of them fade at both ends.
fire = [
 {'name': 'Core', 'look': 'Flame', 'source': 'Disc', 'area': [.16, .16, .02], 'rate': 34, 'life': [.35, .6], 'speed': [.6, 1.1], 'spread': 8, 'size': [.2, .26, .04], 'colors': ['#FFF6D0', '#FFC24A', '#FF7A1C'], 'opacity': [0, .9, 0], 'glow': 1, 'swirl': .3},
 {'name': 'Body', 'look': 'Flame', 'source': 'Disc', 'area': [.28, .28, .03], 'rate': 42, 'life': [.5, 1.0], 'speed': [.7, 1.4], 'spread': 12, 'swirl': .5, 'size': [.24, .32, .05], 'colors': ['#FFC04A', '#FF6A14', '#A81D08'], 'opacity': [0, .7, 0], 'glow': .9},
 {'name': 'Tongues', 'look': 'Flame', 'source': 'Disc', 'area': [.14, .14, .02], 'rate': 9, 'life': [.6, 1.0], 'speed': [1.3, 2.0], 'spread': 9, 'swirl': .9, 'size': [.14, .2, .02], 'colors': ['#FF9A2E', '#F0480E', '#6A1206'], 'opacity': [0, .75, 0], 'glow': .8},
 {'name': 'Sparks', 'look': 'Spark', 'source': 'Disc', 'area': [.2, .2, .05], 'rate': 16, 'life': [.8, 2.0], 'speed': [1.0, 2.4], 'spread': 22, 'gravity': .3, 'swirl': 1.6, 'drag': .5, 'stretch': .5, 'size': [.022, .016, 0], 'colors': ['#FFE9A8', '#FF9A30', '#FF3A08'], 'opacity': [1, 1, 0], 'glow': 1},
 {'name': 'Smoke', 'look': 'Smoke', 'source': 'Disc', 'area': [.15, .15, .05], 'rate': 6, 'life': [2.0, 3.4], 'speed': [.7, 1.1], 'spread': 10, 'swirl': .5, 'spin': 20, 'size': [.25, .7, 1.2], 'colors': ['#5a4a42', '#3c3a3a', '#2a2b2e'], 'opacity': [0, .16, 0], 'glow': 0}]
real.effect(name='Campfire', position=(0, 0, .08), length=3, looped=True, layers=fire)
real.lighting(time_of_day=22, sun=.45, baseplate=False); real.light(name='Firelight', light='Point', position=(0, 0, .75), color='#FF8A3A', brightness=4.5, range=6)
```

---
name: lighting
description: Mood and light: time of day, sunsets, night scenes, lamps, neon, studio light for showing off a model.
---
# Lighting

1. Say the mood in one word first, then choose.
   - Clear and friendly: time_of_day 10 or 15.
   - Warm and big: 17.3 to 17.8, with long shadows.
   - Tense: 20, with one strong light from the side.
   - Night: 22, sun 0.3 to 0.5, and lamps doing the work.
2. One light leads. The key is brightest, about 45 degrees to the side and above. A fill on the other side has a quarter to a third of that. A rim behind it draws the edge against the dark. Never light from where the camera stands.
3. Warm against cool: #FFB46B lamps with a blue night, or a cool rim behind a warm key. Pure white looks flat. Neon is #FF3D81 against #28C8FF.
4. A lamp needs three things: a shape with glow so it looks lit, a light just below or in front of it, and something nearby for the light to fall on.
5. Brightness 1 to 2 for a candle or a screen, 2 to 4 for a lamp, 5 to 10 for a floodlight. Range is how far it reaches: 4 for a table lamp, 10 for a street lamp.
6. Spots shine straight down until rotated. [40, 0, 0] leans the beam along the scene's y, so check with a picture. 25 to 40 degrees wide is a stage, 60 to 90 a ceiling lamp.
7. At most 8 lights are drawn at once. In a street use glow for most lamps, and real lights only near the camera.
8. Leave dark places. If everything is bright, nothing is.
9. Turn the baseplate off for a finished picture, and put your own ground there.

## Example

A trophy lit by a key, a fill, a rim and a lamp that is in the picture:

It uses real.mat(texture=...) and real.copies, which need Real 1.0.10 or newer. In an older one, color the parts and use the texture op.

```python
import bpy, math, random, real
random.seed(3)
M = real.mat
# The subject: a trophy on a plinth. Curved metal shows light better than anything, since you can see each lamp in it.
gold = M('#e6b04c', 1, .16); black = M('#141519', .1, .12); marble = M('#ffffff', texture='Marble', repeat=.9); velvet = M('#3b0f1c', 0, 1)
real.lathe('Plinth', [(0, 0), (.52, 0), (.52, .06), (.47, .1), (.45, .14), (.45, .86), (.47, .9), (.53, .94), (.53, 1.0), (0, 1.0)], marble, steps=64); real.lathe('Foot', [(0, 0), (.24, 0), (.25, .02), (.25, .1), (.22, .125), (.0, .125)], black, (0, 0, 1.0))
real.lathe('Cup', [(0, 0), (.17, 0), (.175, .015), (.15, .035), (.07, .06), (.04, .1), (.035, .15), (.055, .175), (.058, .195), (.036, .215), (.034, .26), (.06, .3), (.13, .35), (.19, .43), (.222, .53), (.235, .66), (.24, .71), (.25, .72), (.25, .74), (.236, .745), (.226, .72), (.215, .55), (.17, .42), (0, .36)], gold, (0, 0, 1.125), steps=80)
for s in (-1, 1): real.sweep('Handle', real.curve([(s * .215, 0, 1.63), (s * .3, 0, 1.74), (s * .4, 0, 1.73), (s * .41, 0, 1.6), (s * .33, 0, 1.46), (s * .22, 0, 1.4), (s * .15, 0, 1.47)], 8), lambda t: .018 + .008 * math.sin(math.pi * t), gold)
real.join('Flutes', [real.sweep('f', [(r * math.cos(a), r * math.sin(a), 1.125 + z) for r, z in ((.095, .325), (.15, .372), (.196, .438))], lambda t: .004 + .01 * math.sin(math.pi * t), gold) for a in [2 * math.pi * i / 24 for i in range(24)]]); real.box('Plate', (.2, .012, .055), (0, -.247, 1.06), gold, .003)
real.sheet('Cloth', lambda u, v: ((u - .5) * 3.6 * (1 + .1 * v), 1.05 + .13 * math.sin(u * 34) * (.4 + v * .6) + .05 * math.sin(u * 71 + 1), 3.3 - v * 3.28), 150, 20, .01, velvet); real.box('Floor', (9, 8, .1), (0, 0, -.05), M('#77757a', .1, .22, texture='Wood', repeat=1.6, along='X'), 0)
# A real lamp in the picture: shape, glowing bulb, and the light itself just under it.
lx, ly = -1.15, .35; brass = M('#a9803f', 1, .3); real.lathe('Lamp foot', [(0, 0), (.15, 0), (.14, .02), (.02, .04), (.013, .08), (.013, 1.62), (0, 1.62)], brass, (lx, ly, 0)); real.lathe('Shade', [(.12, .26), (.21, 0), (.206, 0), (.116, .26), (.12, .26)], M('#ffd7a0', 0, .9, .75), (lx, ly, 1.5)); real.blob('Bulb', (.08, .08, .1), (lx, ly, 1.64), M('#ffe6bd', 0, .3, 3), 2, 16)
real.lighting(time_of_day=22, sun=.2, baseplate=False)       # night: the lamps do the work
real.light(name='Key', light='Spot', position=(1.9, -2.3, 3.4), rotation=(40, 36, 0), color='#FFE3C0', brightness=7, range=9, angle=42)     # leads, from the side and above
real.light(name='Fill', light='Point', position=(-2.4, -2.4, 1.5), color='#7FA6FF', brightness=1.5, range=6)                                   # cool and weak on the other side
real.light(name='Rim', light='Point', position=(.95, .75, 2.5), color='#FFB37A', brightness=2.6, range=3.4)                                      # behind it, draws the edge
real.light(name='Lamp', light='Point', position=(lx, ly - .05, 1.42), color='#FFB86B', brightness=2.2, range=3)
```

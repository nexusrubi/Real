---
name: logo
description: 3D text, logos, icons, signs, trophies and title animations.
---
# Logos, text and signs

0. If the user's logo is in a reference picture, don't redraw it to put it on something: real.picture cuts it out and real.on(object).sticker lays it on (Real 1.1.1 or newer). Model it only when they want it as a 3D object.
1. If there is a picture, add it as a reference and look at it closely. Trace its outline as points: corners exactly, curves with a point every 10 to 15 degrees. Keep the angles, the gaps and the line weights.
2. outline makes solid shapes, and real.plate also has holes. Letters come from text, or draw your own for a brand.
3. Depth is 0.15 to 0.3 of a letter's height. A bevel of 2 to 4 percent catches the light: without one, edges disappear.
4. Layers read better than one slab: a back plate, a raised rim, the mark, a thin accent line. Give each its own depth and roughness.
5. It has to work small. Look at it from far away: if a gap closes or a line disappears, make it wider.
6. A real sign has a frame, brackets, bolts and cables. Neon is a pipe with glow 2 to 3, held 5 cm off a dark board by clips, with a light in the same color.
7. Title animation: parts arrive 0.05 to 0.08 s after each other with PopIn or DropIn, hold for at least 1.5 s, then a slow move of the light or the camera. Nothing spins without a reason.
8. Light it from the side, with a dark background and one bright rim. See lighting.

## Pattern

A badge with a rim, a star and an accent line:

```python
import math, real
dark = real.mat('#15171c', .3, .4); steel = real.mat('#c9ced6', 1, .22); red = real.mat('#c8262c', .2, .3)
shield = real.curve([(0, 1.25), (.55, 1.1), (1.0, 1.15), (.98, .1), (.62, -.75), (0, -1.25), (-.62, -.75), (-.98, .1), (-1.0, 1.15), (-.55, 1.1)], 6, True)
def grown(k): return [(x * k, z * k) for x, z in shield]
real.plate('Rim', grown(1.08), .16, 'Y', (0, -.04, 1.6), steel, .025, holes=[grown(.97)])
real.plate('Back', grown(1.0), .1, 'Y', (0, 0, 1.6), dark, .01)
real.plate('Line', grown(.9), .05, 'Y', (0, -.04, 1.6), red, .008, holes=[grown(.86)])
star = [((.55 if i % 2 == 0 else .23) * math.sin(i * math.pi / 5), (.55 if i % 2 == 0 else .23) * math.cos(i * math.pi / 5) + .1) for i in range(10)]
real.plate('Star', star, .12, 'Y', (0, -.07, 1.6), steel, .02)
```

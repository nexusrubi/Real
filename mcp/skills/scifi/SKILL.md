---
name: scifi
description: Spaceships, robots, mechs, space stations, futuristic weapons and panels full of believable detail.
---
# Science fiction

1. Start with the job: what does it carry, who flies it, where does the heat go, how is it repaired? Each answer is a part you can see: a cargo door, a cockpit, radiators, hatches with handles.
2. Silhouette first, in three or four big masses, with one odd thing that makes it yours. Test it in black against a light background.
3. Panels: cut long lines first, then steps of 1 to 3 cm, then small hatches. Lines run around the whole body and meet. Never spread them evenly: busy near joints and engines, calm on big plates, about 30 to 70.
4. Give scale with things people know: a door of 2 m, steps, a railing, windows 0.4 high, warning labels.
5. Engines: a deep nozzle by lathe with rings inside, blades or a glowing core at the far end, pipes and struts around it, soot on the edge. Never a glowing flat disc.
6. Robots: every joint has an axle, a housing and a stop. Pistons go from a fixed point to a moving one. Cables have slack. The feet are big enough to stand on.
7. Colors: two greys and one paint for 90 percent, an accent on what moves or is dangerous, lights in one color only.
8. Reuse a kit: make 6 to 10 small parts such as vents, valves, boxes, handles and lamps, and place them on purpose.
9. Attach moving parts and give them motion, use rigging for bending ones, and an effect for thrust.

## Pattern

A hull panel with steps, a vent, a hatch and pipes:

```python
import random, real
random.seed(5)
hull = real.mat('#8e959c', .5, .45); dark = real.mat('#1b1e22', .6, .5); accent = real.mat('#d9691e', .1, .5); lamp = real.mat('#8fe3ff', 0, .3, 3)
real.box('Base', (4, .3, 2.4), (0, .15, 1.2), dark, .02)
x = -2
for w in (1.25, .8, 1.35, .6):                                       # plates of different widths with a real gap
    z = 0
    for h in random.choice([(1.5, .9), (.7, 1.7), (1.0, .55, .85)]):
        real.box('Plate', (w - .02, .1 + random.choice([0, .03, .05]), h - .02), (x + w / 2, -.03, z + h / 2), hull, .012); z += h
    x += w
real.box('Vent frame', (.62, .1, .5), (-.35, -.12, 1.85), dark, .015)
for i in range(7): real.box(f'Vent blade {i}', (.54, .07, .02), (-.35, -.16, 1.66 + i * .062), hull, .003, (35, 0, 0))
real.plate('Hatch', real.rect(.8, 1.0, .12, (0, 0)), .06, 'Y', (.75, -.12, .75), accent, .012)
real.sweep('Hatch handle', [(.98, -.1, .62), (.98, -.2, .64), (.98, -.2, .88), (.98, -.1, .9)], .016, dark)
for sx in (.42, 1.08):
    for z in (.32, 1.18): real.lathe('Bolt', [(0, 0), (.028, 0), (.028, .018), (0, .022)], dark, (sx, -.138, z), 'Y')
for i, z in enumerate((.18, .27)): real.sweep(f'Pipe {i}', [(-1.95, -.14, z), (-.6, -.14, z), (-.45, -.14, z + .2), (-.45, -.14, 1.2)], .03, dark)
for z in (.5, .7, .9): real.box('Lamp', (.05, .03, .1), (1.75, -.12, z), lamp, .01)
```

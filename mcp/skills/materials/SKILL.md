---
name: materials
description: Colors, paint, textures and surfaces: metal, wood, brick, glass, skin, dirt, wear and patterns.
---
# Materials and textures

1. Pick 3 to 5 colors before anything else: a main one for about 60 percent, a second for 30, an accent for 10. Real colors are duller than you think. Nothing is pure black or pure white: use #101113 and #EDEBE6.
2. Numbers that look right (metallic, roughness):
   car paint 0.4, 0.15 | polished steel 1, 0.15 | brushed steel 1, 0.4 | cast iron 0.8, 0.7 | gold 1, 0.25 with #D9A441 | plastic 0, 0.35 | rubber 0, 0.9 | wood 0, 0.7 | varnished wood 0, 0.25 | concrete 0, 0.95 | cloth 0, 1 | skin 0, 0.5 | wet stone 0, 0.15 | glass 0, 0.03 with opacity 0.25
3. Roughness sells it more than color. Neighboring parts should differ in it, even in the same color.
4. The texture op: start with a preset and set repeat to the real size. A brick is 0.25 by 0.075, so one repeat of a brick pattern is about 1 unit. Planks 1 to 1.5, tiles 0.6 to 1.2, grass 2 to 4, ground 4 to 8.
5. Your own textures: base color, then layers from large to small. Noise for uneven tone at 0.2 to 0.4 opacity, a pattern, then Speckle for dirt. Give layers a height so light catches them.
6. Wear goes where hands, feet and rain go: bright edges on metal, dirt in corners and at the foot of walls, streaks below windows. Keep it subtle.
7. Two materials meet in a line you can explain: a seam, a trim, a gap. Never a color change in the middle of a smooth face.
8. Things that give light: glow 1 to 3 on the lens only, not on the housing.
9. Check in daylight and at 17.5, and from close up.

## Pattern

Aged planks and old plaster made from layers:

```json
[
  {"op": "outline", "name": "Wall", "points": [[-2, 0], [2, 0], [2, 2.6], [-2, 2.6]], "amount": 0.2, "rotation": [90, 0, 0], "position": [0, 0, 1.3], "color": "#CFC4AE", "roughness": 0.95},
  {"op": "texture", "object": "Wall", "base": "#CFC4AE", "repeat": 2.5, "paint": [
    {"kind": "Noise", "color": "#A8987C", "scale": [3, 3], "opacity": 0.45, "cover": 0.5, "sharp": 0.2, "warp": 0.5, "height": 0.2, "seed": 3},
    {"kind": "Cracks", "color": "#6E6250", "scale": [5, 5], "opacity": 0.5, "cover": 0.12, "sharp": 0.8, "warp": 0.8, "height": -0.8, "seed": 5},
    {"kind": "Speckle", "color": "#7B6E58", "scale": [30, 30], "opacity": 0.3, "cover": 0.2, "seed": 8}]},
  {"op": "outline", "name": "Floor", "points": [[-2, -3], [2, -3], [2, 0], [-2, 0]], "amount": 0.08, "position": [0, -1.6, 0.04], "color": "#7A5636"},
  {"op": "texture", "object": "Floor", "preset": "Planks", "repeat": 1.4}
]
```

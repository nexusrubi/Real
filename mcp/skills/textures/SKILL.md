---
name: textures
description: Real textures on every part: brick, wood, stone, roof, metal, cloth and ground at their true size, tinted, layered, worn and never tiled in sight.
---
# Textures

Flat color on a wall, floor, roof or ground looks unfinished. Give every large surface a texture, and every part its own material.

1. In python: real.mat(color, metallic, roughness, texture='Brick', repeat=1.35). The color tints the picture, and white leaves it as it is. One object can carry several textured materials. This needs Real 1.0.10 or newer. In an older one, use the texture op on each object after the script.
2. Presets: Brick, Stone wall, Cobblestone, Concrete, Asphalt, Tiles, Roof tiles, Marble, Rock, Wood, Planks, Bark, Metal plates, Brushed metal, Rusty metal, Leather, Fabric, Scales, Fur, Grass, Dirt, Sand, Snow, Water, Lava.
3. repeat is how many units one picture covers. Wrong size is the most common mistake, and it makes a house look like a toy:
   Brick 1.35 | Wood on furniture 0.7 to 0.9 | Planks 1.2 to 1.5 | Cobblestone 1.3 | Concrete 1.6 to 2.5 | Asphalt 1.6 | Marble 0.9 | Bark 0.8 | Rock 0.5 to 0.8 | Grass 2.2 | Dirt 1.6 | Rusty metal 0.6 | cloth 0.25 to 0.35
4. along='X', 'Y' or 'Z' turns grain and rows. Wood grain runs along the length of a board, always. A post is along Z, a floorboard along its long side.
5. vary=True gives every loose piece another part of the picture. Use it for planks, stones, tiles, books and logs, so no two look alike.
6. Use three tints of one texture instead of one: three woods for a chest, four stones for a wall. Pick one at random for each part.
7. Your own recipe: base and layers, from large to small. Kinds: Noise, Grain, Cells, Cracks, Bricks, BrickTone, Tiles, TileTone, Stripes, Dots, Speckle, Weave, Scales, Rings, Veins, Fill, Hex, HexTone, Chevron, ChevronTone, Check, Scratch. First Noise at scale 3 to 5 for uneven tone, then the pattern, then Speckle at 20 to 30 for grit. cover is how much of it shows, sharp its edge, warp bends it, and height makes light catch it: above 0 sticks out, below 0 sinks in.
8. Recipes that work:
   cloth: Weave at 24, opacity 0.8, height 0.5, then soft Noise at 4.
   mossy stone: Noise, Speckle, then green Noise at 3, cover 0.4, sharp 0.55, warp 0.7.
   old iron: base #3a3b3d, Noise at 7, then brown Noise at 5 with cover 0.22.
   pavement: TileTone, Noise, then Tiles with cover 0.06, sharp 0.9 and height -0.9.
   worn paint: a dark base, soft Noise at 3, light Scratch at 8 with cover 0.4 and sharp 0.9, Speckle at 9 with cover 0.03 for chips.
   decals (Real 1.1 or newer): base '#00000000' is see-through, so only the layers show. fit=True lays one picture over the whole object.
   Keep things clean: no dirt, rust or mud unless the user asks for it.
9. From the user's picture (Real 1.1.1 or newer): see_reference with area to find it, real.picture(area=(left, top, right, bottom)) to cut it out, then real.on(body).sticker(p, at, width, side) for words and logos, real.mat(picture=p) for a poster, screen or painting, real.mat(picture=real.picture(area, tile=True), repeat=.6) for cloth, camouflage or stone. Take surfaces from an evenly lit, straight-on place.
10. Big ground shows its repeats. Break it up with tufts, stones, patches, paths and a second material.
11. A texture never replaces shape. Bricks can be a picture, but sills, corner stones, frames, seams and gaps are modeled.
12. Leave textures off for glass, chrome, car paint and anything smaller than a hand.
13. Look from close up and from far away. From close up the size must be right, from far away no pattern may repeat in sight.

## Example

A wall, a floor of single boards and a cushion, all with the right size and grain:

```python
import random, real
random.seed(2)
M = real.mat
real.box('Brick wall', (4, .3, 2.6), (0, 1.5, 1.3), M('#f0e2d8', texture='Brick', repeat=1.35), .01)
real.box('Coping', (4.1, .42, .1), (0, 1.5, 2.65), M('#efe8da', texture='Concrete', repeat=1.6), .015)
oak = [M(c, texture='Wood', repeat=.9, along='X', vary=True) for c in ('#c79c6c', '#b98d5e', '#d2a97a')]; boards = []
for i in range(20):                                           # every board has its own grain and a small gap
    x = -2.0; y = -1.4 + i * .14
    while x < 2.0:
        e = min(2.0, x + random.uniform(.8, 1.5)); boards.append(real.box('Board', (e - x - .003, .137, .02), ((x + e) / 2, y, -.01), random.choice(oak), .0015)); x = e
real.join('Floor', boards); real.box('Below the floor', (4, 2.9, .04), (0, 0, -.036), M('#1d1510', 0, 1), 0)
cloth = M('#b4623c', 0, .95, base='#f2f2f2', repeat=.25, layers=[{'kind': 'Weave', 'color': '#c9c9c9', 'scale': [24, 24], 'opacity': .8, 'cover': .5, 'height': .5}, {'kind': 'Noise', 'color': '#dcdcdc', 'scale': [4, 4], 'opacity': .4, 'cover': .45}])
real.blob('Cushion', (.7, .7, .22), (-.6, .3, .11), cloth, 5, 40)
walk = M('#cfcac0', base='#96938c', repeat=1.5, layers=[{'kind': 'TileTone', 'color': '#87847d', 'scale': [2, 2], 'opacity': .7, 'cover': .5}, {'kind': 'Noise', 'color': '#77746e', 'scale': [9, 9], 'opacity': .35, 'cover': .4}, {'kind': 'Tiles', 'color': '#55524d', 'scale': [2, 2], 'cover': .06, 'sharp': .9, 'height': -.9}])
real.box('Pavement', (4, 1.5, .1), (0, -2.21, -.05), walk, .01)
```

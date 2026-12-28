---
name: map
description: Game maps, levels, worlds, towns, arenas, race tracks and islands, planned so they are fun to play and move around in.
---
# Maps and levels

Use this with city, building or nature for what stands on the map, and lighting, vfx and sound to finish it.

1. Settle four things first: what people do there (shoot, race, explore, hang out), how many play, how they move, and the size. One unit is one meter. A person is 1.8 tall, walks 1.5 a second and runs 6. A small arena is 40 to 60 across, a team map 90 to 140, a town 200 to 300, a race lap 600 to 1500 long.
2. Draw the plan as data at the top of the script: named zones with a center and a size, the paths between them, the spawns, one landmark. Everything later reads from that list, so moving a zone moves all of it.
3. Make it play well. Give every zone at least two ways in, preferably three. Loops, not dead ends. Three lanes for team maps, with cross paths between them. Cover every 6 to 10 m in a fight, half cover 1.0 high, full cover 2.0. Keep sight lines under 50 m unless it is a sniper's spot. Both teams walk equally far to the middle. Doors 1.2 wide, corridors 3, stairs 2.
4. Make it readable. One tall landmark seen from everywhere, such as a tower, a crater or a giant tree. Give each zone its own color, shape and height, so nobody gets lost. Light and paths lead to where people should go.
5. Write one height function, ground(x, y), and use it for the terrain and for everything placed on it. Then nothing floats or sinks. Flatten it under roads and houses, and keep all of it above 0, where Real's checkered floor is, or switch that off with lighting.
6. Order of work: ground, then roads and paths, plain blocks for buildings, a look from the top and from eye height, and only then the detail. Fix the plan while it is still blocks.
7. Hide the edge: hills, cliffs, water, forest or a wall. Nobody should see where the world stops. Put cheap silhouettes behind it.
8. Fill it in three passes: big shapes, middle ones such as cars, fences, lamps and trees, then small ones such as crates, signs, litter, puddles and grass. Bunch things around where people would be and leave calm open space between.
9. Keep it light: use one mesh for all copies of a tree or lamp, and join small parts of one house. Aim below 300,000 triangles for a phone and 1,000,000 for a computer.
10. Check it: look_around from top, then from and at at 1.7 high in every zone and at every spawn. If a view is empty or confusing, fix that spot.

## Pattern

One ground function, a plan, a road that follows the ground, and copies that share a mesh:

```python
import bpy, math, random, real
random.seed(4)
SIZE = 120
ZONES = {'Plaza': (0, 0, 16), 'Farm': (-34, 26, 12), 'Docks': (36, -24, 13)}   # x, y, how far it is flat

def ground(x, y):
    h = 2.6 * math.sin(x * .06 + 1) * math.cos(y * .05) + .7 * math.sin(x * .19) * math.sin(y * .17)
    edge = max(abs(x), abs(y)) / (SIZE / 2)
    h += 14 * max(0, edge - .78) ** 1.4 * 3                     # hills around it hide the edge
    for zx, zy, r in ZONES.values():
        k = min(1, max(0, (math.dist((x, y), (zx, zy)) - r) / 10)); k = k * k * (3 - 2 * k)
        h *= k
    return h + 3.6                                                # above the checkered floor at 0 everywhere

grass = real.mat('#4c7a3a', 0, .95); dirt = real.mat('#8a6f4d', 0, .95); bark = real.mat('#5b4331', 0, .9); leaf = real.mat('#2f6b35', 0, .9)
real.sheet('Ground', lambda u, v: ((u - .5) * SIZE, (v - .5) * SIZE, ground((u - .5) * SIZE, (v - .5) * SIZE)), 90, 90, .1, grass)

def path(name, a, b):
    pts = []
    for i in range(25):
        t = i / 24; x = a[0] + (b[0] - a[0]) * t + math.sin(t * math.pi) * 5; y = a[1] + (b[1] - a[1]) * t
        pts.append((x, y, ground(x, y) + .08))
    return real.sweep(name, pts, [(-1.8, 0), (1.8, 0), (1.8, .06), (-1.8, .06)], dirt), pts
taken = []
for n in ('Farm', 'Docks'):
    _, p = path('Path to ' + n, ZONES['Plaza'], ZONES[n]); taken += p

def clear(x, y): return all(math.dist((x, y), (z[0], z[1])) > z[2] for z in ZONES.values()) and all(math.dist((x, y), p[:2]) > 4 for p in taken)
trunk = real.lathe('Tree trunk', [(.32, 0), (.2, .5), (.15, 2.2), (0, 2.3)], bark, (0, 0, 0), 'Z')
crown = real.blob('Tree crown', (2.6, 2.6, 3.0), (0, 0, 3.2), leaf, 2.2)
tree = real.join('Tree', [trunk, crown]); n = 0
while n < 40:
    x, y = random.uniform(-52, 52), random.uniform(-52, 52)
    if not clear(x, y): continue
    o = bpy.data.objects.new(f'Tree {n}', tree.data); bpy.context.collection.objects.link(o)   # shares the mesh
    o.location = (x, y, ground(x, y) - .1); o.rotation_euler[2] = random.uniform(0, 6.28); s = random.uniform(.8, 1.5); o.scale = (s, s, s * random.uniform(.9, 1.2)); n += 1
bpy.data.objects.remove(tree)
```

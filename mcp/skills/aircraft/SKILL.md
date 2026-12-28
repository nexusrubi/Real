---
name: aircraft
description: Planes, helicopters, ships and boats.
---
# Aircraft and ships

Take span, length and height first. The fuselage or hull is one loft of 40 to 100 sections. Wings are lofts too: an airfoil outline of 16 to 24 points at root and tip, thinner, swept and twisted toward the tip, with a rounded cap. Cut out control surfaces with seams of 1 cm, add hinges and flap tracks. Engines: a lathe for the cowling with a real lip and depth, a spinner, 20 to 40 twisted blades by real.around, exhaust cone. Landing gear: strut, scissor links, brake hoses, doors, small fat tires. Skin panels are seams and rows of rivets along the frames. Windows are small: panels with a rounded outline and a frame. Add antennas, probes, lights, labels, fuel caps. For ships add deck planking, rails with posts, bollards, hatches, rigging, anchor, and a boot stripe at the waterline.
## Pattern

Working pattern in python. The dots are yours to fill in.

```text
import real
P = real.proportions('...')['size']                       # real numbers first
paint = real.mat('#20384f', .4, .2); dark = real.mat('#0a0a0b', 0, .7)
W = [(y, half width), ...]; H = [(y, height), ...]         # the outline from above and from the side
rows = []
for y in ys: w, h = real.follow(W, y), real.follow(H, y); rows.append([(0, y, low), (w * .9, y, low), (w, y, ...), ..., (0, y, h)])
body = real.loft('Body', rows, paint, mirror=True)
real.cut(body, outline, 'X', material=dark)                 # openings
s = real.on(body)                                           # make it after the cuts, once
s.seam(...); s.panel(...); s.trim(...); s.bolts(...)
```
Give every section the same number of points, and use 60 to 140 sections, closer together where the shape bends. Put two rows close together to make a crisp crease.

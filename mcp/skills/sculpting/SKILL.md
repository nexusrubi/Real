---
name: sculpting
description: Organic shapes melted together like clay: faces, busts, statues, monsters, bones, shells and soft forms.
---
# Sculpting

1. One sculpt op for one continuous skin. Eyes, teeth, horns, armor and hair pieces are separate.
2. Big, middle, small, in that order. 6 to 10 shapes for the mass, look, then 20 to 40 for muscles and planes, look, then small cuts and paint. If the big shapes are wrong, no detail saves it.
3. Limb for anything long, with two radii so it tapers. Ball for masses. Box with round for planes, such as a forehead or a jaw. Ring for lips and lids.
4. blend is about a third of the thinner part. 0.02 for a crease, 0.15 for flesh. Cut with a small blend for mouths and nostrils, and with a larger one for eye sockets and collarbones.
5. Use mirror for the first half of the work, then add a few shapes on one side only.
6. A face: the eyes are halfway down the head and one eye apart. The nose ends halfway from brow to chin, the mouth a third of the way below that. Ears go from brow to nose. The head is an egg, five eyes wide and two thirds as wide as it is high.
7. Shapes that go in matter as much as shapes that stick out: the temple, under the cheek, above the upper lip, between muscles.
8. detail 80 while searching, 130 to 160 at the end.
9. Paint after shaping: redder ears, nose and knuckles, darker around the eyes, paler belly.
10. Look from the front, the side and below. A face that only works from the front is a mask.

## Pattern

A bust, masses first:

```json
[
  {"op": "sculpt", "name": "Bust", "position": [0, 0, 0.97], "color": "#CFC7B8", "roughness": 0.7, "detail": 130, "blend": 0.05, "shapes": [
    {"form": "Ball", "at": [0, 0.04, 0.32], "size": [0.62, 0.74, 0.66]}, {"form": "Box", "at": [0, -0.12, 0.06], "size": [0.44, 0.42, 0.42], "round": 0.16, "blend": 0.12},
    {"form": "Limb", "at": [0, -0.24, -0.17], "to": [0, -0.2, -0.17], "radius": 0.09, "end_radius": 0.1}, {"form": "Ball", "at": [0.17, -0.25, 0.08], "size": [0.18, 0.14, 0.13], "mirror": true},
    {"form": "Limb", "at": [0.05, -0.33, 0.25], "to": [0.22, -0.28, 0.24], "radius": 0.035, "end_radius": 0.025, "mirror": true}, {"form": "Limb", "at": [0, -0.34, 0.2], "to": [0, -0.43, 0.03], "radius": 0.03, "end_radius": 0.05}, {"form": "Ball", "at": [0.045, -0.38, 0.015], "size": [0.06, 0.07, 0.05], "mirror": true},
    {"form": "Ball", "how": "Cut", "at": [0.125, -0.37, 0.17], "size": [0.13, 0.11, 0.09], "blend": 0.05, "mirror": true}, {"form": "Ball", "at": [0.125, -0.29, 0.17], "size": [0.11, 0.11, 0.1], "blend": 0.01, "mirror": true},
    {"form": "Limb", "at": [-0.07, -0.335, -0.075], "to": [0.07, -0.335, -0.075], "radius": 0.028, "end_radius": 0.028, "blend": 0.03}, {"form": "Limb", "at": [-0.06, -0.33, -0.115], "to": [0.06, -0.33, -0.115], "radius": 0.032, "end_radius": 0.032, "blend": 0.03}, {"form": "Box", "how": "Cut", "at": [0, -0.37, -0.095], "size": [0.17, 0.06, 0.008], "blend": 0.01},
    {"form": "Ball", "at": [0.31, 0.06, 0.12], "size": [0.06, 0.14, 0.2], "blend": 0.03, "mirror": true}, {"form": "Limb", "at": [0, 0.08, 0.0], "to": [0, 0.12, -0.42], "radius": 0.17, "end_radius": 0.2, "blend": 0.08},
    {"form": "Limb", "at": [0.1, 0.12, -0.5], "to": [0.46, 0.14, -0.62], "radius": 0.18, "end_radius": 0.16, "blend": 0.12, "mirror": true}, {"form": "Box", "how": "Cut", "at": [0, 0.1, -0.95], "size": [2, 2, 0.5], "blend": 0.02}]},
  {"op": "lathe", "name": "Stand", "points": [[0, 0], [0.3, 0], [0.3, 0.05], [0.2, 0.09], [0.13, 0.2], [0.14, 0.32], [0, 0.32]], "position": [0, 0.1, 0.16], "color": "#23211F", "roughness": 0.25, "smooth": true}
]
```

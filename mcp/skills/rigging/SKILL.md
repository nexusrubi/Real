---
name: rigging
description: Giving a sculpted body bones so it bends, walks, runs, waves and attacks like the real thing.
---
# Rigging

1. Sculpt the body in a calm pose: legs a little apart, arms out from the body, mouth shut. Parts that touch will stick together.
2. The position of a sculpt is its middle, so your own numbers can shift a little. Bones run from the joint they turn at to their other end. Measure the joints on your own model with get_scene or blueprint, not by feel. A bone that starts outside the skin bends wrong.
3. Order: Hips or Body first, then Spine, Chest, Neck, Head, Jaw. Then each limb from the body outward, with its parent named. Names end in L or R. For animals: Thigh back L, Shin back L, Foot back L, Upper leg front L, and Tail 1, Tail 2 and so on.
4. Which way joints bend: a person's knee points forward and the elbow back. On a dog, cat or horse the joint halfway up the back leg is the heel, and it points back.
5. Two bones per limb, plus a foot or hand. Three to five for a tail or a neck. No bones for things that never bend.
6. Clothes and armor: use rig on them with to set to the body. Hard things such as a helmet, a sword or eyes: attach.
7. Test before animating: act Idle, then Walk with a real distance. Look from the side at four times. If a knee bends the wrong way, or the skin tears, move the joint. Don't fix it with keys.
8. Speeds: a person walks 1.4 m a second and runs 4 to 6, a dog trots 2.5, a horse walks 1.7 and gallops 13.

## Pattern

A simple person with bones, walking:

```json
[
  {"op": "sculpt", "name": "Person", "position": [0, 0, 0.9], "color": "#C98F6B", "detail": 110, "blend": 0.05, "shapes": [
    {"form": "Ball", "at": [0, 0, 0.42], "size": [0.4, 0.24, 0.5]}, {"form": "Ball", "at": [0, 0, 0.1], "size": [0.34, 0.24, 0.3]}, {"form": "Limb", "at": [0, 0, 0.15], "to": [0, 0, 0.4], "radius": 0.125, "end_radius": 0.13, "blend": 0.08},
    {"form": "Limb", "at": [0, 0, 0.6], "to": [0, 0, 0.7], "radius": 0.06, "end_radius": 0.06}, {"form": "Ball", "at": [0, -0.01, 0.8], "size": [0.19, 0.22, 0.26]},
    {"form": "Limb", "at": [0.18, 0, 0.55], "to": [0.32, 0, 0.28], "radius": 0.055, "end_radius": 0.045, "mirror": true}, {"form": "Limb", "at": [0.32, 0, 0.28], "to": [0.42, -0.03, 0.03], "radius": 0.045, "end_radius": 0.035, "mirror": true},
    {"form": "Limb", "at": [0.1, 0, 0.02], "to": [0.11, -0.01, -0.42], "radius": 0.085, "end_radius": 0.06, "mirror": true}, {"form": "Limb", "at": [0.11, -0.01, -0.42], "to": [0.11, 0.02, -0.82], "radius": 0.055, "end_radius": 0.04, "mirror": true},
    {"form": "Limb", "at": [0.11, 0.03, -0.85], "to": [0.11, -0.14, -0.86], "radius": 0.045, "end_radius": 0.035, "mirror": true}]},
  {"op": "rig", "object": "Person", "bones": [
    {"name": "Hips", "from": [0, 0, 0.95], "to": [0, 0, 1.12]}, {"name": "Chest", "from": [0, 0, 1.12], "to": [0, 0, 1.48], "parent": "Hips"}, {"name": "Neck", "from": [0, 0, 1.48], "to": [0, 0, 1.6], "parent": "Chest"}, {"name": "Head", "from": [0, 0, 1.6], "to": [0, 0, 1.82], "parent": "Neck"},
    {"name": "Upper arm L", "from": [0.18, 0, 1.45], "to": [0.32, 0, 1.18], "parent": "Chest"}, {"name": "Forearm L", "from": [0.32, 0, 1.18], "to": [0.42, -0.03, 0.93], "parent": "Upper arm L"},
    {"name": "Upper arm R", "from": [-0.18, 0, 1.45], "to": [-0.32, 0, 1.18], "parent": "Chest"}, {"name": "Forearm R", "from": [-0.32, 0, 1.18], "to": [-0.42, -0.03, 0.93], "parent": "Upper arm R"},
    {"name": "Thigh L", "from": [0.1, 0, 0.92], "to": [0.11, -0.01, 0.48], "parent": "Hips"}, {"name": "Shin L", "from": [0.11, -0.01, 0.48], "to": [0.11, 0.02, 0.08], "parent": "Thigh L"}, {"name": "Foot L", "from": [0.11, 0.02, 0.08], "to": [0.11, -0.16, 0.03], "parent": "Shin L"},
    {"name": "Thigh R", "from": [-0.1, 0, 0.92], "to": [-0.11, -0.01, 0.48], "parent": "Hips"}, {"name": "Shin R", "from": [-0.11, -0.01, 0.48], "to": [-0.11, 0.02, 0.08], "parent": "Thigh R"}, {"name": "Foot R", "from": [-0.11, 0.02, 0.08], "to": [-0.11, -0.16, 0.03], "parent": "Shin R"}]},
  {"op": "act", "object": "Person", "act": "Walk", "distance": 2.8, "start": 0, "end": 2}
]
```

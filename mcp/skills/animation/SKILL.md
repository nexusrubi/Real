---
name: animation
description: Moving anything: characters, machines, doors, logos, loops, jumps, fights and cutscenes, with weight and timing.
---
# Animation

Use rigging first if a body has to bend, and film to record the result.

1. Decide what the shot says in one line, and how long it is. A blink is 0.15 s, a step 0.5, a jump 0.8, a punch 0.3, a look 0.6. Most first tries are too slow and too even.
2. Moving parts are separate objects. Attach hand to forearm to upper arm to body, with the joint where it really bends. Moving one carries the rest.
3. Block the key poses only, at their times. Look at each one. A pose should read as a black silhouette.
4. Then add what gives it weight:
   - Anticipation: a small move the other way first, 0.15 to 0.3 s. Down before a jump, back before a punch.
   - Contact is fast and the hold after it is long.
   - Follow through: arms, tail, hair and antennas arrive 0.05 to 0.15 s late and swing past.
   - Squash and stretch with the volume kept: [1.15, 1.15, 0.76] is right, all bigger is wrong.
   - Arcs. Hands and heads travel in curves, so give the middle key a little sideways.
5. Easing: Sine for living things, Quad In for falling, Quad Out for rising, Back or Elastic Out for snappy arrivals, Bounce Out for landings, Linear for wheels, Hold for blinking lights.
6. Never let everything start and stop together. Shift each part by a few hundredths.
7. Loops begin and end on the same pose, and the length is set once.
8. Walking and running: use act on a rigged or attached body with the real distance, so feet don't slide. It reports when each foot lands. Give those times to sound.
9. Simple things need no keys: motion for Spin, Bob, Sway, Swing, Pulse, Shake, Bounce, Wave, PopIn, DropIn and FadeOut, and follow for anything that travels.
10. Judge it moving. Take screenshots at five or more times, then record_video. Feet through the floor, popping and floating only show there.

## Pattern

A jump with anticipation, stretch, landing and settle. Times and heights obey gravity: 1.2 up takes 0.49 s up and 0.49 s down.

```json
[
  {"op": "sculpt", "name": "Jumper", "position": [0, 0, 0.5], "color": "#E2653A", "shapes": [{"form": "Ball", "at": [0, 0, 0], "size": [1, 0.9, 1]}, {"form": "Ball", "at": [0, 0, 0.35], "size": [0.7, 0.7, 0.6]}]},
  {"op": "animate", "object": "Jumper", "length": 2.4, "looped": true, "joint": [0, 0, 0], "keys": [
    {"time": 0},
    {"time": 0.3, "scale": [1.16, 1.16, 0.74], "ease": "Quad", "way": "Out"},
    {"time": 0.42, "scale": [0.9, 0.9, 1.23], "ease": "Quad", "way": "Out"},
    {"time": 0.91, "move": [0, 0, 1.2], "turn": [0, 0, 90], "ease": "Quad", "way": "In"},
    {"time": 1.4, "scale": [0.92, 0.92, 1.18], "turn": [0, 0, 180], "ease": "Quad", "way": "Out"},
    {"time": 1.48, "scale": [1.22, 1.22, 0.67], "turn": [0, 0, 180]},
    {"time": 1.75, "scale": [0.97, 0.97, 1.06], "turn": [0, 0, 180]},
    {"time": 2.0, "turn": [0, 0, 180], "ease": "Hold"},
    {"time": 2.4, "turn": [0, 0, 180]}
  ]}
]
```

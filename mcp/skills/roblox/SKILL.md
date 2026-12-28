---
name: roblox
description: Models, maps, cars and effects made for Roblox Studio: sizes in studs, part counts, exports and scripts.
---
# For Roblox

1. Size: a Roblox character is about 5 studs tall, and one meter is about 3.57 studs. Doors are 7 to 8 high and 4 to 5 wide, a storey 12 to 14, a road lane 14, a jump clears about 7 studs up. Ask which scale the user wants, build in studs from the start and say so.
2. Limits: one mesh can hold up to 20,000 triangles, so split big ones. Aim for 500 to 3,000 on a prop, 5,000 to 10,000 on a character, and 10,000 to 60,000 on a car made of several meshes.
3. Join parts that share a material and never move on their own. Keep doors, wheels, lids and anything a script touches apart, with clear names and a sensible joint.
4. Export: File, Export. GLB with Import 3D in Studio keeps colors, textures and animation. RBXM opens straight in Studio as parts and meshes. Effects export as particle emitters.
5. After importing: anchor what stands still, turn CanCollide off for small detail, set CollisionFidelity to Box for simple things and to PreciseConvexDecomposition only for what people walk through.
6. Maps: spawns 5 studs above the ground, no gaps a foot can get stuck in, steps up to 2 studs, and a floor below the map that brings back whoever falls.
7. Cars: build it, use the car op, test with drive, then roblox_car for the script. Give the user the script and the steps.
8. Phones run Roblox too. Share meshes, keep lights few, and stay far below the limits.
9. Don't copy logos, brands or other games' characters. Make your own.

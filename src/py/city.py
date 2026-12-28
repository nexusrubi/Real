import bpy
import random

# Take out the cube a new project starts with
if "Cube" in bpy.data.objects:
    bpy.data.objects.remove(bpy.data.objects["Cube"])

random.seed(7)
glass = bpy.data.materials.new("Glass")
glass.diffuse_color = (0.25, 0.45, 0.7, 1)
stone = bpy.data.materials.new("Stone")
stone.diffuse_color = (0.6, 0.58, 0.55, 1)

for x in range(5):
    for y in range(5):
        high = random.uniform(1, 6)
        bpy.ops.mesh.primitive_cube_add(size=1, location=(x * 2 - 4, y * 2 - 4, high / 2))
        house = bpy.context.object
        house.name = f"Building {x}-{y}"
        house.scale = (1.3, 1.3, high)
        house.data.materials.append(random.choice([glass, stone]))

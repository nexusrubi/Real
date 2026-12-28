import bpy
from math import radians

# Take out the cube a new project starts with
if "Cube" in bpy.data.objects:
    bpy.data.objects.remove(bpy.data.objects["Cube"])

floors = 30
for i in range(floors):
    k = 1 - i / floors * 0.6
    bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, i * 0.3 + 0.15), rotation=(0, 0, radians(i * 5)))
    floor = bpy.context.object
    floor.name = f"Floor {i + 1}"
    floor.scale = (3 * k, 3 * k, 0.24)

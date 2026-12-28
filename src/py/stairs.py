import bpy
from math import sin, cos, radians

# Take out the cube a new project starts with
if "Cube" in bpy.data.objects:
    bpy.data.objects.remove(bpy.data.objects["Cube"])

# Change these and run it again
steps = 24
rise = 0.2
wide = 1.6

for i in range(steps):
    a = radians(i * 15)
    bpy.ops.mesh.primitive_cube_add(size=1, location=(cos(a) * 1.1, sin(a) * 1.1, i * rise + 0.1), rotation=(0, 0, a))
    step = bpy.context.object
    step.name = f"Step {i + 1}"
    step.scale = (wide, 0.45, 0.1)

bpy.ops.mesh.primitive_cylinder_add(radius=0.3, depth=steps * rise + 1, location=(0, 0, (steps * rise + 1) / 2))
bpy.context.object.name = "Pole"

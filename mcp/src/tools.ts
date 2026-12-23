// What Claude can do in Real. The app checks every value again before using it.
const vec = (d: string) => ({ type: "array", items: { type: "number" }, minItems: 3, maxItems: 3, description: d });
const str = (d: string) => ({ type: "string", description: d });
const num = (d: string) => ({ type: "number", description: d });

const step = {
  type: "object",
  required: ["op"],
  additionalProperties: false,
  properties: {
    op: {
      type: "string",
      enum: ["mesh", "outline", "lathe", "pipe", "add", "text", "edit", "faces", "modifier", "boolean", "duplicate", "delete"],
      description:
        "mesh: your own vertices and faces, the main way to build. outline: draw a flat outline with points and give it thickness, for walls, blades, panels and logos. " +
        "lathe: spin a profile around the up axis, for vases, wheels, barrels and columns. pipe: a round tube along a path of vertices, for cables, limbs, handles and branches. " +
        "add: a plain primitive, only for something that really is one or as a cutter for boolean. text: 3D letters. edit: move, resize or recolor an object. " +
        "faces: change the faces of an object that point one way. modifier: add a non-destructive modifier. " +
        "boolean: cut, join or intersect with another object. duplicate: copy an object. delete: remove an object.",
    },
    object: str("The object to act on, by name. Needed by every op that changes an existing object."),
    name: str("Name for the new object, or a new name when editing."),
    shape: { type: "string", enum: ["Cube", "UvSphere", "IcoSphere", "Cylinder", "Cone", "Torus", "Plane", "Circle", "Grid", "Wedge", "CornerWedge", "Pyramid", "Tube", "Capsule", "Stairs", "Arch", "Gear", "Path"], description: "For add." },
    segments: { type: "integer", description: "Roundness for add, lathe and pipe, or the number of steps, teeth or cells." },
    rings: { type: "integer", description: "For add: second detail setting on spheres, toruses and grids." },
    inner: num("For add: inner radius of a Tube, Torus, Arch or Gear, or top radius of a Cone, from 0 to 0.98."),
    text: str("For text: what it says."),
    vertices: { type: "array", items: { type: "array", items: { type: "number" }, minItems: 3, maxItems: 3 }, description: "For mesh: the points. For pipe: the path it follows." },
    points: { type: "array", items: { type: "array", items: { type: "number" }, minItems: 2, maxItems: 2 }, description: "For outline: corners [x, y] in order, never crossing itself. It lies flat and gets thicker upward, so use rotation to stand it up. For lathe: [radius, height] pairs from one end to the other." },
    radius: num("For pipe."),
    faces: { type: "array", items: { type: "array", items: { type: "integer" }, minItems: 3 }, description: "For mesh: vertex numbers from 0, counter-clockwise seen from outside." },
    position: vec("Center of the object [x, y, z]. For duplicate: where the copy goes."),
    rotation: vec("Turn around x, y, z in degrees."),
    size: vec("Full width, depth and height [x, y, z] before rotation."),
    color: str("Hex color such as #C0392B."),
    metallic: num("0 to 1."),
    roughness: num("0 is mirror-smooth, 1 is matte."),
    glow: num("Light given off, 0 and up."),
    opacity: num("0 to 1."),
    smooth: { type: "boolean", description: "Smooth or flat shading." },
    visible: { type: "boolean" },
    side: { type: "string", enum: ["top", "bottom", "left", "right", "front", "back", "all"], description: "For faces: which faces, by the way they point in the object's own space." },
    action: { type: "string", enum: ["extrude", "scale", "inset", "bevel", "subdivide", "delete"], description: "For faces." },
    amount: num("For faces: distance to extrude, how much to scale (0.5 is half), or width of the inset or bevel. For outline: the thickness."),
    far_only: { type: "boolean", description: "For faces: only the outermost faces on that side, such as the tip you just extruded." },
    modifier: { type: "string", enum: ["Subsurf", "Mirror", "Array", "RadialArray", "Solidify", "Bevel", "Decimate", "Remesh", "Smooth", "SimpleDeform", "Displace", "Cast", "Wireframe", "Skin", "Screw", "Triangulate", "Weld"], description: "For modifier." },
    settings: {
      type: "object",
      description:
        "For modifier; anything left out keeps its default. Subsurf {levels}. Mirror {axis:[bool,bool,bool]}. Array {count, offset:[x,y,z], relative}. RadialArray {count, axis:0|1|2, angle}. " +
        "Solidify {thickness}. Bevel {width, segs, angle}. Decimate {ratio}. Remesh {res}. Smooth {factor, iters}. SimpleDeform {kind:Twist|Bend|Taper|Stretch, axis, amount}. " +
        "Displace {strength, scale, seed}. Cast {factor}. Wireframe {thickness}. Skin {radius, sides, smooth}. Screw {angle, steps, height}. Weld {dist}.",
    },
    with: str("For boolean: the other object. It is used up."),
    how: { type: "string", enum: ["subtract", "union", "intersect"], description: "For boolean." },
  },
};

export const TOOLS = [
  {
    name: "get_scene",
    title: "Read the scene",
    description: "List every object in the open Real project with its name, position, rotation, size, color, modifiers and face count.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "build",
    title: "Build",
    description:
      "Add and change objects in Real. Give all the steps for one idea together: they run in order and undo as one. If a step fails, nothing is changed and the reply names the step. " +
      "Model real meshes: one object can be extruded, scaled, inset, beveled and cut many times. Take a screenshot afterwards, look at it critically, and refine.",
    inputSchema: { type: "object", required: ["steps"], properties: { steps: { type: "array", minItems: 1, maxItems: 200, items: step } }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "screenshot",
    title: "See the 3D view",
    description: "Take a picture of the 3D view. Choosing a view other than current moves the user's camera and frames the whole scene.",
    inputSchema: { type: "object", properties: { view: { type: "string", enum: ["current", "corner", "front", "back", "left", "right", "top"], default: "current" } }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "undo",
    title: "Undo",
    description: "Undo the last change in Real. It may be one the user made, so only use it right after your own build.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
];

export const INSTRUCTIONS =
  "Real is a 3D modeling app running on the user's computer. Z is up, the front faces -Y, and right is +X. The floor is at z = 0, and positions are object centers, so a 2-unit cube resting on the floor sits at z = 1. " +
  "Call get_scene before changing an existing scene.\n\n" +
  "Build like a skilled 3D modeler. Do not assemble things out of stacked primitives such as cubes, spheres and cylinders. That looks crude, and users have asked for real modeling. Instead:\n" +
  "1. Plan the silhouette, real proportions and separate parts first.\n" +
  "2. Make each part a real mesh: use mesh for custom forms, outline for anything with a drawn shape, lathe for anything round, and pipe for limbs, cables and handles.\n" +
  "3. Shape it with faces: extrude, then scale the new end (far_only) to taper, and repeat to grow necks, legs, roofs and blades. Inset then extrude inward for windows, panels and sockets.\n" +
  "4. Cut openings with boolean, and round hard edges with a small Bevel modifier. Use Subsurf for organic forms, Mirror for symmetry, Array for repeats and Solidify for thin shells.\n" +
  "5. Add the small details that sell it: trims, seams, frames, bolts and thickness on edges, each with its own color and roughness.\n" +
  "6. Take screenshots from several views and fix what looks wrong: gaps, floating parts, wrong scale and flat or blocky areas. Do at least two rounds.\n" +
  "Use add only for something that really is a plain primitive, or as a cutter for boolean.";

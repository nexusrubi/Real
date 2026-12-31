// What a connected AI (ChatGPT, Claude, Gemini or any other MCP client) can do in Real. The app checks every value again before using it.
import { LIST, SKILLS } from "./skills";

const vec = (d: string) => ({ type: "array", items: { type: "number" }, minItems: 3, maxItems: 3, description: d });
const str = (d: string) => ({ type: "string", description: d });
const num = (d: string) => ({ type: "number", description: d });

const three = (d: string) => ({ type: "array", items: { type: "number" }, minItems: 3, maxItems: 3, description: d });
const pair = (d: string) => ({ type: "array", items: { type: "number" }, minItems: 2, maxItems: 2, description: d });
const layer = {
  type: "object",
  required: ["name"],
  additionalProperties: false,
  properties: {
    name: str("Name of the layer. Using the name of a layer the effect already has changes only the settings you give."),
    remove: { type: "boolean", description: "Take this layer out." },
    on: { type: "boolean" },
    look: { type: "string", enum: ["Soft", "Spark", "Smoke", "Flame", "Star", "Ring", "Square"], description: "What one particle looks like." },
    source: { type: "string", enum: ["Point", "Disc", "Ring", "Ball", "Box"], description: "The shape particles start from." },
    area: vec("Full width, depth and height of the source."),
    rate: num("Particles a second, nonstop. Up to 500. Set 0 for burst only."),
    burst: { type: "integer", description: "Particles let out all at once on every loop. Up to 1000." },
    delay: num("Seconds into the loop that the burst happens."),
    life: pair("Shortest and longest life in seconds."),
    speed: pair("Slowest and fastest start speed, in units a second."),
    spread: num("Degrees away from straight up: 0 is a beam, 180 is every direction."),
    gravity: num("Upward pull. -9.8 falls like water, a small positive value rises like heat."),
    drag: num("Slows particles down. 0 to 20."),
    swirl: num("Drifting and wandering. 0 to 50, usually below 3."),
    spin: num("Degrees a second."),
    stretch: num("Lengthens particles along their path, for sparks and rain. Usually 0 to 2."),
    size: three("Size at the start, middle and end of life."),
    colors: { type: "array", items: { type: "string" }, minItems: 3, maxItems: 3, description: "Hex colors at the start, middle and end of life." },
    opacity: three("Opacity at the start, middle and end of life, 0 to 1. Start and end at 0 to avoid popping."),
    glow: num("0 covers what is behind it, like smoke. 1 adds light, like fire and magic."),
    vary: num("0 to 1. How much hue differs between particles."),
  },
};

const whole = (d: string) => ({ type: "integer", description: d });
const yes = (d: string) => ({ type: "boolean", description: d });
const TEXTURES = ["Brick", "Stone wall", "Cobblestone", "Concrete", "Asphalt", "Planks", "Wood", "Bark", "Grass", "Dirt", "Sand", "Snow", "Rock", "Marble", "Tiles", "Roof tiles", "Brushed metal", "Rusty metal", "Metal plates", "Fabric", "Leather", "Scales", "Fur", "Water", "Lava", "Camo", "Plaster", "Stucco", "Siding", "White brick", "Concrete blocks", "Sandstone", "Limestone", "Granite", "Terrazzo", "Slate", "Pavement", "Herringbone brick", "Hexagon tiles", "Mosaic", "Checker tiles", "Subway tiles", "Parquet", "Dark wood", "Old planks", "Painted wood", "Plywood", "Bamboo", "Wicker", "Thatch", "Cork", "Birch", "Hedge", "Clover", "Autumn leaves", "Moss", "Mossy rock", "Mud", "Gravel", "Cracked earth", "Ice", "Obsidian", "Crystal", "Coral", "Gold", "Copper", "Steel", "Diamond plate", "Corrugated metal", "Grate", "Chain mail", "Carbon fiber", "Sci-fi panels", "Circuit", "Hazard stripes", "Rubber", "Solar panel", "Windows", "Linen", "Denim", "Knit", "Carpet", "Plaid", "Wallpaper", "Quilted leather", "Paper", "Cardboard", "Skin", "Snake skin", "Crocodile", "Zebra", "Tiger", "Leopard", "Giraffe", "Cow", "Feathers", "Honeycomb", "Night sky", "Clouds", "Slime", "Magma rock"];
const EFFECTS = ["Fire", "Smoke", "Explosion", "Sparks", "Magic", "Portal", "Aura", "Fountain", "Rain", "Snow", "Fireflies", "Confetti"];
const VIEWS = ["corner", "front", "right", "back corner", "back", "left", "top", "low"];
/** One lump of the mesh engine. */
const lump = {
  type: "object", additionalProperties: false,
  properties: {
    form: { type: "string", enum: ["Ball", "Limb", "Box", "Cylinder", "Ring"], description: "Limb runs from at to to, with a radius at each end. Ring is a doughnut lying flat." },
    how: { type: "string", enum: ["Add", "Cut", "Keep", "Paint"], description: "Add melts it on, Cut carves it out, Keep leaves only what is inside it. Paint changes nothing but the color inside it: bellies, socks, stripes, spots, lips, eye patches." },
    at: vec("Its center, or where a limb starts."), to: vec("Where a limb ends."),
    size: vec("Full width, depth and height of a Ball, Box or Cylinder."), rotation: vec("Degrees around x, y, z."),
    radius: num("Of a limb's start, or of a ring."), end_radius: num("Of a limb's end, or a ring's tube."),
    blend: num("How far this one melts into the rest. Leave out to use the step's blend, 0 for a crisp edge."),
    round: num("Rounds the edges of a Box or Cylinder."), mirror: yes("Also make it on the other side of x = 0."),
    color: str("Hex color. Colors run softly into each other over one skin. Up to 10 in one sculpt."), fur: num("Length of the fur here, times the step's fur. 0 for noses, pads and lips, 0.4 for faces and legs, 1.5 for manes and tails."),
  },
};
const section = { type: "object", required: ["at", "size"], additionalProperties: false, properties: { at: vec("Middle of this cross section."), size: pair("Its full width and height."), round: num("0 is a square, 1 an oval, in between a rounded box."), turn: num("Degrees turned about the way the body runs.") } };
const paint = {
  type: "object", required: ["kind"], additionalProperties: false,
  properties: {
    kind: { type: "string", enum: ["Noise", "Grain", "Cells", "Cracks", "Bricks", "BrickTone", "Tiles", "TileTone", "Stripes", "Dots", "Speckle", "Weave", "Scales", "Rings", "Veins", "Fill", "Hex", "HexTone", "Chevron", "ChevronTone", "Check", "Scratch"], description: "Noise is clouds. Grain is long fibres. Cells gives each stone its own tone and Cracks draws the gaps between them; Bricks and BrickTone, and Tiles and TileTone, pair up the same way with the same scale and seed. Scratch is thin scrapes." },
    color: str("Hex color."), scale: pair("Repeats across and up, 1 to 64."), opacity: num("0 to 1."), cover: num("0 to 1, how much of the surface it covers."), sharp: num("0 is a soft edge, 1 a hard one."), warp: num("0 to 1, how much it wobbles."), height: num("Lit as if raised above 0 or sunken below, about -2 to 2."), seed: whole("Another number gives another layout."),
  },
};

/** One line makes a finished thing. Kept short: every connected AI pays for this on each message. */
const MAKE =
  "Ready-made things for around the main one (Real 1.1 or newer): real.make(thing, at, turn, ...) in python, or a make step in build. at is (x, y) or (x, y, z), turn in degrees, fronts face -Y. " +
  "Cars with doors, lamps, glass and a full interior: make('sedan|coupe|sports|hatch|suv|offroad|pickup|van', at, turn, color=, rim=, inside=, black_roof=) gives {'body', 'wheels'}. wheel(at, radius, width, turn, rim=, style='sport|offroad'), cabin(at, length, width, height, rows, color, sport=), seat, dashboard, steering_wheel. " +
  "house(at, turn, width, depth, floors, wall='brick|stone|plaster|wood|concrete', roof='#hex', porch, chimneys), shop(at, turn, width, floors, wall, style=0-2, escape, tank), street(length, at, turn, lanes), street_lamp, bench, hydrant, bin, fence(points, height, 'iron|wood|picket'), hedge(a, b), " +
  "tree(at, height, 'oak|birch|pine|palm|dead', 'green|dark|autumn|blossom', seed), rock(at, size, seed, moss=), grass((x0, y0, x1, y1), ground, count, height, keep, flowers=), terrain(size, ground, texture), path(points, width, ground), " +
  "room((w, d, h), at, wall, floor), sofa(at, turn, length, color), chair, table(at, turn, (w, d, h), round=), shelf, books(at, length), lamp(at, height), plant, crate, barrel, well. ground is a height or your ground(x, y). real.copy(object, at, turn) repeats one, real.spread(objects, area, count, ground, gap=) scatters them. " +
  "For a vehicle of your own shape: s = real.on(body), then real.headlight(s, body, outline, '-Y', 'led|projector|truck|round'), real.taillight(s, body, outline, '+Y'), real.grille(s, body, outline, '-Y', 'bars|upright|mesh|honeycomb'), real.pocket for any lined opening, real.arch(body, wheel middle, radius, side=1 or -1). They cut in with real depth: never lay flat shapes on for lamps, grilles or wheels, and always give it a cabin.";

const step = {
  type: "object",
  required: ["op"],
  additionalProperties: false,
  properties: {
    op: {
      type: "string",
      enum: ["mesh", "outline", "lathe", "pipe", "add", "text", "edit", "faces", "modifier", "boolean", "duplicate", "delete", "sculpt", "loft", "sweep", "along", "scatter", "texture", "effect", "rig", "act", "attach", "animate", "motion", "follow", "car", "drive", "light", "lighting", "make"],
      description:
        "make: a finished thing with all its detail, such as a car, wheel, house, tree or sofa; give thing and options. " +
        "mesh: your own vertices and faces, the main way to build. outline: draw a flat outline with points and give it thickness, for walls, blades, panels and logos. " +
        "lathe: spin a profile around the up axis, for vases, wheels, barrels and columns. pipe: a round tube along a path of vertices, for cables, limbs, handles and branches. " +
        "add: a plain primitive, only for something that really is one or as a cutter for boolean. text: 3D letters. edit: move, resize or recolor an object. " +
        "faces: change the faces of an object that point one way. modifier: add a non-destructive modifier. " +
        "boolean: cut, join or intersect with another object. duplicate: copy an object. delete: remove an object. " +
        "effect: a particle effect such as fire, smoke or magic, made from a preset, layers or both. Give object to change an existing one. " +
        "sculpt: the mesh engine. Melts and carves shapes into one smooth skin, for creatures, characters, rocks, trees and anything organic. loft: a smooth body through cross sections, for hulls, cars, wings and limbs. " +
        "sweep: draws the outline in points along a path of vertices, for rails, roads, trims, frames and tracks. along: copies of an object evenly along a path, for sleepers, posts, steps and fences. " +
        "scatter: copies of an object all over the surface of on, for grass, trees, rocks and rivets. texture: a painted surface from a preset, your own paint layers or both. " +
        "rig: puts bones into a sculpted body so it bends like a real animal or person. act: makes a rigged or attached body walk, run, breathe, attack or roar with feet that stay on the ground. The reply says when each foot lands. motion: a ready motion on an object. follow: carry an object along a path, nose first. Its front, -Y, points ahead. " +
        "attach: make a part follow another, like a hand on an arm, and set the joint it turns around. animate: give an object keyframes, replacing any it had. " +
        "car: makes a finished vehicle drivable, with a real spring and shock at every wheel. Give the body as object, wheels, and opens for a hood, doors or tailgate. Loose parts join the wheel or body they sit on by themselves. After it the user can press Drive in Real and steer it. " +
        "drive: a test drive of that car as animation, with the wheels, springs, body roll, engine and suspension sound worked out for real. act picks the course. car and drive need Real 1.0.9. " +
        "light: a lamp or spotlight. Give object to change an existing one. lighting: the sun, time of day, shadows and baseplate.",
    },
    thing: str("For make: sedan, coupe, sports, hatch, suv, offroad, pickup, van, wheel, cabin, seat, dashboard, steering_wheel, house, shop, street, street_lamp, bench, tree, rock, room, sofa, table, chair, shelf, lamp, plant and more."),
    options: { type: "object", description: "For make: such as {\"at\": [0, 0], \"turn\": 90, \"color\": \"#8f1518\"}." },
    object: str("The object to act on, by name. Needed by every op that changes an existing object."),
    name: str("Name for the new object, or a new name when editing."),
    shape: { type: "string", enum: ["Cube", "UvSphere", "IcoSphere", "Cylinder", "Cone", "Torus", "Plane", "Circle", "Grid", "Wedge", "CornerWedge", "Pyramid", "Tube", "Capsule", "Stairs", "Arch", "Gear", "Path"], description: "For add." },
    segments: { type: "integer", description: "Roundness for add, lathe and pipe, or the number of steps, teeth or cells." },
    rings: { type: "integer", description: "For add: second detail setting on spheres, toruses and grids." },
    inner: num("For add: inner radius of a Tube, Torus, Arch or Gear, or top radius of a Cone, from 0 to 0.98."),
    text: str("For text: what it says."),
    vertices: { type: "array", items: { type: "array", items: { type: "number" }, minItems: 3, maxItems: 3 }, description: "For mesh: the points. For pipe, sweep, along and follow: the path, through every point given." },
    points: { type: "array", items: { type: "array", items: { type: "number" }, minItems: 2, maxItems: 2 }, description: "For outline: corners [x, y] in order, never crossing itself. It lies flat and gets thicker upward, so use rotation to stand it up. For lathe: [radius, height] pairs from one end to the other. For sweep: the cross section, [right, up] from the path." },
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
    amount: num("For faces: distance to extrude, how much to scale (0.5 is half), or width of the inset or bevel. For outline: the thickness. For motion: how far in units, or degrees for Swing and Wave."),
    far_only: { type: "boolean", description: "For faces: only the outermost faces on that side, such as the tip you just extruded." },
    modifier: { type: "string", enum: ["Subsurf", "Mirror", "Array", "RadialArray", "Solidify", "Bevel", "Decimate", "Remesh", "Smooth", "SimpleDeform", "Displace", "Cast", "Wireframe", "Skin", "Screw", "Triangulate", "Weld"], description: "For modifier." },
    settings: {
      type: "object",
      description:
        "For car: {speed: top speed in units a second, 45 by default; power: 0.55; springs: bounces a second, 1 soft to 3 racing, 1.5; shocks: 0.32; travel: 0.42 of the wheel radius; steer: 32 degrees; grip: 1.05; drive: all|front|rear}. For modifier; anything left out keeps its default. Subsurf {levels}. Mirror {axis:[bool,bool,bool]}. Array {count, offset:[x,y,z], relative}. RadialArray {count, axis:0|1|2, angle}. " +
        "Solidify {thickness}. Bevel {width, segs, angle}. Decimate {ratio}. Remesh {res}. Smooth {factor, iters}. SimpleDeform {kind:Twist|Bend|Taper|Stretch, axis, amount}. " +
        "Displace {strength, scale, seed}. Cast {factor}. Wireframe {thickness}. Skin {radius, sides, smooth}. Screw {angle, steps, height}. Weld {dist}.",
    },
    preset: { type: "string", enum: [...new Set([...EFFECTS, ...TEXTURES, "None"])], description: `For effect, what to start from: ${EFFECTS.join(", ")}. On an existing effect it replaces its layers. For texture: ${TEXTURES.join(", ")}, or None to take it off.` },
    layers: { type: "array", items: layer, maxItems: 20, description: "For effect: layers to add or change, up to 8 in one effect. They are played together." },
    length: num("For effect: seconds before bursts repeat. For animate: length of the whole animation in seconds, shared by every object, 2 by default."),
    scale: num("For effect: overall scale, 1 by default."),
    keys: {
      type: "array",
      maxItems: 1000,
      description: "For animate: keyframes. Everything in them is measured from where the object normally is, so a key with only a time is its normal pose.",
      items: {
        type: "object",
        required: ["time"],
        additionalProperties: false,
        properties: {
          time: num("Seconds from the start, 0 to 120."),
          move: vec("How far it has moved, along the scene's x, y and z."),
          turn: vec("Degrees turned around the scene's x, y and z axes, about its joint. Less than 180 from one key to the next."),
          scale: vec("Times its normal size, such as [1.2, 1.2, 0.8] for a squash."),
          ease: { type: "string", enum: ["Linear", "Sine", "Quad", "Cubic", "Expo", "Back", "Bounce", "Elastic", "Hold"], description: "How it goes from this key to the next. Sine by default." },
          way: { type: "string", enum: ["In", "Out", "InOut"], description: "In starts slowly, Out ends slowly. InOut by default." },
        },
      },
    },
    looped: { type: "boolean", description: "For animate: whether the whole animation repeats." },
    to: str("For attach: the object to follow, or an empty string to let go."),
    joint: vec("For attach, animate, motion and follow: the point in the scene the part turns around, such as the shoulder for an arm. Measured in the normal pose."),
    bones: { type: "array", maxItems: 80, description: "For rig: the skeleton, each bone from the joint it turns at to its other end. Name them for what they are, such as Thigh back L, Shin back L, Foot back L, Neck, Head, Jaw, Tail 1. Or give to instead, for clothes and armor that move with a body that has bones.", items: { type: "object", required: ["name", "from", "to"], additionalProperties: false, properties: { name: str("Its name."), from: vec("The joint it turns at."), to: vec("Its other end."), parent: str("The bone it hangs from."), thickness: num("How thick the body is around it.") } } },
    act: { type: "string", enum: ["Walk", "Run", "Trot", "Idle", "Jump", "Fly", "Swim", "Attack", "Wave", "Roar", "bumps", "jump", "slalom", "circle", "launch"], description: "For act, the ones with a capital. For drive, the course: bumps, jump, slalom, circle or launch, which is full throttle and then hard braking." }, distance: num("For act: how far it goes, so the feet match the ground."), direction: vec("For act: which way, [0, -1, 0] by default."),
    light: { type: "string", enum: ["Point", "Spot"], description: "For light. Spots shine straight down until rotated." },
    brightness: num("For light: 0 to 100, usually 1 to 5."),
    range: num("For light: how far it reaches."),
    angle: num("For light: width of a spot's cone in degrees."),
    time_of_day: num("For lighting: hour from 0 to 24. 14 is a bright afternoon, 17.6 sunset, 22 night."),
    sun: num("For lighting: sun strength, 1 is normal."),
    shadows: { type: "boolean", description: "For lighting." },
    baseplate: { type: "boolean", description: "For lighting: show the checkered floor at z = 0. It is only a backdrop and isn't exported." },
    shapes: { type: "array", items: lump, maxItems: 200, description: "For sculpt: worked through in order, so cut after adding." },
    blend: num("For sculpt: how far shapes melt together, 0.1 by default. About a third of the thinner part looks natural."),
    detail: whole("For sculpt: cells along its longest side, 80 by default. 40 is chunky, 150 fine."),
    bumps: num("For sculpt: height of natural lumps all over, 0 by default."), bump_size: num("For sculpt: how wide those lumps are."),
    seed: whole("For sculpt and scatter: another number gives another result."),
    fur: num("For sculpt: length of real fur all over, such as 0.08 on a 1.5-unit animal. None by default."), scales: num("For sculpt: size of overlapping reptile scales all over. None by default."), comb: vec("For sculpt: the way the fur lies, backward and down by default."), soft: num("For sculpt: distance over which colors run into each other."),
    sections: { type: "array", items: section, minItems: 2, maxItems: 200, description: "For loft, from one end to the other." },
    closed: yes("For sweep, along, follow and loft: the path runs back into its start, such as a track."),
    curved: yes("For sweep, along, follow and loft: smooth through the points, on by default. Turn it off for straight runs with corners."),
    twist: num("For sweep: degrees it turns along the way."), taper: num("For sweep: size at the end, 1 is unchanged."),
    on: str("For scatter: the object whose surface to cover."), count: whole("For along and scatter: how many copies, up to 5000. They become one object. For sculpt: how many hairs, up to 30000, worked out by default."),
    sizes: pair("For scatter: smallest and biggest, times the original. [0.8, 1.2] by default."), spacing: num("For scatter: closest two may be."),
    upright: yes("For along and scatter: always stand straight up instead of leaning with the path or surface."), steep: num("For scatter: steepest slope covered in degrees, 60 by default. 180 covers undersides too."),
    paint: { type: "array", items: paint, maxItems: 12, description: "For texture: layers painted over the base or preset, in order." }, base: str("For texture: hex color under everything."), repeat: num("For texture: real size of one repeat in units."),
    wheels: { type: "array", items: { type: "string" }, minItems: 3, maxItems: 12, description: "For car: the wheels by name, each one whole wheel or its tire. Rims, discs and nuts inside it follow it." },
    opens: { type: "array", maxItems: 12, items: { type: "object", required: ["object", "turn"], additionalProperties: false, properties: { object: str("The part that swings open. Attach what sits on it to it first."), turn: vec("Degrees around x, y and z when open. A hood hinged at the windshield is about [-54, 0, 0]."), joint: vec("Where its hinge is in the scene.") } }, description: "For car: the parts that open." },
    motion: { type: "string", enum: ["Spin", "Bob", "Sway", "Swing", "Pulse", "Shake", "Bounce", "Wave", "PopIn", "DropIn", "FadeOut"], description: "For motion. All loop cleanly except PopIn, DropIn and FadeOut. Bob, Sway, Bounce and DropIn move along axis; Spin, Swing and Wave turn around it at the joint." },
    axis: vec("For motion: the scene's direction it moves along or turns around, up by default."), times: whole("For motion: how many turns, beats or bounces between start and end."),
    offset: num("For motion: 0 to 1, how far into the cycle it starts. Give neighbours different ones so they don't move in lockstep."),
    start: num("For motion and follow: seconds."), end: num("For motion and follow: seconds. The end of the animation by default."),
    face: yes("For follow: turn with the path, on by default."), coast: yes("For follow: gain speed downhill and lose it uphill, like a roller coaster."),
    with: str("For boolean: the other object. It is used up."),
    how: { type: "string", enum: ["subtract", "union", "intersect"], description: "For boolean." },
  },
};

const soundLayer = {
  type: "object", required: ["name"], additionalProperties: false,
  properties: {
    name: str("Using the name of a layer it already has changes only the settings you give."), remove: yes("Take this layer out."), on: { type: "boolean" },
    recording: str("Title of a real recording from find_sounds."), start: num("Seconds into the recording to begin."), speed: num("How fast it plays. Slower is also deeper and bigger: 0.5 turns a dog into a beast."), muffle: num("0 to 1, as if behind a wall or far away."), reverse: yes("Play it backwards."),
    at: num("Seconds in when it starts."), length: num("Seconds it lasts."), volume: num("0 to 1. Keep footsteps and small things below 0.4."), pan: pair("Left -1 to right 1, at the start and end, for things that pass by."),
    repeat: whole("How many times it happens."), gap: num("Seconds between repeats."), uneven: num("0 to 1. Real things are never perfectly regular, so keep it above 0.1."),
  },
};
const none = { type: "object", properties: {}, additionalProperties: false };
const nameOf = (d: string) => str(d);

export const TOOLS = [
  {
    name: "get_scene",
    title: "Read the scene",
    description: "What is in the open project. With object, all about the objects with that name.",
    inputSchema: { type: "object", properties: { object: nameOf("Only this one, in full.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "python",
    title: "Model with Python",
    description:
      "The best way to build. Blender's Python inside Real: bpy, bmesh, mathutils, math, plus real, which saves most of the typing.\n" + MAKE +
      "\nimport real: shaping tools, each gives a Blender object. mat(hex, metallic, roughness, glow, alpha, texture=, repeat=), box(name, size, at, mat, bevel), plate(name, outline, thickness, axis, at, mat), lathe(name, [[r, h]...], mat, at, axis), sweep(name, path, radius or profile, mat), loft(name, sections, mat, mirror), sheet(name, f(u, v), nu, nv, thickness, mat), body(name, guide lines, mat) for cars and hulls, sculpt(name, shapes, mat) for living things, copies(name, object, places), picture(area) cuts a logo, words or a surface out of the reference, on(object) for panels, seams, bolts, letters and stickers of such pictures on a surface, join, mirror, around, lighting(time_of_day=, baseplate=). " +
      "Open skills with python first: it has every argument.\n" +
      "One script per model. The reply shows it from several sides, next to the reference, and lists mistakes. To change something send edit with only the bits to replace, never the whole script again.",
    inputSchema: { type: "object", properties: { code: str("The whole script."), edit: { type: "array", minItems: 1, maxItems: 60, items: { type: "object", required: ["find", "replace"], additionalProperties: false, properties: { find: str("Text that is in the last script exactly once."), replace: str("What takes its place. To add parts, find a line and give it back with new lines after it.") } }, description: "Instead of code: changes to the last script." }, look: yes("Set false to skip the picture and check.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "skills",
    title: "Open a skill",
    description: `Short guides on how professionals work: ${[...SKILLS.keys()].join(", ")}. Also python, the full reference of the real module. Open the one or two that fit before building anything detailed. With ops you get the fields of build steps instead.`,
    inputSchema: { type: "object", properties: { names: { type: "array", minItems: 1, maxItems: 3, items: { type: "string" }, description: "Leave it out for the list." }, ops: { type: "array", maxItems: 6, items: { type: "string" }, description: "Build ops, such as effect or rig." }, example: yes("Also a long worked example in code, about 4000 tokens.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "proportions",
    title: "Real measurements",
    description: "Real measurements of cars, people, animals, furniture and buildings. With compare it says what in the scene is too long or too high.",
    inputSchema: { type: "object", required: ["thing"], properties: { thing: str("Such as pickup, sedan, sports car, suv, person, horse, chair or house."), compare: yes("Measure the scene against it.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "blueprint",
    title: "See a blueprint",
    description: "Drawings of the sides and top to scale with the size of every part. Only when proportions look off.",
    inputSchema: { type: "object", properties: { object: nameOf("Only this object.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "build",
    title: "Build",
    description:
      "Small changes, and what python has no words for: effects, rigs, lamps, cars. Steps run in order and undo as one. Ops: " + step.properties.op.enum.join(", ") + ". " +
      "Most take object, name, position, rotation (degrees), size, color, metallic, roughness, glow, opacity. texture takes preset and repeat, light takes light, brightness, range, lighting takes time_of_day, effect takes preset and scale. " +
      "Before using another op for the first time, ask skills for it with ops, which gives its fields.",
    inputSchema: { type: "object", required: ["steps"], properties: { steps: { type: "array", minItems: 1, maxItems: 200, items: { type: "object", required: ["op"], properties: { op: { type: "string", enum: step.properties.op.enum } } } }, look: yes("Set false to skip the picture and check, when more builds follow at once.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "screenshot",
    title: "See the 3D view",
    description: "A picture of what the user sees. Give time to stop animations and effects at that moment.",
    inputSchema: { type: "object", properties: { view: { type: "string", enum: ["current", "corner", "front", "back", "left", "right", "top"], default: "current" }, time: num("Seconds into the animation or effects, such as 0.3 for the peak of an explosion. Pauses them there.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "look_around",
    title: "Look from all sides",
    description: "Look at the scene from other sides, or from exactly where you like with from and at. The user's view doesn't move. python and build already answer with a picture, so use this only when you need another angle.",
    inputSchema: { type: "object", properties: { views: { type: "array", items: { type: "string", enum: VIEWS }, maxItems: 9, description: "Six useful sides by default. Give one for a bigger picture." }, object: nameOf("Fill the picture with this object."), from: vec("Where the camera stands. Give at too."), at: vec("What it looks at."), time: num("Seconds into the animation and effects.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "script",
    title: "Build with a script",
    description: "Like build, but a short Rhai program calls step(#{ op: \"add\", ... }) up to 5000 times. python is usually better.",
    inputSchema: { type: "object", required: ["code"], properties: { code: str("The program."), look: yes("Set false to skip the picture and check in the reply.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "check_model",
    title: "Check for mistakes",
    description: "Lists parts that float and meshes with holes. python and build already do this.",
    inputSchema: none,
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "roblox_car",
    title: "Get the car's Roblox code",
    description: "The Luau script that makes the car in the scene drive in Roblox. Use the car op first. Give the user all of it: export the car as GLB, import it in Studio, put the script inside the model, press Play.",
    inputSchema: none,
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "find_sounds",
    title: "Find real sounds",
    description: "Searches real recordings by plain words, such as boots on gravel. Use the titles in sound.",
    inputSchema: { type: "object", required: ["words"], properties: { words: str("One to three plain words.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: true },
  },
  {
    name: "sound",
    title: "Make a sound effect",
    description: "Make or change a sound from real recordings, one or several layered. Call find_sounds first. plays puts it into the animation at those seconds. The fields of a layer: name, recording, start, speed, volume, muffle, reverse, remove, and more in skills sound.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("The sound's name. An existing name changes that sound."), recording: str("The main recording, by title or by a few words for it."), layers: { type: "array", items: { type: "object", required: ["name"] }, maxItems: 16 }, start: num("Seconds into the recording to begin."), speed: num("How fast the recording plays. Slower is deeper."), length: num("Seconds, up to 30."), volume: num("0 to 1."), room: num("0 to 1, how much echo is heard."), space: num("0 is a small room, 1 a huge hall or valley."), looped: yes("Runs on without a seam, for engines, rain and wind."), plays: { type: "array", items: { type: "number" }, maxItems: 200, description: "Seconds in the animation when it plays. An empty list takes it out." }, remove: yes("Delete the sound.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "record_video",
    title: "Record a video",
    description:
      "Film the scene with its animation, effects and sounds as an MP4 for the user, and see moments from it yourself. It films from the user's view, a named view, or a camera of your own that can move from from/at to to_from/to_at or circle with orbit. Filming takes a while: if the reply says it is still going, call again with check.",
    inputSchema: { type: "object", properties: { length: num("Seconds, 0.3 to 30. The whole animation by default."), start: num("Seconds into the animation to begin."), view: { type: "string", enum: ["current", ...VIEWS] }, object: nameOf("Fill the frame with this object."), from: vec("Where the camera stands."), at: vec("What it looks at."), to_from: vec("Where the camera ends up."), to_at: vec("What it looks at in the end."), orbit: num("Degrees the camera circles, 360 for once around. 0 stays still."), shape: { type: "string", enum: ["wide", "tall", "square"] }, sound: { type: "boolean", default: true }, chase: nameOf("The camera travels along with this object, such as a car's body."), check: yes("Get the video you started earlier.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "add_reference",
    title: "Add a reference",
    description: "Pin a picture, GIF or MP4/MOV video in the studio to work from, and see it. Give url, which must lead straight to the file and not to a page about it, or data for a small picture you have. Videos on sites like YouTube can't be opened.",
    inputSchema: { type: "object", properties: { url: str("https address of the file, up to 25 MB."), data: str("The picture itself in base64."), name: str("What to call it.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: true },
  },
  {
    name: "see_reference",
    title: "See a reference",
    description: "Look at a picture or video pinned in the studio, by you or by the user. With area you see a part of it large, with lines at known places, to read small things and to cut them out. A video comes as a sheet of moments; give start and end to look closely at one movement.",
    inputSchema: { type: "object", properties: { name: str("The newest one by default."), area: { type: "array", items: { type: "number" }, minItems: 4, maxItems: 4, description: "Left, top, right, bottom, 0 to 1 from the top left." }, start: num("Seconds."), end: num("Seconds."), remove: yes("Unpin it.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "library",
    title: "Browse what is ready-made",
    description: "Lists every texture, sound, effect and motion preset. Give kind and name to see all layers of one, a good start for making your own.",
    inputSchema: { type: "object", properties: { kind: { type: "string", enum: ["all", "textures", "sounds", "effects"] }, name: str("One preset.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "undo",
    title: "Undo",
    description: "Undo the last change in Real. It may be one the user made, so only use it right after your own build.",
    inputSchema: { type: "object", properties: {}, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "redo",
    title: "Redo",
    description: "Bring back what was just undone.",
    inputSchema: none,
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
];

/** The fields of build steps, read out of the schema above. */
export function ops(l: string[]): string {
  const P = step.properties as Record<string, any>, all: string[] = P.op.enum, about = String(P.op.description);
  const text = (v: any): string => [v.enum?.join("|"), v.type === "array" && v.items?.properties ? `list of {${Object.entries(v.items.properties).map(([k, x]) => `${k}: ${text(x)}`).join("; ")}}` : "", v.description ?? (v.enum ? "" : v.type)].filter(Boolean).join(". ");
  const out = l.map((op) => {
    if (!all.includes(op)) return `There is no op called ${op}. There are: ${all.join(", ")}.`;
    const what = new RegExp(`(?:^|\\. )${op}: (.*?)(?=\\. [a-z]+: |$)`).exec(about)?.[1] ?? "";
    const own = Object.entries(P).filter(([k, v]) => { const m = [...String(v.description ?? "").matchAll(/(?:^|\. )For ([a-z, ]+?)[:.]/g)]; return k !== "op" && (m.length ? m.some((x) => new RegExp(`\\b${op}\\b`).test(x[1])) : k === op || (op === "effect" && k === "layers")); });
    return `${op}: ${what}\n${own.map(([k, v]) => `- ${k}: ${text(v)}`).join("\n")}`;
  });
  return out.join("\n\n");
}
/** The whole real module. Only for those who ask. */
export const PYTHON = MAKE + "\n\n" +
"The best way to build anything detailed: Blender's Python, run inside Real. bpy, bmesh, mathutils and math work as in Blender: meshes, curves, text, materials with Principled BSDF, all usual modifiers and operators, booleans, keyframes. A whole car, house or machine of hundreds of parts fits in one script, and the user watches it grow part by part.\n" +
      "import real adds shaping tools that save most of the typing. They return ordinary Blender objects:\n" +
      "real.mat('#7a1020', metallic, roughness, glow, alpha). Give it, or a hex color, as material below.\n" +
      "Textures, from Real 1.0.10: real.mat('#ffffff', texture='Brick', repeat=1.35, along='X', vary=True). The color tints the preset, repeat is how many units one picture covers, along turns the grain, and vary gives each loose piece another part of it. Or base='#8d8878' and layers=[...] as in the texture op. Use them on every large surface.\n" +
      "real.copies(name, object, places, materials), from Real 1.0.10: thousands of copies in one light mesh, for leaves, coins, grass, tiles. A place is (x, y, z), or ((x, y, z), degrees, scale, number of the material).\n" +
      "real.loft(name, sections, material, mirror=True): a skin over cross sections, each a list of [x, y, z]. With mirror they are only the +X half from bottom middle to top middle. For bodies, hulls, wings, bottles, limbs.\n" +
      "real.body(name, lines, material, along, across, creases, shape): the best start for a car, boat or helmet. One seamless smooth skin drawn with 6 to 9 guide lines, from the sill up to the roof. Each line runs from the middle of the front (x = 0) around the +X side to the middle of the back, all with the same number of points. creases are the numbers of lines that stay sharp, shape(p) can bulge it for fenders.\n" +
      "s = real.on(body), then s.split(body, outline, side, name, gap, depth, material, sink): cuts a door, hood, tailgate or window out of the skin and gives it back as its own part that follows the same curve, with a real gap. Needs Real 1.0.9, like real.body.\n" +
      "real.sheet(name, f, across, along, thickness, material): f(u, v) gives [x, y, z] for 0 to 1. For bent sheet metal, hoods, cloth, terrain. real.rib(t, start, end) is a soft step to press ribs and domes into it.\n" +
      "real.sweep(name, path, profile, material, closed): profile is a radius, a function of 0 to 1 for tapering, or [right, up] points. For pipes, hoses, horns, rails, trims, gutters.\n" +
      "real.lathe(name, [[radius, height], ...], material, at, axis): rims, tires, lamps, columns, knobs.\n" +
      "real.plate(name, outline, thickness, axis, at, material, bevel, holes). Outlines are [x, y] for Z, [x, z] for Y, [y, z] for X. real.rect(w, h, radius, at), real.circle(r, at) and real.curve(points, steps, closed) draw them.\n" +
      "real.cut(object, outline or object, axis, (from, to), at, material): a clean hole.\n" +
      "s = real.on(body, ...) lays details onto a finished, curved surface: s.panel(outline, side, lift, sink, material, name) for lamps, windows, badges and hatches, s.seam(points, side, width, material) for door gaps, s.trim(points, side, radius, material) for raised strips, s.bolts(points, side, size, material), s.letters(text, at, side, size, material), s.at(u, v, side). side is '-Y' for the front with [x, z] points, '+X' or '-X' with [y, z], '+Z' with [x, y].\n" +
      "real.box(name, size, at, material, bevel, turn), real.blob(name, size, at, material, power) for cushions, real.mirror(objects) for the other side, real.around(object, count, center, axis), real.join(name, objects), real.follow([(y, width), ...], y) for smooth widths and heights along a body, real.proportions('pickup')['size'] for real measurements.\n" +
      "The reply has a picture, sizes, mistakes, what print wrote, and, once real.proportions was used, what differs from the real thing. To fix or add something, don't send the script again: give edit with the bits to replace in the last one, and it runs again in place of what it made. It has no files, network or packages, and stops after a minute.\n" +
      "From a reference picture, from Real 1.1.1: p = real.picture(area=(left, top, right, bottom), ref=None, corners=None, clear='auto', ink=None, tile=False). Places go from 0 to 1 from the picture's top left; find them with see_reference and area, which draws lines at known places. Leave a little plain background around the logo or words. clear='auto' takes the background away, 'around' keeps holes filled, for badges, '#hex' takes one color away, None keeps the rectangle, for plates and posters. ink='#ffffff' makes plain lettering one clean color. corners=[top left, top right, bottom right, bottom left] straightens what is seen at an angle, with aspect for its true width through height. p.aspect and p.color tell about it.\n" +
      "s.sticker(p, at, width, side, turn=0, around=None, roughness=.45) lays it flat onto the surface s = real.on(...), curves and all, the right way round on every side. at is its middle as for panels. Take s from all the parts it runs across, such as body and doors. real.mat(picture=p) puts it over a whole object, and real.mat(picture=real.picture(area, tile=True), repeat=.6) covers one with a pattern such as camouflage or cloth. real.picture_color(x, y) is the color of a spot, for paint.";

// Every word here is sent again with every message of every chat, so nothing is said twice. But it decides how well AIs build: a version that only asked for few calls made them build much worse.
export const INSTRUCTIONS =
  "Real is a 3D modeling app on the user's device. Z is up, the front faces -Y, right is +X, the floor is z = 0. Users want models that look professional and like the real thing. Quality comes first; save words, not detail: think silently, don't repeat code in the chat, send large scripts and then small edits.\n" +
  "How to build:\n" +
  "1. If there is a reference (see_reference), study it: count, measure and compare lengths in it. Read off its angles, where things start and end, its colors with real.picture_color. A photo wins over what you remember. If the scene isn't empty and the user means something in it, call get_scene.\n" +
  "2. For anything detailed open the skill that fits and python with the skills tool once, and get proportions for a real thing. Put its measurements as constants at the top of the script.\n" +
  "3. Shape the main thing yourself, in one seamless body with the right outline from the side, front and top: real.body or loft for vehicles and hulls, real.sculpt of 25 to 80 shapes for living things, then rig and act. real.make is for things around it, or when the user asks for just any car or tree. Never pass a ready-made one off as what they asked for, and never stack cubes, spheres and cylinders.\n" +
  "4. Build from the inside out: what carries it, what moves it, what people use, then the skin, then what is fixed to it. Split doors, lids and windows out of the skin so gaps are real. Give lamps, grilles and vents depth. Bevel edges, give sheets thickness. 100 to 400 parts for a vehicle, machine or building.\n" +
  "5. Every large surface gets its own material with the right roughness, and a texture where the real one has grain. Keep it clean: no dirt, rust or mud unless asked.\n" +
  "6. Words, logos, plates, stickers and patterns come from the reference itself (Real 1.1.1 or newer; ask the user to update an older one): see_reference with area to find them, real.picture to cut them out, real.on(body).sticker to lay them on, real.mat(picture=...) for a surface. Without a reference, use letters. A picture that is only in the chat can't be cut: ask the user to add it in Real under View, Add reference.\n" +
  "7. Every reply shows it from several sides, next to the reference. Compare honestly, name the three worst differences, outline and proportions before details, and fix them with edit. Do at least two such rounds on anything detailed, with one look_around close up on the part people look at most, and stop when nothing big is wrong. A simple thing needs one.\n" +
  "Fire, smoke and magic: the effect op, never meshes. A vehicle gets the car op when it is done. End with a sentence or two on what you made and what isn't right yet.";

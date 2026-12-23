// What a connected AI (ChatGPT, Claude, Gemini or any other MCP client) can do in Real. The app checks every value again before using it.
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
const TEXTURES = ["Brick", "Stone wall", "Cobblestone", "Concrete", "Asphalt", "Planks", "Wood", "Bark", "Grass", "Dirt", "Sand", "Snow", "Rock", "Marble", "Tiles", "Roof tiles", "Brushed metal", "Rusty metal", "Metal plates", "Fabric", "Leather", "Scales", "Fur", "Water", "Lava", "Camo"];
const SOUNDS = ["Explosion", "Gunshot", "Thunder", "Fire", "Rain", "Wind", "Splash", "Stream", "Footsteps", "Door", "Wood knock", "Metal clang", "Sword", "Glass break", "Rock fall", "Whoosh", "Car engine", "Helicopter", "Train", "Roller coaster", "Roar", "Drum", "Bell", "Machine"];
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
    kind: { type: "string", enum: ["Noise", "Grain", "Cells", "Cracks", "Bricks", "BrickTone", "Tiles", "TileTone", "Stripes", "Dots", "Speckle", "Weave", "Scales", "Rings", "Veins", "Fill"], description: "Noise is clouds. Grain is long fibres. Cells gives each stone its own tone and Cracks draws the gaps between them; Bricks and BrickTone, and Tiles and TileTone, pair up the same way with the same scale and seed." },
    color: str("Hex color."), scale: pair("Repeats across and up, 1 to 64."), opacity: num("0 to 1."), cover: num("0 to 1, how much of the surface it covers."), sharp: num("0 is a soft edge, 1 a hard one."), warp: num("0 to 1, how much it wobbles."), height: num("Lit as if raised above 0 or sunken below, about -2 to 2."), seed: whole("Another number gives another layout."),
  },
};

const step = {
  type: "object",
  required: ["op"],
  additionalProperties: false,
  properties: {
    op: {
      type: "string",
      enum: ["mesh", "outline", "lathe", "pipe", "add", "text", "edit", "faces", "modifier", "boolean", "duplicate", "delete", "sculpt", "loft", "sweep", "along", "scatter", "texture", "effect", "attach", "animate", "motion", "follow", "light", "lighting"],
      description:
        "mesh: your own vertices and faces, the main way to build. outline: draw a flat outline with points and give it thickness, for walls, blades, panels and logos. " +
        "lathe: spin a profile around the up axis, for vases, wheels, barrels and columns. pipe: a round tube along a path of vertices, for cables, limbs, handles and branches. " +
        "add: a plain primitive, only for something that really is one or as a cutter for boolean. text: 3D letters. edit: move, resize or recolor an object. " +
        "faces: change the faces of an object that point one way. modifier: add a non-destructive modifier. " +
        "boolean: cut, join or intersect with another object. duplicate: copy an object. delete: remove an object. " +
        "effect: a particle effect such as fire, smoke or magic, made from a preset, layers or both. Give object to change an existing one. " +
        "sculpt: the mesh engine. Melts and carves shapes into one smooth skin, for creatures, characters, rocks, trees and anything organic. loft: a smooth body through cross sections, for hulls, cars, wings and limbs. " +
        "sweep: draws the outline in points along a path of vertices, for rails, roads, trims, frames and tracks. along: copies of an object evenly along a path, for sleepers, posts, steps and fences. " +
        "scatter: copies of an object all over the surface of on, for grass, trees, rocks and rivets. texture: a painted surface from a preset, your own paint layers or both. " +
        "motion: a ready motion on an object. follow: carry an object along a path, nose first. Its front, -Y, points ahead. " +
        "attach: make a part follow another, like a hand on an arm, and set the joint it turns around. animate: give an object keyframes, replacing any it had. " +
        "light: a lamp or spotlight. Give object to change an existing one. lighting: the sun, time of day, shadows and baseplate.",
    },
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
        "For modifier; anything left out keeps its default. Subsurf {levels}. Mirror {axis:[bool,bool,bool]}. Array {count, offset:[x,y,z], relative}. RadialArray {count, axis:0|1|2, angle}. " +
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
    fur: num("For sculpt: length of real fur all over, such as 0.08 on a 1.5-unit animal. None by default."), comb: vec("For sculpt: the way the fur lies, backward and down by default."), soft: num("For sculpt: distance over which colors run into each other."),
    sections: { type: "array", items: section, minItems: 2, maxItems: 200, description: "For loft, from one end to the other." },
    closed: yes("For sweep, along, follow and loft: the path runs back into its start, such as a track."),
    curved: yes("For sweep, along, follow and loft: smooth through the points, on by default. Turn it off for straight runs with corners."),
    twist: num("For sweep: degrees it turns along the way."), taper: num("For sweep: size at the end, 1 is unchanged."),
    on: str("For scatter: the object whose surface to cover."), count: whole("For along and scatter: how many copies, up to 5000. They become one object. For sculpt: how many hairs, up to 30000, worked out by default."),
    sizes: pair("For scatter: smallest and biggest, times the original. [0.8, 1.2] by default."), spacing: num("For scatter: closest two may be."),
    upright: yes("For along and scatter: always stand straight up instead of leaning with the path or surface."), steep: num("For scatter: steepest slope covered in degrees, 60 by default. 180 covers undersides too."),
    paint: { type: "array", items: paint, maxItems: 12, description: "For texture: layers painted over the base or preset, in order." }, base: str("For texture: hex color under everything."), repeat: num("For texture: real size of one repeat in units."),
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
    kind: { type: "string", enum: ["Impact", "Air", "Blast", "Crackle", "Water", "Engine", "Growl", "Scrape"], description: "What makes the sound. Impact: something struck, ringing like its material. Air: wind, whooshes, breath. Blast: a pressure wave with a boiling tail. Crackle: many tiny snaps, as in fire, gravel and debris. Water: drops and bubbles. Engine: a motor firing. Growl: an animal's throat. Scrape: two surfaces rubbing." },
    material: { type: "string", enum: ["Wood", "Metal", "Glass", "Stone", "Plastic", "Drum", "Dirt"], description: "For Impact and Scrape." },
    at: num("Seconds in when it starts."), length: num("Seconds it lasts."), volume: num("0 to 1."),
    pitch: pair("Hertz at the start and end. For Impact the lowest tone of the body: about 80 for something big, 400 small, 2000 tiny. For Air the middle of the noise. For Engine firings a second, 15 to 200."),
    attack: num("0 to 1, share of the length spent fading in. 0 is a hard hit."), fade: num("How quickly it dies away, 0.3 slow to 3 quick."),
    bright: num("0 dull and far to 1 sharp and near."), rough: num("0 clean to 1 dirty and unsteady."),
    repeat: whole("How many times it happens."), gap: num("Seconds between repeats."), uneven: num("0 to 1. Real things are never perfectly regular, so keep it above 0.1."),
    density: num("Snaps or drops a second, for Crackle and Water."), pan: pair("Left -1 to right 1, at the start and end, for things that pass by."),
  },
};
const none = { type: "object", properties: {}, additionalProperties: false };
const nameOf = (d: string) => str(d);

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
      "Model real meshes: one object can be extruded, scaled, inset, beveled and cut many times. The reply already holds a picture from two sides and lists floating parts and holes, so there is no need to ask for them. Send big batches: one detailed build is much faster than many small ones.",
    inputSchema: { type: "object", required: ["steps"], properties: { steps: { type: "array", minItems: 1, maxItems: 200, items: step }, look: yes("Set false to skip the picture and check, when more builds follow at once.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "screenshot",
    title: "See the 3D view",
    description: "Take a picture of the 3D view. Choosing a view other than current moves the user's camera and frames the whole scene. Give time to freeze animations and particle effects at that moment.",
    inputSchema: { type: "object", properties: { view: { type: "string", enum: ["current", "corner", "front", "back", "left", "right", "top"], default: "current" }, time: num("Seconds into the animation or effects, such as 0.3 for the peak of an explosion. Pauses them there.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "look_around",
    title: "Look from all sides",
    description: "See the model from several sides in one picture, or from exactly where you like with from and at. The user's own view doesn't move. The best way to check your work.",
    inputSchema: { type: "object", properties: { views: { type: "array", items: { type: "string", enum: VIEWS }, maxItems: 9, description: "Six useful sides by default. Give one for a bigger picture." }, object: nameOf("Fill the picture with this object."), from: vec("Where the camera stands. Give at too."), at: vec("What it looks at."), time: num("Seconds into the animation and effects.") }, additionalProperties: false },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "script",
    title: "Build with a script",
    description:
      "Run a short program that makes building steps, for anything with maths, repetition or thousands of parts: spiral stairs, coaster tracks, cities, gears, forests, choreography. The language is Rhai, close to JavaScript. " +
      "Call step(#{ op: \"add\", shape: \"Cube\", position: [x, y, z] }) with exactly the fields a build step takes, up to 5000 times. Maps start with #{ and text can hold values as `Post ${i}`. " +
      "There is let, if, while, loop, for i in 0..10, fn, arrays with push and len, and sin, cos, tan, sqrt, abs, floor, PI(), rad(degrees), deg(radians), lerp(a, b, t), rand(), rand(a, b), seed(n) and print. Angles for sin and cos are in radians. scene holds what get_scene gives. Functions can't see variables outside them and get copies of what they are given, so have them return what they make: parts += leg(0.2). " +
      "Whole-number division drops the rest, so write 1.0 / 3. All steps run at the end, in order, and undo as one; if anything fails nothing changes. Put many repeated parts into one mesh, or use along and scatter, instead of thousands of objects.",
    inputSchema: { type: "object", required: ["code"], properties: { code: str("The program."), look: yes("Set false to skip the picture and check in the reply.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: true, openWorldHint: false },
  },
  {
    name: "check_model",
    title: "Check for mistakes",
    description: "Measures the model and lists parts that float without touching anything, with the gap and the nearest part, and meshes with holes or turned inside out. Run it after building and fix what it finds, since small gaps are hard to see in pictures.",
    inputSchema: none,
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  {
    name: "sound",
    title: "Make a sound effect",
    description:
      "Make or change a realistic sound effect, worked out from how real things sound: struck materials, moving air, engines, water, fire, throats and rooms. Start from a preset, layers of your own or both. The user hears it, and the reply measures its loudness and tone over time so you can judge it. " +
      "Give plays to put it into the animation. It is also heard in recorded videos.",
    inputSchema: { type: "object", required: ["name"], properties: { name: str("The sound's name. An existing name changes that sound."), preset: { type: "string", enum: SOUNDS }, layers: { type: "array", items: soundLayer, maxItems: 16 }, length: num("Seconds, up to 30."), volume: num("0 to 1."), room: num("0 to 1, how much echo is heard."), space: num("0 is a small room, 1 a huge hall or valley."), looped: yes("Runs on without a seam, for engines, rain and wind."), seed: whole("Another number gives another take."), plays: { type: "array", items: { type: "number" }, maxItems: 200, description: "Seconds in the animation when it plays, such as each footfall. An empty list takes it out." }, remove: yes("Delete the sound.") }, additionalProperties: false },
    annotations: { readOnlyHint: false, destructiveHint: false, openWorldHint: false },
  },
  {
    name: "record_video",
    title: "Record a video",
    description:
      "Film the scene with its animation, effects and sounds as an MP4 for the user, and see moments from it yourself. It films from the user's view, a named view, or a camera of your own that can move from from/at to to_from/to_at or circle with orbit. Filming takes a while: if the reply says it is still going, call again with check.",
    inputSchema: { type: "object", properties: { length: num("Seconds, 0.3 to 30. The whole animation by default."), start: num("Seconds into the animation to begin."), view: { type: "string", enum: ["current", ...VIEWS] }, object: nameOf("Fill the frame with this object."), from: vec("Where the camera stands."), at: vec("What it looks at."), to_from: vec("Where the camera ends up."), to_at: vec("What it looks at in the end."), orbit: num("Degrees the camera circles, 360 for once around. 0 stays still."), shape: { type: "string", enum: ["wide", "tall", "square"] }, sound: { type: "boolean", default: true }, check: yes("Get the video you started earlier.") }, additionalProperties: false },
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
    description: "Look at a picture or video pinned in the studio, by you or by the user. A video comes as a sheet of moments; give start and end to look closely at one movement.",
    inputSchema: { type: "object", properties: { name: str("The newest one by default."), start: num("Seconds."), end: num("Seconds."), remove: yes("Unpin it.") }, additionalProperties: false },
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

export const INSTRUCTIONS =
  "Real is a 3D modeling app running on the user's computer. Z is up, the front faces -Y, and right is +X. The floor is at z = 0, and positions are object centers, so a 2-unit cube resting on the floor sits at z = 1. " +
  "Call get_scene before changing an existing scene.\n\n" +
  "Build like a skilled 3D modeler. Do not assemble things out of stacked primitives such as cubes, spheres and cylinders. That looks crude, and users have asked for real modeling. Instead:\n" +
  "1. Plan the silhouette, real proportions and separate parts first.\n" +
  "2. Make each part a real mesh: sculpt for anything alive or natural, loft for bodies that change shape along their length, outline for anything with a drawn shape, lathe for anything round, sweep and pipe for what follows a path, and mesh for custom forms. Use script when there is maths or repetition.\n" +
  "3. Shape it with faces: extrude, then scale the new end (far_only) to taper, and repeat to grow necks, legs, roofs and blades. Inset then extrude inward for windows, panels and sockets.\n" +
  "4. Cut openings with boolean, and round hard edges with a small Bevel modifier. Use Subsurf for organic forms, Mirror for symmetry, Array for repeats and Solidify for thin shells.\n" +
  "5. Add the small details that sell it: trims, seams, frames, bolts and thickness on edges, and use texture for brick, wood, stone, metal, fabric and ground instead of flat color.\n" +
  "6. Every build and script answers with a picture and a list of mistakes. Fix what looks wrong: gaps, wrong scale, flat or blocky areas, missing detail. Do at least two rounds.\n" +
  "Work fast by planning first and then sending a lot at once: the whole model in one or two large builds, 50 steps or more, then one or two large rounds of detail. Don't build part by part with a look after each. Fewer calls, more in each, and never less detail.\n" +
  "For animals, people and creatures, make the whole body as one sculpt of 25 to 80 shapes: ribcage, belly, hips, neck, skull, muzzle, jaw, cheeks, brow, ears with a Cut inside, and for each leg the thigh or shoulder, lower leg, foot and toes, bent where the real animal bends. Study real anatomy and proportions, turn the head and stagger the legs so it isn't stiff, color it with shape colors and Paint, and give it fur if it has any. Make eyes as separate glossy balls set into sockets with a pupil and a small highlight, and add claws, nose, whiskers and teeth.\n" +
  "If the user or the scene has a reference, call see_reference first and compare your pictures with it.\n" +
  "Use add only for something that really is a plain primitive, or as a cutter for boolean.\n\n" +
  "For fire, smoke, magic, weather, explosions and other VFX, use the effect op. Never model them out of meshes. Work like a VFX artist:\n" +
  "1. Start from the closest preset, then change its layers by name to fit the idea. Presets are about 1 to 3 units across, so set scale to match the scene.\n" +
  "2. Stack layers with different jobs: a bright glowing core, a softer body, fast stretched sparks and slow smoke without glow.\n" +
  "3. Change size, color and opacity over life. Hot things go from pale to saturated to dark, and everything should fade out.\n" +
  "4. Effects point up. Use rotation to aim them, and position to put them at the source, such as the tip of a torch.\n" +
  "5. Take screenshots at several times, such as 0.1, 0.4 and 1, because one moment says little about an effect. After the last picture, run any build step or tell the user to press play.\n" +
  "get_scene lists every effect with all its layers and settings.\n\n" +
  "To animate, work like a character animator:\n" +
  "1. Build moving parts as separate objects. Attach each to the part it hangs from, hand to forearm to upper arm to torso, and give it a joint where it really bends. Moving a part carries everything attached to it.\n" +
  "2. Send all the parts' keys in one build. Start loops and end them on the same pose, so they repeat without a jump.\n" +
  "3. Block the main poses first, then add anticipation before big moves, overshoot after them, and offset the timing of arms, head and tail by a few hundredths of a second so nothing moves in lockstep.\n" +
  "4. Pick easing on purpose: Sine for living things, Quad In for falling, Back or Elastic Out for snappy arrivals, Bounce Out for landing, Linear for wheels and machines.\n" +
  "5. Keep feet on the floor and weight believable. Take screenshots at several times from the side and front, then fix the poses.\n" +
  "6. Use motion for simple loops and arrivals, and follow for anything that travels: trains, cars, birds, cameras' subjects. Then record_video and watch it, since stills hide bad timing.\n\n" +
  "For sound, think of what really makes the noise and layer it: a hit is the strike, the body ringing and bits falling; a car is the engine, the tyres and the wind. Keep some unevenness and a little room. Never make beeps or 8-bit tones. Time sounds to the picture with plays, on the frame something lands.\n\n" +
  "For mood, use lighting for the time of day and light for lamps, torches, screens and spotlights. Up to 8 lights are drawn at once.";

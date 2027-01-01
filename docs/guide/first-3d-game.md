# Your first 3D game

Choose **File > New project** and pick **3D walk**, then press F5: a yard to walk around in,
with gems to find. It runs on the PC, on a PlayStation and on a Nintendo 64. This page builds it again from
an empty `src/main.rv` and an empty level, to show what the parts are. Read [your first game](first-game.md)
before, as entities and systems are the same here.

A project is for 2D or for 3D from its beginning. `kind = "3d"` in `rivet.toml` says so, and the
template has written it there.

## A place to be

What is where is in a level, `levels/yard.level`:

```level
light 0.5 -0.8 0.4 #fff4dc #6e7387
backdrop #96bee6

mesh ground models/ground.mesh
mesh walls models/walls.mesh
mesh crate models/crate.mesh

put ground 0 0 0 behind=3
put walls 0 0 0
put crate -4 0 3 yaw=1000
put crate 5 0 -2 yaw=4000
```

- `light` is a sun: the way it shines, its colour, and the colour of what lies in the shade. `backdrop` is the
  colour of the sky.
- A `mesh` is a solid shape. The first word is what the level calls it.
- `put` places one: `x` to the right, `y` up and `z` away. A unit is about a metre here, but that is up to you.
  `yaw` turns it; 65536 is a full turn.

The program opens it:

```rust
let YARD = level("levels/yard.level");

on start {
    space.open(YARD);
}
```

**What is `behind`?** A PlayStation does not know for each pixel what is in front. It draws whole
faces, the farthest first, by the middle of each. A piece of ground is large, and its middle
can be nearer than the feet of someone on its far half, so that grass would cover the shoes.
`behind=3` sorts the ground as if it were three units farther away. A PC knows it for each pixel, so look at
the game on a PlayStation too.

You need not write this. Open the level with a double click in the explorer: in
[its editor](ide.md#a-level-in-space) you put crates where you click. It writes the same file and
leaves your comments alone.

## Walking

```rust
let EYES: fix = 1.5;
let KNEE: fix = 0.4;

let mut feet: vec = vec(0.0, 0.0, -7.0);

system walk {
    if pad.left { camera.yaw -= 360; }
    if pad.right { camera.yaw += 360; }
    let mut step = vec(0.0, 0.0, 0.0);
    if pad.up { step.z = 0.08; }
    if pad.down { step.z = -0.06; }
    let way = step.turned(camera.yaw);
    let knees = space.slide(feet + vec(0.0, KNEE, 0.0), way, 0.7, 1.2);
    feet = vec(knees.x, (feet.y - 0.12).max(space.floor(knees)), knees.z);
    camera.at = feet + vec(0.0, EYES, 0.0);
}
```

- A `vec` is three numbers in one, `x`, `y` and `z`.
- `camera.at` is where the picture is seen from, and `camera.yaw` where it looks. Angles begin again
  after a full turn by themselves. `camera.pitch` looks down.
- `step` is straight ahead, and `turned` turns it to where the camera looks.
- `space.slide` goes that way and stops at walls and crates, or slides along them. It looks at what is
  between the knees and the eyes, so that whatever is lower is a step one can take.
- `space.floor` is how high the ground is under the knees. Who is above it falls a little in every frame.
- **Keep some distance.** What is nearer to the camera than half a unit is not drawn, and you
  would look through a wall. The 0.7 in `slide` is enough.

So there can be more than flat ground. The template has a terrace and a ramp that leads up to it:

```level
mesh terrace models/terrace.mesh
mesh ramp models/ramp.mesh

put terrace 7 0 7
put ramp 7 0 3
```

## Things in the yard

What does something is a *thing*: an entity that a function of yours makes, where the level says.

```rust
let TREE = texture("gfx/tree.png");

struct Tree;

@place(TREE, 0, high) fn tree(at: vec, high: fix = 4.0) -> Entity {
    spawn(Pos { at: at }, Board { texture: TREE, size: high }, Tree)
}
```

```level
thing tree 0.5 0 6.5 high=4.5
thing tree -6.5 0 -4 high=3.5
thing tree -6.5 0 6.5
```

- `@place` before a function lets levels name it. Its first value is the place, and the level can give the others.
- A tree of faces would be costly and still look bare. A **board** is a flat picture that
  always faces the camera and stands on its `Pos`, `size` units high. That is right for trees,
  flames, coins and most characters of the time. `texture("gfx/fire.png", 16, 32)` is a
  picture with frames of that size, and `frame` in `Board` says which one is seen.
- Only what is `put` in a level stops anyone. The template keeps you away from the trunks with a few lines of its own.

## Fog

```level
fog 8 24
```

From 8 units on, things take on the colour of the backdrop, and at 24 they are gone. Fog
looks good, and it is also how games of the time could be fast: what is behind it is not
drawn.

## Something to find

```rust
let GEM = mesh("models/gem.obj");

struct Gem;

let mut found: i32 = 0;

@place(GEM) fn gem(at: vec) -> Entity {
    spawn(Pos { at: at }, Turn { }, Model { mesh: GEM }, Gem)
}

system gems {
    for (e: Entity, pos: Pos, turn: mut Turn, Gem) {
        turn.yaw += 500;
        let way = pos.at - feet;
        if way.x.abs() < 0.9 && way.z.abs() < 0.9 {
            e.despawn();
            found += 1;
        }
    }
    screen.number(8, 8, found, 1);
    if found == things.count(YARD, gem) { screen.text(108, 60, "ALL ARE FOUND"); }
}
```

```level
thing gem 0 0.8 0
thing gem 7 2.3 7
```

- Whoever has a `Pos` and a `Model` is drawn, and turned if it has a `Turn` as well.
- Letters go anywhere on the screen, by the pixel, and are there for one frame.

## Models of your own

A double click on `models/crate.mesh` opens it in [the mesh editor](ide.md#a-mesh-of-your-own): drag a point, or
make a new one with **File > New mesh**. It is a text file that is short enough to write by
hand as well, and [the reference](../language.md#meshes) has all of it.

Larger ones come from a program such as Blender or Blockbench.
Export an **OBJ** file into `models`, with its `.mtl` file
beside it, and name it as the gem does. Some hundred faces are a lot. For textures:

- Make pictures of 32x32 or 64x64 with at most 16 colours.
- Textures do not repeat on a face. Cut the face where they should.
- Large faces are fine. **Textures bend** a little on what is close, but only on the PlayStation, where
  BitStudio cuts near faces into pieces while the game runs. The editors show how it looks there.

Whoever moves is a [figure](figures.md), a model in parts, which Blender can write with its movements.

## What next

The Yard at Dusk, in `examples/yard` of BitStudio's repository, makes a whole game of this: the fog closes in, and lights that drift through it are after you. The Keeper's Round, in `examples/keeper`,
has a figure that walks, [sounds that have a place](../language.md#sounds-in-space), a song that grows, and lamps that still
burn the next time. The reference for
all of it is [3D projects](../language.md#3d-projects).

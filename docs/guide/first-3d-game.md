# Your first 3D game

Choose **File > New project** and pick **3D walk**, then press F5: a yard to walk around in,
with a gem to find. It runs on the PC and on a PlayStation. This page builds it again from
an empty `src/main.rv`, to show what the parts are. Read [your first game](first-game.md)
before, as entities and systems are the same here.

A project is for 2D or for 3D from its beginning. `kind = "3d"` in `rivet.toml` says so, and the
template has written it there.

## A place to be

```rust
let GROUND = mesh("models/ground.mesh");
let WALLS = mesh("models/walls.mesh");

on start {
    screen.backdrop(color(150, 190, 230));
    space.light(vec(0.5, -0.8, 0.4), color(255, 244, 220), color(110, 115, 135));
    camera.at = vec(0.0, 1.5, -7.0);
    spawn(Pos { }, Model { mesh: GROUND, behind: 3.0 });
    spawn(Pos { }, Model { mesh: WALLS });
}
```

- `vec` is three numbers in one: `x` to the right, `y` up and `z` away. A unit is about a
  metre here, but that is up to you.
- `Pos` has one, `at`. Where it is left out, it is the middle of the world.
- A `mesh` is a solid shape. Whoever has a `Pos` and a `Model` is drawn.
- `screen.backdrop` is the colour of the sky, and `space.light` a sun: the way it shines, its
  colour, and the colour of what lies in the shade.
- `camera.at` is where the picture is seen from, a metre and a half above the ground.

**What is `behind`?** Neither machine knows for each pixel what is in front. They draw whole
faces, the farthest first, by the middle of each. A piece of ground is large, and its middle
can be nearer than the feet of someone on its far half, so that grass would cover the shoes.
`behind: 3.0` sorts the ground as if it were three units farther away.

## Walking

```rust
struct Solid { half: fix }

fn is_free(at: vec) -> bool {
    if at.x.abs() > 8.3 || at.z.abs() > 8.3 { return false; }
    for (pos: Pos, solid: Solid) {
        let near = solid.half + 0.7;
        if (at.x - pos.at.x).abs() < near && (at.z - pos.at.z).abs() < near { return false; }
    }
    true
}

system walk {
    if pad.left { camera.yaw -= 360; }
    if pad.right { camera.yaw += 360; }
    let mut step = vec(0.0, 0.0, 0.0);
    if pad.up { step.z = 0.08; }
    if pad.down { step.z = -0.06; }
    let way = step.turned(camera.yaw);
    if is_free(camera.at + vec(way.x, 0.0, 0.0)) { camera.at.x += way.x; }
    if is_free(camera.at + vec(0.0, 0.0, way.z)) { camera.at.z += way.z; }
}
```

- `camera.yaw` is where it looks. Angles have 65536 steps for a full turn, and begin again
  after the last by themselves. `camera.pitch` looks down.
- `step` is straight ahead, and `turned` turns it to where the camera looks.
- Nothing stops you from walking through things but your own code. Here all that is solid is
  a square on the ground, which is enough for most yards. The two ways are tried one after the
  other, so that you slide along a wall and do not stick to it.
- **Keep some distance.** What is nearer to the camera than half a unit is not drawn, and you
  would look through a wall. 0.7 is enough.

## Things in the yard

```rust
let CRATE = mesh("models/crate.mesh");
let TREE = texture("gfx/tree.png");

fn tree(x: fix, z: fix, high: fix) {
    spawn(Pos { at: vec(x, 0.0, z) }, Board { texture: TREE, size: high }, Solid { half: 0.2 });
}

on start {
    spawn(
        Pos { at: vec(-4.0, 0.0, 3.0) }, Turn { yaw: 3000 }, Model { mesh: CRATE },
        Solid { half: 1.2 },
    );
    tree(2.5, 5.5, 4.5);
    tree(-6.5, -4.0, 3.5);
    tree(6.5, 6.0, 4.0);
}
```

- `Turn` turns a model by `yaw`, `pitch` and `roll`.
- A tree of faces would be costly and still look bare. A **board** is a flat picture that
  always faces the camera and stands on its `Pos`, `size` units high. That is right for trees,
  flames, coins and most characters of the time. `texture("gfx/fire.png", 16, 32)` is a
  picture with frames of that size, and `frame` in `Board` says which one is seen.

## Fog

```rust
on start {
    space.fog(8.0, 24.0);
}
```

From 8 units on, things take on the colour of the backdrop, and at 24 they are gone. Fog
looks good, and it is also how games of the time could be fast: what is behind it is not
drawn.

## Something to find

```rust
let GEM = mesh("models/gem.obj");

struct Gem;

let mut found: i32 = 0;

on start {
    spawn(Pos { at: vec(0.0, 0.8, 0.0) }, Turn { }, Model { mesh: GEM }, Gem);
}

system gem {
    for (pos: mut Pos, turn: mut Turn, Gem) {
        turn.yaw += 500;
        let way = pos.at - camera.at;
        if way.x.abs() < 0.9 && way.z.abs() < 0.9 {
            found += 1;
            pos.at.x = random(1200) as fix * 0.01 - 6.0;
            pos.at.z = random(1200) as fix * 0.01 - 6.0;
        }
    }
    screen.number(8, 8, found, 3);
}
```

Letters go anywhere on the screen, by the pixel, and are there for one frame.

## Models of your own

`models/crate.mesh` is a text file: open it and move a point. It is short enough to write by
hand, and [the reference](../language.md#meshes) has all of it.

Larger ones come from a program such as Blender or Blockbench.
Export an **OBJ** file into `models`, with its `.mtl` file
beside it, and name it as the gem does. Some hundred faces are a lot. For textures:

- Make pictures of 32x32 or 64x64 with at most 16 colours.
- Textures do not repeat on a face. Cut the face where they should.
- **Textures bend** on a large face that is close, on the PlayStation and just so on the PC.
  Cut what people walk past into pieces of one or two units, as the walls here are.

## What next

The Yard at Dusk, in `examples/yard` of BitStudio's repository, makes a whole game of this: the fog closes in, and lights that drift through it are after you. The reference for
all of it is [3D projects](../language.md#3d-projects).

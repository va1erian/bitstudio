# Pictures and maps

The screen has three layers. At the back is the playfield `back`, before it the playfield
`front`, and before both are the sprites. Behind everything is one colour, the backdrop.

- **Playfields** are grids of tiles, 8 by 8 pixels each. They are for what fills the
  screen: landscapes, walls, text.
- **Sprites** can stand on any pixel. They are for what moves.

## Sprites

```rust
let SHIP = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);

struct Player;

on start {
    spawn(Pos { x: 100.0, y: 150.0 }, Sprite { image: SHIP }, Player);
    draw_sky();
}

system lives {
    // Three small stars in the corner, without entities.
    for i in 0..3 { screen.draw(STAR, 0, 4 + i * 10, 212, 0); }
}
```

An entity with `Pos` and `Sprite` is drawn by itself. `screen.draw` shows a picture for
one frame, which suits lives, cursors and other things that are only there to be seen.

A picture may hold several **frames** of the size given, for a walk or a flame. Change
`frame` of the `Sprite` to step through them:

```text
sprite.frame = (screen.ticks as u8 >> 3) % WALK.frames;
```

`flip: 1` mirrors a sprite sideways, so a hero needs to be painted in one direction only.

An image may use 15 colours and transparency.

## Tiles

```rust
let SKY = tiles("gfx/sky.png");

fn draw_sky() {
    for y in 0..32 {
        for x in 0..64 { back.put(x, y, SKY + random(8)); }
    }
}

system scroll_sky {
    back.scroll(0, -(screen.ticks as i16 >> 1));
}
```

A playfield has 64 by 32 cells, which is more than fits on the screen, and its edges meet.
So a sky can scroll for ever and is drawn only once. **Draw when something changes**, not
in every frame: the picture stays.

`back.get(x, y)` tells what is in a cell. That is how
[walls and floors](../cookbook/platformer.md) are made.

## Maps

Large levels are painted, not programmed. **File > New map** makes a `.map` file, and a
double click opens it in the map editor. In the program:

```text
let BRICKS = tiles("gfx/bricks.png");
let LEVEL = map("maps/level1.map");

front.map(0, 0, LEVEL, BRICKS);     // all of it at once
let tile = LEVEL.at(x, y);          // or one tile's number; -1 is empty
```

A map can also say where things are rather than how they look. Walk through it in `start`
and spawn an enemy wherever tile 7 is.

## Text

```rust
on start {
    front.text(1, 1, "SCORE");
    front.number(7, 1, 1250, 5);
}
```

`front.text` puts each letter in a tile. `front.write` sets letters by the pixel, which
looks better in long texts and costs more. It needs `letters = 100` or so under `[font]` in
`rivet.toml`: see
[letters of their own width](../language.md#letters-of-their-own-width).

## When the pictures do not fit

Consoles have little video memory, and colours come in 4 palettes of 15. The compiler
sorts tiles and colours into them, and tells you when it cannot. Then:

- Use the same few colours in all pictures that are shown together.
- Give each part of the game its own **stage**. The forest and the castle are never on
  the screen at the same time, so each can have all the room for itself:

```text
let FOREST = stage(TREES, WOLF, HERO);
let CASTLE = stage(WALLS, GUARD, HERO);
```

[Emberfall](../../examples/emberfall) has large painted scenes thanks to stages. The rules
are in [the language](../language.md#assets).

**Go on:** [a world larger than the screen](../cookbook/camera.md).

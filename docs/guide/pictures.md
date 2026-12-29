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

## What stands in a level

Enemies, coins and doors are placed in the map editor too. Say in the code what there is to
place: a function that takes a place in the level and makes an entity, with `@place` before it.

```text
struct Coin { x: i16, y: i16 }
struct Torch { x: i16, y: i16, height: i16 }

@place(COIN, 0, -4, -4)
fn coin(x: i16, y: i16) -> Entity {
    spawn(Coin { x: x, y: y })
}

@place(again, FIRE, 0, -8, -16)
fn torch(x: i16, y: i16, height: i16 = 2) -> Entity {
    spawn(Torch { x: x, y: y, height: height })
}
```

In the parentheses is what the editor shows: the image, its frame, and where it is from the
place. `again` is how long it lives; more on that below.

Save, and the map editor lists `coin` and `torch` under its tool **Things** (T):

- **Click** to place what is chosen in the list. It lands on the grid that is set below.
- **Drag** a thing to move it, or use the arrow keys. **Delete** takes it away.
- **Right-click** one to place more like it, with the same values.
- The fields are the values of the code. One left as it is follows the code when that changes.

Then tell the program which level it is, and where the camera is:

```text
on start { things.open(LEVEL); }

system look {
    things.look(camera_x, camera_y);
    for (coin: Coin) { screen.draw(COIN, 0, coin.x - camera_x - 4, coin.y - camera_y - 4, 0); }
}
```

That is all. A torch out of sight is not there: it costs no time and no sprite, and is made
when the camera comes near. How long a thing lives is up to you, in the code or for one of
them in the editor:

| | |
|---|---|
| **near** | there while it is near the camera. A coin that was taken stays away |
| **again** | the same, but back the next time: an enemy that returns |
| **always** | there as long as the level is: a boss, or a villager who walks far |

The tool **Camera** (C) shows it. Drag the screen over the level, or move it with the arrow
keys: what is dimmed is not there, and the status bar counts the rest. The outer frame is how
far **near** goes. If something appears in plain sight, make it larger.

[Tether](../../examples/tether) places 46 things and never has more than a few at once. The
rules are in [Things in a level](../language.md#things-in-a-level).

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

## Finer colours where there are more

A Super Nintendo and the PC show up to 165 colours at a time, and a Mega Drive 60. Draw a picture for the Mega
Drive first, and then give the others one of their own beside it:

```text
gfx/forest.png            for the Mega Drive, and for all that have no other
gfx/forest.snes.pc.png    for the Super Nintendo and the PC
```

Nothing changes in the program: it names `gfx/forest.png`, and each machine takes its own. Both pictures have the
same size and the same things in the same places, so maps and numbers of tiles fit both. In the finer one,

- put a colour between two others where the first has a pattern of dots;
- keep to 15 colours in each square of 8 by 8 pixels, and in each `image`;
- see that nothing gets flat: where dots go and no colour takes their place, light and shade go too. Then the
  picture has too many hues for its 15 colours, and needs dots again or a palette with fewer others;
- let tiles that are the same in the one be the same in the other, or it takes more video memory.

Look at the other machine with the choice of machines at the top of the app; a picture that you
open is checked against the limits of the machine that has it. [All rules](../language.md#files-for-a-machine).

[Emberfall](../../examples/emberfall) has both of nearly all its pictures. Here is
[the same road in the mountains](../images/fine_colours.png) on a Mega Drive and on a Super Nintendo.

## When the pictures do not fit

Consoles have little video memory, and colours come in palettes of 15: a Mega Drive has 4, and a
Super Nintendo 7 for tiles and 4 for images. The compiler
sorts tiles and colours into them, and tells you when it cannot. Then:

- Use the same few colours in all pictures that are shown together.
- Give each part of the game its own **stage**. The forest and the castle are never on
  the screen at the same time, so each can have all the room for itself:

```text
let FOREST = stage(TREES, WOLF, HERO);
let CASTLE = stage(WALLS, GUARD, HERO);
```

- Say how many different frames of an image are on the screen at once, if it has many. The
  hero may have 28, but is seen in one of them, so room for two is plenty:

```text
let HERO = image("gfx/hero.png", 24, 32, 2);
```

`rivet size`, or [**Memory**](ide.md#how-big-the-game-is) in the app, lists the pictures
that take the most room.

[Emberfall](../../examples/emberfall) has large scenes thanks to stages. The rules
are in [the language](../language.md#assets).

**Go on:** [a world larger than the screen](../cookbook/camera.md).

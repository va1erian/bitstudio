# Collisions: walls and floors

A hero runs, jumps and lands on platforms. Unlike a coin, a wall does not vanish when
it is touched: it has to stop the hero, exactly at its edge.

## The level is the map

There is no list of walls. The playfield already knows where they are, so the program
asks it: a cell that is not `blank` is solid.

```rust
fn tile_at(pixel: fix) -> i16 {
    (pixel as i16) >> 3
}

fn blocked(x: fix, y: fix) -> bool {
    // A bit less than 16, so that a box beside a wall is not in it.
    let right = tile_at(x + 15.9);
    let bottom = tile_at(y + 15.9);
    for ty in tile_at(y)..=bottom {
        for tx in tile_at(x)..=right {
            if back.get(tx, ty) != blank { return true; }
        }
    }
    false
}
```

`back.get` reads what `put`, `fill` and `map` wrote. A tile is 8 pixels wide, so `>> 3`
turns pixels into tiles; it is a division by 8 that costs next to nothing. A box of 16
pixels can be in three tiles each way, which is why there are two loops and not only a
look at the corners.

In a game with a painted level, some tiles are only for the eye. Then load two maps,
one for the picture and one that says what is solid, and ask `SOLID.at(tx, ty)`
instead. It is -1 where a map is empty.

## One direction after the other

The order is what makes it work: first sideways, then up or down, and each only if the
new place is free.

```rust
if !blocked(pos.x + hero.dx, pos.y) { pos.x += hero.dx; }

let y = pos.y + hero.dy;

if !blocked(pos.x, y) {
    pos.y = y;
    if hero.air < LATE { hero.air += 1; }
} else {
    if hero.dy > 0.0 {
        pos.y = floor_under(y);
        hero.air = 0;
    }
    hero.dy = 0.0;
}
```

If both moved at once, a hero who walks against a wall while falling would stick to it,
because the place is taken and nothing says by what. One after the other, the wall
stops the walk and not the fall.

On landing, the hero is put exactly on top of the tile:

```rust
fn floor_under(y: fix) -> fix {
    (tile_at(y + 15.9) * 8 - 16) as fix
}
```

Without this they would stop a little above the ground, at a different height each
time.

`FALL` limits the speed. Below 8 pixels a frame, nothing can fall through a floor that
is one tile thick.

## A jump that feels right

With gravity alone, a jump is correct and unpleasant. Two small lies help:

- **Late jumps count.** `air` is how many frames ago the hero stood on something.
  Whoever presses the button just after the edge still jumps:

```rust
if pad.pressed.a && hero.air < LATE {
    hero.dy = JUMP;
    hero.air = LATE;
}
```

- **The button decides the height.** Letting go on the way up ends most of the rise:

```rust
if !pad.a && hero.dy < -1.5 { hero.dy = -1.5; }
```

## The whole program

```rust
sprite HERO: (16, 16) = "gfx/ship.png";
tiles SKY = "gfx/sky.png";

const WALK: fix = 2.0;
const JUMP: fix = -5.0;
const GRAVITY: fix = 0.25;
const FALL: fix = 6.0;          // below 8, the size of a tile
const LATE: u8 = 6;             // frames in which a jump still counts

component Hero { dx: fix, dy: fix, air: u8 }    // air: frames since the ground

start {
    screen.backdrop(rgb(90, 150, 220));
    let right = screen.width / 8 - 1;
    platform(0, 25, right + 1, 3);
    platform(0, 0, 1, 28);
    platform(right, 0, 1, 28);
    platform(8, 20, 6, 1);
    platform(16, 15, 6, 1);
    platform(24, 20, 5, 1);
    spawn (Pos { x: 40.0, y: 100.0 }, Sprite { image: HERO }, Hero);
}

fn platform(x: i16, y: i16, w: i16, h: i16) {
    back.fill(x, y, w, h, SKY);
}

system run_and_jump {
    for (pos: mut Pos, hero: mut Hero) {
        hero.dx = 0.0;
        if pad.left { hero.dx = -WALK; }
        if pad.right { hero.dx = WALK; }

        if pad.pressed.a && hero.air < LATE {
            hero.dy = JUMP;
            hero.air = LATE;
        }
        // Letting go early makes the jump lower.
        if !pad.a && hero.dy < -1.5 { hero.dy = -1.5; }
        hero.dy = (hero.dy + GRAVITY).min(FALL);

        if !blocked(pos.x + hero.dx, pos.y) { pos.x += hero.dx; }

        let y = pos.y + hero.dy;
        if !blocked(pos.x, y) {
            pos.y = y;
            if hero.air < LATE { hero.air += 1; }
        } else {
            if hero.dy > 0.0 {
                pos.y = floor_under(y);
                hero.air = 0;
            }
            hero.dy = 0.0;
        }
    }
}

// Whether a box of 16x16 pixels at this place is in a solid tile.
fn blocked(x: fix, y: fix) -> bool {
    // A bit less than 16, so that a box beside a wall is not in it.
    let right = tile_at(x + 15.9);
    let bottom = tile_at(y + 15.9);
    for ty in tile_at(y)..=bottom {
        for tx in tile_at(x)..=right {
            if back.get(tx, ty) != blank { return true; }
        }
    }
    false
}

fn tile_at(pixel: fix) -> i16 {
    (pixel as i16) >> 3
}

// Where a falling box stands, once its feet are in the floor.
fn floor_under(y: fix) -> fix {
    (tile_at(y + 15.9) * 8 - 16) as fix
}
```

## Going on

- Remember a press for a few frames too, for those who press just before landing.
- Platforms to jump through from below: pass `dy` to `blocked`, and let their tiles
  count only when it is above 0 and the feet were higher before.
- A longer level needs [a camera](camera.md).

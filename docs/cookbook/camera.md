# A world larger than the screen

A landscape of 200 columns to fly through, on a playfield that has only 64.

## Two places

`Pos` is a place on the **screen**. In a world that scrolls, everything also has a
place in the **world**, and that is the one the game thinks in:

```rust
struct Place { x: fix, y: fix }              // where it is in the world

let mut camera: fix = 0.0;                     // the world's x at the left edge
```

The camera is the place in the world that is at the left edge of the screen. One system,
the last that moves anything, turns one into the other for everybody:

```rust
system look {
    if shake > 0 { shake -= 1; }
    let x = camera as i16;
    let y = (shake & 2) as i16;
    back.scroll(x, y);
    for (place: Place, pos: mut Pos) {
        pos.x = (place.x as i16 - x) as fix;
        pos.y = (place.y as i16 - y) as fix;
    }
}
```

Whole pixels are subtracted here, and not `fix` numbers. Otherwise a thing that stands
still would tremble against the ground, whose scroll is a whole number.

All entities are moved here, also those that are far away. Sprites off the screen are
not drawn, so nothing has to be hidden.

## Following

A camera nailed to the player shakes with each of their steps. This one goes an eighth
of the way in every frame: quickly when it is far off, gently at the end.

```rust
system follow {
    for (place: Place, Player) {
        // Where the ship should be on the screen: a third from the left.
        let goal = place.x - (screen.width / 3) as fix;
        // An eighth of the way in each frame.
        camera += (goal - camera) * 0.125;
        camera = camera.clamp(0.0, (WORLD * 8 - screen.width) as fix);
    }
}
```

`clamp` stops it at both ends of the world. A multiplication by 0.125 is a shift, and
costs almost nothing.

## Drawing at the edge

A playfield is a ring: column 64 is column 0 again. The world can therefore be as wide
as you like, if each column is drawn just before it comes into sight, over one that has
left it:

```rust
system draw_edges {
    let wanted = (camera as i16) >> 3;
    while first < wanted {
        draw_column(first + COLUMNS);
        first += 1;
    }
    while first > wanted {
        first -= 1;
        draw_column(first);
    }
}
```

Both loops are `while` and not `if`, because a fast camera may pass more than one
column in a frame. There are 64 columns, and at most 41 can be seen, so there is room
to spare.

The columns are made by a function here, so that this recipe needs no file. In a game
with a map, it would copy a column of it:

```text
for y in 0..ROWS { back.put(x, y, GROUND.at(LEVEL.at(x, y))); }
```

A world of up to 64x32 tiles needs none of this: draw it once, and only scroll.

## Things that do not scroll

`front` keeps its own scroll, which is never changed here. So the counter stays in its
corner while `back` moves.

It could also carry hills that pass more slowly: `back.scroll(x, y)` for the ground and
`front.scroll(x / 2, y)` for something else. For several speeds in one playfield, use
[`scroll_lines`](../language.md#lines-with-a-colour-or-a-scroll-of-their-own).

## The whole program

```rust
let SHIP = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);
let SKY = tiles("gfx/sky.png");

let WORLD: i16 = 200;                         // its width, in tiles
let COLUMNS: i16 = screen.width / 8 + 1;      // that can be seen, in part or whole
let ROWS: i16 = 28;

struct Place { x: fix, y: fix }              // where it is in the world
struct Player;
struct Coin;

let mut camera: fix = 0.0;                     // the world's x at the left edge
let mut first: i16 = 0;                        // the leftmost column drawn
let mut shake: u8 = 0;
let mut coins: u8 = 0;

on start {
    screen.backdrop(color(60, 110, 190));
    for x in 0..COLUMNS { draw_column(x); }
    spawn(
        Place { x: 80.0, y: 80.0 },
        Pos,
        Sprite { image: SHIP },
        Hitbox { w: 16.0, h: 16.0 },
        Player,
    );
    for i in 0..12 {
        spawn(
            Place { x: 200.0 + (i as fix) * 112.0, y: (60 + random(80)) as fix },
            Pos,
            Sprite { image: STAR },
            Hitbox { w: 8.0, h: 8.0 },
            Coin,
        );
    }
}

// The first row of the ground in a column of the world.
fn ground(x: i16) -> i16 {
    22 + (sin((x * 9) as u8) * 3.0) as i16
}

fn draw_column(x: i16) {
    let top = ground(x);
    back.fill(x, 0, 1, top, blank);
    back.fill(x, top, 1, ROWS - top, SKY);
}

system steer {
    for (ship: Entity, place: mut Place, Player) {
        if pad.left { place.x -= 2.5; }
        if pad.right { place.x += 2.5; }
        if pad.up { place.y -= 2.0; }
        if pad.down { place.y += 2.0; }
        place.x = place.x.clamp(0.0, (WORLD * 8 - 16) as fix);
        place.y = place.y.clamp(0.0, 200.0);

        // The ground pushes the ship up.
        let floor = (ground((place.x as i16 + 8) >> 3) * 8 - 16) as fix;
        if place.y > floor {
            place.y = floor;
            if shake == 0 { shake = 16; }
        }
    }
}

system follow {
    for (place: Place, Player) {
        // Where the ship should be on the screen: a third from the left.
        let goal = place.x - (screen.width / 3) as fix;
        // An eighth of the way in each frame.
        camera += (goal - camera) * 0.125;
        camera = camera.clamp(0.0, (WORLD * 8 - screen.width) as fix);
    }
}

system draw_edges {
    let wanted = (camera as i16) >> 3;
    while first < wanted {
        draw_column(first + COLUMNS);
        first += 1;
    }
    while first > wanted {
        first -= 1;
        draw_column(first);
    }
}

system look {
    if shake > 0 { shake -= 1; }
    let x = camera as i16;
    let y = (shake & 2) as i16;
    back.scroll(x, y);
    for (place: Place, pos: mut Pos) {
        pos.x = (place.x as i16 - x) as fix;
        pos.y = (place.y as i16 - y) as fix;
    }
}

system gather {
    for (ship: Entity, Player) {
        for (coin: Entity, Coin) {
            if touching(ship, coin) {
                coin.despawn();
                coins += 1;
            }
        }
    }
    front.number(1, 1, coins as i32, 2);
}
```

## Going on

- Look ahead: move `goal` to the left or right with the direction of flight.
- Wake enemies only when `place.x` is near `camera`.
- A world that also scrolls up and down draws rows in the same way.

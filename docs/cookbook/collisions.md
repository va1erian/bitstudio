# Collisions: touching things

A ship gathers stars, and loses a life to those that patrol. Almost every game needs
this: does one thing touch another, and what happens then?

For walls and floors, which stop what moves, see
[the next recipe](platformer.md).

## Boxes

A `Hitbox` is a size. With `Pos`, the top-left corner, it makes a rectangle, and
`touching(a, b)` tells whether two of them overlap. Both entities need a `Pos` and a
`Hitbox`.

Two loops, one in the other, try all pairs. The tags `Player` and `Coin` say who is
meant, so a coin is never compared with another coin:

```rust
system gather {
    for (ship: Entity, Player) {
        for (coin: Entity, Coin) {
            if touching(ship, coin) {
                coin.despawn();
                coins += 1;
            }
        }
    }
}
```

It is safe to `despawn` in a loop, also the entity that the loop is at.

A box starts at the corner of the picture. Give a round picture a box that is a
little too small rather than one that is too large: a player forgives a hit that did
not count, and not one that should not have.

## One hit at a time

A ship needs several frames to fly past a star, and is touching it in each of them.
Without care, one mistake costs all the lives. So a hit starts a time in which
nothing can hurt:

```rust
system get_hurt {
    for (ship: Entity, player: mut Player) {
        if player.safe > 0 {
            player.safe -= 1;
        } else if hit_by_hazard(ship) && lives > 0 {
            lives -= 1;
            player.safe = SAFE_TIME;
        }
    }
}
```

The counter is part of `Player`, and a `u8` of frames lasts up to four seconds. The
test is in a function of its own, because `return` is the easy way out of a loop once
the answer is known:

```rust
fn hit_by_hazard(ship: Entity) -> bool {
    for (hazard: Entity, Hazard) {
        if touching(ship, hazard) { return true; }
    }
    false
}
```

The player must see that they are safe for now. An entity without a `Sprite` is not
drawn, and is there all the same, so taking the component away for two frames of
every four makes the ship blink:

```rust
system blink {
    for (ship: Entity, player: Player) {
        // Two frames without the picture, two with it, while nothing can hurt.
        if player.safe & 2 != 0 {
            ship.remove(Sprite);
        } else if !ship.has(Sprite) {
            ship.add(Sprite { image: SHIP });
        }
    }
}
```

## What it costs

Pairs multiply: 4 shots and 20 enemies are 80 tests in every frame, and twice as many
of both are 320. If a game gets slow on a console:

- Test only what matters. Enemies rarely need to touch each other.
- Compare one direction first. `if pos.y > 200.0` before the inner loop leaves out
  everything far from the paddle at the bottom.
- Let half of the pairs wait: `if (screen.ticks & 1) == 0` tests in every other frame.

Something fast can jump over something thin: a shot that moves 12 pixels a frame is
never inside a wall 4 pixels wide. Keep a speed below the size of what it has to hit,
or move and test twice in a frame.

## The whole program

```rust
let SHIP = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);

let SAFE_TIME: u8 = 90;

struct Player { safe: u8 }       // frames until it can be hurt again
struct Coin;
struct Hazard { dx: fix }

let mut coins: u8 = 0;
let mut lives: u8 = 3;

on start {
    front.text(1, 1, "COINS");
    front.text(22, 1, "LIVES");
    spawn(
        Pos { x: 120.0, y: 160.0 },
        Sprite { image: SHIP },
        Hitbox { w: 16.0, h: 16.0 },
        Player,
    );
    for i in 0..6 {
        spawn(
            Pos { x: 24.0 + (i as fix) * 36.0, y: 48.0 },
            Sprite { image: STAR },
            Hitbox { w: 8.0, h: 8.0 },
            Coin,
        );
    }
    for i in 0..3 {
        spawn(
            Pos { x: 40.0 + (i as fix) * 60.0, y: 80.0 + (i as fix) * 24.0 },
            Sprite { image: STAR, flip: 2 },
            Hitbox { w: 8.0, h: 8.0 },
            Hazard { dx: 1.0 + (i as fix) * 0.5 },
        );
    }
}

system steer {
    for (pos: mut Pos, Player) {
        if pad.left { pos.x -= 2.0; }
        if pad.right { pos.x += 2.0; }
        if pad.up { pos.y -= 2.0; }
        if pad.down { pos.y += 2.0; }
        pos.x = pos.x.clamp(0.0, (screen.width - 16) as fix);
        pos.y = pos.y.clamp(16.0, (screen.height - 16) as fix);
    }
}

system patrol {
    for (pos: mut Pos, hazard: mut Hazard) {
        pos.x += hazard.dx;
        if pos.x < 0.0 { hazard.dx = hazard.dx.abs(); }
        if pos.x > (screen.width - 8) as fix { hazard.dx = -hazard.dx.abs(); }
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
}

system get_hurt {
    for (ship: Entity, player: mut Player) {
        if player.safe > 0 {
            player.safe -= 1;
        } else if hit_by_hazard(ship) && lives > 0 {
            lives -= 1;
            player.safe = SAFE_TIME;
        }
    }
}

fn hit_by_hazard(ship: Entity) -> bool {
    for (hazard: Entity, Hazard) {
        if touching(ship, hazard) { return true; }
    }
    false
}

system blink {
    for (ship: Entity, player: Player) {
        // Two frames without the picture, two with it, while nothing can hurt.
        if player.safe & 2 != 0 {
            ship.remove(Sprite);
        } else if !ship.has(Sprite) {
            ship.add(Sprite { image: SHIP });
        }
    }
}

system show {
    front.number(7, 1, coins as i32, 2);
    front.number(28, 1, lives as i32, 1);
}
```

## Going on

- Make a hit cost some way too: push the ship down by 16 pixels.
- When the last coin is gone, put six new ones on the screen.
- Say it with an [event](events.md), so that sound and sparks can join in.

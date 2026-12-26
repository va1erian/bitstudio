# Events: one thing, many effects

The ship catches a star. That adds points, throws sparks, plays a sound, and after the
last star starts a new round. Written in one place, the function that finds the catch
would know about everything else in the game. With an event, it only says what
happened.

## Say what happened

An event is a function without a body. It has a name and what others may want to know
about it:

```rust
fn caught(x: fix, y: fix);

fn round_over();
```

The system that tests for a catch has one job. It has no idea of points or sounds:

```rust
system catch_stars {
    for (ship: Entity, Player) {
        for (star: Entity, at: Pos, Prize) {
            if touching(ship, star) {
                caught(at.x, at.y);
                star.despawn();
            }
        }
    }
}
```

Name events after what **happened** (`caught`, `door_opened`, `hero_hurt`) and not
after what should be done (`play_sound`, `add_points`). Then a new effect needs no
change where the event comes from.

## Let others listen

`on` adds a body to the event, a handler. Any number of them can listen, in any file of
the project. Each part of the game keeps its own:

```rust
on caught(x, y) { play(CATCH); }
on round_over { play(FANFARE); }
```

A file such as `src/effects.rv` with all of these is a good start: to change what is heard
when something happens, nobody has to touch how the game plays. The sounds themselves are
in a [sound file](../guide/sound.md), where the editor draws them.

## Events that cause events

A handler can call an event too. The one for points knows when the round is over, and tells
the others:

```rust
on caught(x, y) {
    score += 10 * (round as i32);
    left -= 1;
    if left == 0 { round_over(); }
}
```

An event may not lead back to itself, for the same reason that functions may not call
themselves; the compiler says so.

## When handlers run

Calling an event runs all handlers **at once**, in the order they are written, and then goes on
with the next line. There is no queue. This has two effects worth knowing:

- What a handler changes is changed when the call is done.
- Values you need must be passed before they are gone. Here `caught(..)` stands before
  `despawn()`, and the event carries the place and not the star, so no handler can
  reach for an entity that no longer exists.

It costs no more than calling the handlers by name.

## The whole program

```rust
let SHIP = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);

let STARS: u8 = 5;

struct Player;
struct Prize;
struct Spark { dx: fix, dy: fix, life: u8 }

fn caught(x: fix, y: fix);
fn round_over();

let mut score: i32 = 0;
let mut round: u8 = 1;
let mut left: u8 = 0;
let mut shake: u8 = 0;

on start {
    front.text(1, 1, "SCORE");
    front.text(20, 1, "ROUND");
    spawn(
        Pos { x: 120.0, y: 180.0 },
        Sprite { image: SHIP },
        Hitbox { w: 16.0, h: 16.0 },
        Player,
    );
    place_stars();
}

fn place_stars() {
    for i in 0..STARS {
        spawn(
            Pos {
                x: random(screen.width as u16 - 8) as fix,
                y: (24 + random(120)) as fix,
            },
            Sprite { image: STAR },
            Hitbox { w: 8.0, h: 8.0 },
            Prize,
        );
    }
    left = STARS;
}

system steer {
    for (pos: mut Pos, Player) {
        if pad.left { pos.x -= 2.5; }
        if pad.right { pos.x += 2.5; }
        if pad.up { pos.y -= 2.5; }
        if pad.down { pos.y += 2.5; }
        pos.x = pos.x.clamp(0.0, (screen.width - 16) as fix);
        pos.y = pos.y.clamp(16.0, (screen.height - 16) as fix);
    }
}

// The only place that knows how a star is caught.
system catch_stars {
    for (ship: Entity, Player) {
        for (star: Entity, at: Pos, Prize) {
            if touching(ship, star) {
                caught(at.x, at.y);
                star.despawn();
            }
        }
    }
}

// ---- Points and rounds ----

on caught(x, y) {
    score += 10 * (round as i32);
    left -= 1;
    if left == 0 { round_over(); }
}

on round_over {
    round += 1;
    place_stars();
}

// ---- What it looks like ----

on caught(x, y) {
    for i in 0..8 {
        let angle = (i * 32) as u8;
        spawn(
            Pos { x: x, y: y },
            Sprite { image: STAR },
            Spark { dx: cos(angle) * 2.0, dy: sin(angle) * 2.0, life: 20 },
        );
    }
}

on round_over { shake = 20; }

system sparks {
    for (spark: Entity, pos: mut Pos, moving: mut Spark) {
        pos.x += moving.dx;
        pos.y += moving.dy;
        moving.life -= 1;
        if moving.life == 0 { spark.despawn(); }
    }
}

system shake_screen {
    if shake > 0 { shake -= 1; }
    front.scroll((shake & 2) as i16, 0);
}

// ---- What it sounds like ----

on caught(x, y) { play(CATCH); }
on round_over { play(FANFARE); }

system show {
    front.number(7, 1, score, 5);
    front.number(26, 1, round as i32, 2);
}
```

## The sounds

The whole sound file, `src/sound.snd`:

```snd
sound CATCH { instrument: bell, volume: 11, speed: 3, notes: "E5 B5" }
sound FANFARE { instrument: brass, volume: 12, speed: 5, notes: "C5 E5 G5 C6" }
```

## Going on

- Listen to `caught` once more for a combo: more points for a catch within a second
  of the last.
- Let a handler of `round_over` `run` a [script](scripts.md) that says "ROUND 2" and waits.
- When something should happen **later**, an event is not enough. Use a script, or a
  component that counts down as `Spark` does.

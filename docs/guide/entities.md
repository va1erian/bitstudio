# Entities and systems

Most games are many small things that move and touch. In Rivet each is an **entity**,
what it can do is in its **components**, and **systems** make it happen. There are no
classes and nothing is inherited: a thing that falls and hurts is a thing with a
`Falling` and a `Hurts`.

## Components are data

```rust
let SHIP = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);

struct Velocity { x: fix, y: fix }
struct Fuel { left: u16 = 300 }
struct Frozen;                   // a tag: there or not there
```

A component is a `struct`, a list of fields, that entities have.

Keep them small. `Velocity` can serve the ship, its shots and the stars, and one system
moves them all.

## Systems are what happens

```rust
system drift {
    for (pos: mut Pos, moving: Velocity, !Frozen) {
        pos.x += moving.x;
        pos.y += moving.y;
    }
}

system burn {
    for (ship: Entity, fuel: mut Fuel) {
        if fuel.left > 0 {
            fuel.left -= 1;
        } else if !ship.has(Frozen) {
            ship.add(Frozen);
        }
    }
}
```

The loop is a **query**: it visits exactly those that fit. `!Frozen` leaves some out, and
`ship: Entity` gives the entity itself a name.

Adding or removing a component is how something changes its nature. `Frozen` stops the
ship without a word about ships in `drift`.

Systems run in the order in which they are written, those in `main.rv` first and then the
other files by name. A good order is: read the pad, move, look for touches, draw
numbers.

## Making and removing

```rust
on start {
    let ship = spawn(Pos { x: 100.0, y: 100.0 }, Sprite { image: SHIP }, Fuel);
    ship.add(Velocity { x: 0.25, y: 0.0 });
    for i in 0..10 { launch(i); }
}

fn launch(i: i16) {
    spawn(
        Pos { x: random(screen.width as u16) as fix, y: (i * 20) as fix },
        Velocity { x: 0.0, y: 0.5 + (i as fix) * 0.125 },
        Sprite { image: STAR },
    );
}

system leave {
    for (thing: Entity, pos: Pos) {
        if pos.y > screen.height as fix { thing.despawn(); }
    }
}
```

You may spawn and despawn inside a query. A project has room for 128 entities at a time,
up to 512 if **Project > Settings** says so; when all are taken, `spawn` gives `none`.

## Remembering an entity

```rust
let mut leader: Entity = none;

system choose_leader {
    if leader.alive() { return; }
    for (star: Entity, Velocity, !Fuel) { leader = star; }
}

system mark_leader {
    if leader.alive() { leader[Sprite].flip = (screen.ticks as u8 >> 3) & 1; }
}
```

`leader[Sprite]` reaches into one entity, without a loop. Ask `alive()` first. The place
of an entity that is gone is used again, so forget it when it goes, rather than keeping
it for long.

## When only some systems should run

```rust
let mut paused: bool = false;
let mut time: u16 = 0;

system pause {
    if pad.pressed.start { paused = !paused; }
}

system clock if !paused {
    time += 1;
    front.number(1, 1, time as i32, 5);
}
```

The `if` decides in every frame. With an `enum` it makes a title, a game and an ending out
of one program: see [the recipe](../cookbook/modes.md).

**Go on:** [touching things](../cookbook/collisions.md),
[shots and waves](../cookbook/shooting.md). All rules are in
[the language](../language.md#entities).

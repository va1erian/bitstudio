# Keywords

The words with a meaning of their own, by name. In BitStudio, **F12** on one of them in a
source opens its place here. [The Rivet language](language.md) explains them in order.

They cannot be used as names, except for `struct`, `system`, `on`, `place`, `test` and the words of
[sound files](#in-sound-files), which only mean something where a declaration begins, and the words
that only [tests](#in-tests) have.

## as

Converts a number to another type. A `fix` is rounded down.

```rust
fn column(x: fix) -> i16 { (x as i16) / 8 }
```

See [Values](language.md#values).

## break

Leaves the innermost loop.

```rust
fn first_multiple(of: i16, above: i16) -> i16 {
    let mut n = above;
    loop {
        if n % of == 0 { break; }
        n += 1;
    }
    n
}
```

## continue

Goes on with the next round of the innermost loop.

```rust
fn dots() {
    for x in 0..20 {
        if x == 9 { continue; }
        front.text(x, 1, ".");
    }
}
```

## else

What an [`if`](#if) does when its condition is false. Another `if` can follow at once.

## enum

A type whose values are names.

```rust
enum Mode { Title, Play, Over }
let mut mode = Mode::Title;
```

A [`match`](#match) on one must cover every name or have a `_`. An array can have
[a value for each name](language.md#a-value-for-each-name-of-an-enum), and `Mode.len()` is how many
there are.

## false

The `bool` that is not [`true`](#true).

## fn

A function. The last expression of its body is the result.

```rust
fn half(a: fix) -> fix { a * 0.5 }
```

Without a body it is an event, whose bodies are added with [`on`](#on):

```rust
fn scored(points: i32);
```

Functions may not call themselves. See [Functions](language.md#functions) and
[Events](language.md#events).

## for

Counts through a range, or visits the names of an enum or entities. In an array's `[ ]` it gives
[each element by a formula](language.md#computed-arrays).

```rust
struct Falling;
enum Suit { Hearts, Spades }

fn rows() {
    for y in 0..4 { front.number(1, y, y as i32, 1); }     // 0 to 3
    for y in 1..=4 { front.number(4, y, y as i32, 1); }    // 1 to 4
    for suit in Suit { log(suit as i32); }                 // every name, in order
}

fn drop_all() {
    for (e: Entity, pos: mut Pos, Falling, !Hitbox) {
        pos.y += 1.0;
        if pos.y > 224.0 { e.despawn(); }
    }
}
```

The last kind is a query: it visits what has every component named and none of those with
`!`. See [Entities](language.md#entities).

## if

Does something only when a condition holds. It has a value when both branches do.

```rust
fn sign(a: i16) -> i16 {
    if a < 0 { -1 } else if a > 0 { 1 } else { 0 }
}
```

A [`system`](#system) can have one too.

## in

Stands between the counter of a [`for`](#for) and its range.

## let

Gives a value a name. Outside of functions that is a constant, for every part of the program;
inside, a local variable. With [`mut`](#mut) it can change.

```rust
let GRAVITY: fix = 0.15;
let mut lives: u8 = 3;

fn fall(speed: fix) -> fix {
    let faster = speed + GRAVITY;
    faster.min(4.0)
}
```

See [Constants and variables](language.md#constants-and-variables).

## loop

Repeats until a [`break`](#break) or a `return`.

## match

Chooses by a value. Patterns are constants, ranges and several of them with `|`; `_` is
everything else.

```rust
fn prize(place: u8) -> i32 {
    match place {
        1 => 1000,
        2 | 3 => 500,
        4..=10 => 100,
        _ => 0,
    }
}
```

## mut

Allows a variable to change, or in a query the fields of a component.

```rust
fn drift() {
    let mut speed: fix = 0.5;
    if pad.a { speed = 1.0; }
    for (pos: mut Pos) { pos.x += speed; }
}
```

## none

No entity, or no script. `spawn` gives it when there is no room.

```rust
let mut boss: Entity = none;

fn boss_is_there() -> bool { boss != none && boss.alive() }
```

## on

Adds a body to an event. All of them run, in the order they are written.

```rust
fn door_opened(room: u8);

on start { front.text(1, 1, "KNOCK"); }
on door_opened(room) { front.number(1, 2, room as i32, 2); }
```

`start` comes with the language and happens once, before the first frame. See
[Events](language.md#events).

## @place

Before a function: a map can name it, so the map editor can place what it makes. The function
takes its place in the level first.

```rust
struct Gem { x: i16, y: i16, worth: u8 }

@place(near)
fn gem(x: i16, y: i16, worth: u8 = 1) -> Entity {
    spawn(Gem { x: x, y: y, worth: worth })
}
```

See [Things in a level](language.md#things-in-a-level).

## @saved

Before a `let mut` or a field: a saved game keeps it, in its range if it has one.

```rust
@saved(0..=99) let mut hearts: i16 = 3;

on start {
    if !save.load(0) { save.keep(0); }
}
```

See [Saved games](language.md#saved-games).

## return

Leaves a function, with its result if it has one.

```rust
fn safe_half(a: i16) -> i16 {
    if a < 2 { return 0; }
    a / 2
}
```

## struct

A list of fields. Entities have structs as their components; one without fields is a tag.

```rust
struct Brick { hits: u8 = 1, row: u8 }
struct Fragile;
```

The value of a global can be one, to keep variables together:

```rust
struct Game { score: i32 = 0, lives: u8 = 3 }
let mut game = Game {};
```

See [Entities](language.md#entities).

## system

Code that runs once per frame, in the order written. With an `if` it runs only in frames
where that holds.

```rust
let mut paused: bool = false;

system clock if !paused {
    front.number(1, 1, screen.ticks as i32, 5);
}
```

A system cannot `wait`; a [script](language.md#scripts) can.

## true

The `bool` that holds. The other one is [`false`](#false).

## while

Repeats as long as a condition holds.

```rust
fn digits(value: i32) -> i16 {
    let mut left = value;
    let mut count = 1;
    while left >= 10 {
        left /= 10;
        count += 1;
    }
    count
}
```

## In tests

These have a meaning only in the files of the folder `tests`. Elsewhere they are names like any other. See
[Testing](guide/testing.md).

## test

Something that must hold, with a name that says it. It has a new game to itself.

```rust test
test "a multiple is above its limit" {
    expect(first_multiple(7, 10) == 14);
}
```

## expect

Ends a [`test`](#test) that finds something else than it should, and shows both sides of a comparison.

## press

`press(a);` is one press of a button in a [`test`](#test): a frame down and a frame up. `hold(a);` holds
it, `mash(a);` presses it again and again, and `release(a);` ends either.

## In sound files

These begin declarations and blocks of the files that end in `.snd`. See
[Sound](language.md#sound) and [the sound editor](sound-editor.md).

## sound

An effect of one track, which `play` plays.

```snd
sound HIT { instrument: growl, volume: 12, speed: 4, slide: -4, notes: "C6 G5" }
```

In code, `sound` is the type of such a name.

## music

A song of up to four tracks, which `play_music` repeats until `stop_music`.

```snd
music THEME {
    speed: 7,
    track { instrument: piano, volume: 9, notes: "C4 . E4 . | G4 - . ." }
    track { instrument: bass, volume: 12, notes: "C2 - - . | G2 - - ." }
}
```

In code, `music` is the type of such a name.

## track

One voice of a [`music`](#music). Its settings are those of a `sound`: `notes`, `instrument`,
`volume`, `speed`, `decay`, `slide` and `vibrato`. Only a `sound` has a `priority`.

## instrument

A sound of your own to play notes with. As a setting of a sound or a track, `instrument` names
the one to use.

```snd
instrument PLUCK {
    decay: 1,
    fm {
        algorithm: 4, feedback: 3,
        operator { attack: 31, decay: 12, sustain: 4, level: 28, multiple: 2 }
        operator { attack: 31, decay: 10, sustain: 3, fade: 9, level: 6 }
        operator { attack: 31, decay: 14, sustain: 6, level: 36, multiple: 3 }
        operator { attack: 31, decay: 10, sustain: 3, fade: 9, level: 8 }
    }
}
sound TWANG { instrument: PLUCK, volume: 12, notes: "C4 E4 G4" }
```

See [Your own instruments](language.md#your-own-instruments).

## fm

How an [`instrument`](#instrument) sounds: the `algorithm` that connects its four operators, and
the `feedback` of the first. `fm { noise: true }` is noise instead.

## sample

A recording that an [`instrument`](#instrument) plays instead of [`fm`](#fm): the `file`, the `root`
note at which it was recorded, and how fast it ends, `release`.

```text
instrument TRUMPET { sample { file: "samples/trumpet.wav", root: "C4" } }
```

See [Recorded instruments](language.md#recorded-instruments).

## operator

One of the four waves of an [`fm`](#fm): how loud it is, how fast it rises and falls, and at which
multiple of the note.

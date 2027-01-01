# The Rivet language

Rivet is a small language for 2D games. It looks like Rust, has entities,
components and systems built in, and compiles the same source to a Mega Drive
ROM, a Super Nintendo ROM and a PC program. [3D projects](#3d-projects) are for the
PlayStation, the Nintendo 64 and the PC.

```rust
let STAR = image("gfx/star.png", 8, 8);

struct Speed { x: fix = 0.0, y: fix = 1.0 }

on start {
    for i in 0..20 {
        spawn(
            Pos { x: random(screen.width as u16) as fix, y: random(224) as fix },
            Speed { y: 0.5 + (i as fix) * 0.1 },
            Sprite { image: STAR },
        );
    }
}

system fall {
    for (pos: mut Pos, speed: Speed) {
        pos.x += speed.x;
        pos.y += speed.y;
        if pos.y > 224.0 { pos.y = -8.0; }
    }
}
```

A program is every `.rv` file of the project's `src` folder, with the sounds of its
[sound files](#sound), which end in `.snd`. They share one namespace, and the order of
declarations does not matter, except that **systems run in the order they are
written**: `main.rv` first, then the other files by name.

## Values

| Type | Holds |
|---|---|
| `bool` | `true`, `false` |
| `u8`, `u16`, `i16`, `i32` | integers; arithmetic wraps |
| `fix` | a fixed-point number, 16 bits before and 16 after the point |
| `Entity` | an entity, or `none` |
| `tile` | a playfield tile: `BRICKS`, `BRICKS + 3`, `blank` |
| `image`, `tiles`, `map`, `stage`, `picture` | a picture, a [painted](#assets) tile sheet, a map, a set of graphics, a [picture that fills the screen](#a-picture-that-fills-the-screen) |
| `vec`, `mesh`, `texture` | three `fix`, a solid shape and a picture in a [3D project](#3d-projects) |
| `sound`, `music` | a sound declared in a [sound file](#sound) |
| `color` | `color(255, 128, 0)`, rounded to what the machine can show |
| `gradient`, `wave` | [colours or a sway, line by line](#lines-with-a-colour-or-a-scroll-of-their-own) |
| `spotlight` | [a circle of light](#a-light-in-the-dark) |
| `text` | a string constant |
| `script` | a function to [run later](#scripts), or `none` |
| an `enum` | one of its names |

Every value is a plain number inside, so all of them can be stored, passed and
compared. There are no references, no heap and no strings built at run time.

A text in the source has at most 255 characters, all of them ASCII. All texts of a
program together take at most 160 KiB, and the same text written twice is stored
once. Each takes a byte more than it has characters, and those that no longer fit
in the first 32 KiB up to 3 more.

`let` infers its type. A whole number adapts to what is expected of it (`1` is a
`fix` next to a `fix`) and is an `i16` when nothing is. Other conversions are
written `as`. Converting a `fix` to an integer rounds down.

Operators are Rust's: `+ - * / %`, `& | ^ << >>`, `== != < <= > >=`, `&& || !`,
and the assigning forms. Dividing by zero gives 0. A multiplication by a power
of two such as `* 0.5` costs a shift; a division of `fix` numbers is slow on the
consoles.

Every number has `abs()`, `min(b)`, `max(b)` and `clamp(low, high)`.

## Constants and variables

```rust
let GRAVITY: fix = 0.15;
let PRIMES: [u8; 5] = [2, 3, 5, 7, 11];

let mut level: u8 = 0;
let mut seen: [bool; 32] = [false; 32];

struct Game {
    score: i32 = 0,
    lives: u8 = 3,
}
let mut game = Game {};
```

A `let` outside of functions is a constant: it can give an array its length, and
`PRIMES.len()` is one too. Like a number written out, the length of an array
takes the type of what it meets, so `PRIMES.len() > i` is fine for a `u8` `i`. With `mut` it is a global variable, which every part of
the program can read and change. The type may be left out where the value settles
it, as in a function: `let GRAVITY = 0.15;` is a `fix`, `let mut mode = Mode::Title;`
a `Mode`. An array needs its type.

A constant, a global variable, a function or a `let` inside of one that nothing uses gives a
warning, in BitStudio and in [`rivet check`](guide/checking.md): a leftover, or a mistake.
Things in maps and tests use names too, but what is only used by unused code is not used
either. A name that begins with `_` gives none.

A `struct` is a list of fields, each with a type and perhaps a default. A global
whose value is one groups several variables under a name (`game.score`). The value
gives the fields that are not to have their default, or 0 (`none` for an `Entity`):
`let mut game = Game { lives: 5 };`. Such a global is always `let mut`. A struct is also
what [components](#entities) and the elements of [arrays](#arrays-of-structs) are, and a
field can be one: `game.home.x`.

### Computed arrays

A table that is a formula is written as one. The compiler works out each element, and the program
holds the same table as if it were typed out: it takes no time on the machine.

```rust
let FLAGS: [u16; 16] = [for i in 0..16 { 1 << i }];
let OVER: [fix; 162] = [for n in 0..162 { if n == 0 { 256.0 } else { 256.0 / n as fix } }];
let NEAR: [u8; 64] = [for d in 0..64 {
    let far = 168 + d as i32;
    (32640 / far) as u8
}];
```

- The range is that of a [`for`](#functions) loop, `..` or `..=`, and its numbers have the type
  that the loop's counter would have: `0..16` counts in `i16`. There are as many as the array has
  elements.
- The block gives the element. It can read constants, other arrays among them (`FLAGS[i]`), and use
  `let` (without `mut`), `if`, `match` and `.abs()`, `min`, `max` and `clamp`. It cannot call
  functions, `sin` and `cos` among them, and it has no loops.
- It is wherever a known array is: a constant, a global, an array field of a struct, and an array of
  structs, whose block gives a struct: `[for i in 0..4 { Block { x: 16 * i } }]`. An array with a
  value for each name of an enum has its names written out.
- Nothing wraps unnoticed here, unlike in the program: a result that does not fit its type, also
  after `as`, in the range, in a `vec` or in a tile and what is added to it, a division by zero and
  an index that is not there are errors, which say for which number they came about.
  `43520 / (168 + d as i32)` computes in `i32`.
- Only what is taken is looked at: the branch of an `if`, the arms of a `match` up to the one that
  matches, and the right side of `&&` and `||` if the left does not decide. So an `if` can guard a
  division, and a branch that no number takes is not checked. A branch that is only a number takes
  the type of the others, as in a function, as far as the way they are written tells it. Where the
  branches taken then differ, say which type it is, as in `let p: u8 = ..`.
- `color`, `gradient`, `wave` and `spotlight` work here as elsewhere. A gradient mixes `color(..)`
  written where it is, or constants that are one: a `let` of the block keeps only the machine's
  colour, so a gradient cannot take it.
- All computed arrays of a program together take at most about 4 million steps of work. A line of
  a gradient, a wave or a spotlight is a step, and getting a field of a struct with hundreds of
  fields is several.

### Arrays of structs

What belongs together is one array, not one for each field:

```rust
enum Kind { Free, Crate, Gate }
struct Block { x: i16, y: i16, kind: Kind = Kind::Free }

let mut blocks: [Block; 12] = [Block {}; 12];
let GATES: [Block; 2] = [Block { x: 40, kind: Kind::Gate }, Block { x: 200, kind: Kind::Gate }];

fn move_blocks() {
    for i in 0..blocks.len() {
        if blocks[i].kind == Kind::Crate { blocks[i].x += 1; }
    }
    blocks[0] = GATES[1];
    blocks[1] = Block { x: 8, y: 16 };
    let first = blocks[0];
    log(first.x as i32);
}
```

In the program each field is an array of its own, so `blocks[i].x` costs no more than
`block_x[i]` would. An index is worked out once in a statement, however many fields it is for.

A whole struct can be the value of a `let` and be assigned, and `let mut` makes one whose fields
can change. It is a copy of every field: for one or two of them, `blocks[i].x` is faster. In all
other places a struct is not a value: a function gets the index, not the struct, and two
are compared field by field. A struct that has an array can be a global variable, but not
an element of an array or a component, and it is not copied as a whole. An array of structs
is a constant or a variable by itself, not a field.

### A value for each name of an enum

An array can have an `enum` for its length. Then it has one value for each name, and only
that enum is its index:

```rust
enum Item { Nothing, Herb, Sword, Shield }

let PRICE: [i16; Item] = [Herb: 8, Sword: 60, Shield: 45, Nothing: 0];
let POWER: [i16; Item] = [Sword | Shield: 7, _: 0];
let mut bag: [u8; Item] = [Herb: 2, _: 0];
let mut seen: [bool; Item] = [false; Item];

fn worth() -> i32 {
    let mut sum: i32 = 0;
    for item in Item { sum += PRICE[item] as i32 * bag[item] as i32; }
    sum
}
```

- Each name has its value once, in any order and without the `Item::`. `A | B: 5` is for two
  names, and `_: 0`, which comes last, for all that are left. A name that is added to the enum
  later is then one of those: leave the `_` out where every name needs a value of its own.
- `PRICE[1]` is a mistake, and so is another enum. The other way round, an enum is no index for
  an array whose length is a number: write `row[item as i16]` if its position is meant.
- In the program it is the array it would be without names, in the order of the enum: it takes
  no more ROM, work RAM or time.

Everywhere else a name is written with its enum, as in `is(Flag::FlameBack)`. There is no shorter
form such as `.FlameBack`, also where only one enum fits: it would be a second way to write the same thing, and
the reader would have to look up `is`.

| Of an enum | Is |
|---|---|
| `Item.len()` | how many names it has: a constant, like the length of an array |
| `for item in Item { .. }` | a loop over all names, in their order |
| `Item.at(n, Item::Nothing)` | the name at a position, counted from 0, or the second value if there is none. For numbers from elsewhere, such as a [saved game](#saved-games) |

`item as u8` is the position of a name.

## Functions

```rust
fn lerp(a: fix, b: fix, t: fix) -> fix {
    a + (b - a) * t
}
```

The last expression is the result. `if`, `match` and blocks are expressions too.
**Functions may not call themselves**, directly or in a circle: that is what
lets every variable have a fixed address on the consoles.

A function without a body is an [event](#events), and the name of one that takes
nothing and gives nothing is a [`script`](#scripts) value.

Statements: `let`, `let mut`, assignment, `if`/`else`, `match`, `while`, `loop`,
`for i in 0..10`, `for i in 1..=n`, `for item in Item`, `break`, `continue`, `return`.

```rust
match power {
    Power::Wide => widen(),
    Power::Slow | Power::Life => {}
    Power::Laser => laser = 600,
    _ => bonus(100),
}
```

An arm is an expression, a block, or one short statement such as an assignment
or `return`. A block ends its arm, so what goes on after one is put in
parentheses: `({ .. }) + 1`. A `match` on an `enum` or a `bool` must cover every name or have a `_`; a `match` on a
number needs a `_`. Patterns are constants, ranges (`1..=5`) and `|`.
A `match` has at most 512 patterns, `_` and each side of a `|` counting as one;
a `match` inside an arm also counts those of the outer one up to that arm.

## Entities

A **component** is a struct that entities have:

```rust
struct Brick { hits: u8 = 1, row: u8 }
struct Falling;                          // a tag
```

`spawn(..)` creates an entity and returns it, or `none` when there is no room
(`entities` in `rivet.toml` sets the limit). It is given components with their
values, or by their name alone, such as a tag. A field without a value takes its
default, or 0; an `Entity` field without one is `none`.

```rust
let e = spawn(Pos { x: 10.0, y: 20.0 }, Brick { row: 2 }, Falling);
if e != none { e[Brick].hits = 3; }     // one component of a known entity
if e.has(Falling) { e.remove(Falling); }
e.add(Falling);
if e.alive() { e.despawn(); }
```

`has`, `add`, `remove`, `alive` and `despawn` are the methods of an entity. They
do nothing, or say `false`, when it is `none` or gone. `e[Brick]` needs an entity that exists and has a `Brick`:
with `none`, an entity that is gone or one without that component the PC stops with an
error that names the line. A console checks nothing: it reads what was left there, or
zero, and with `none` reads or writes the wrong memory. Where an entity may not have the
component, ask `e.has(Brick)` first. The names a query binds are not checked: after
`remove` or `despawn` in its body they still read what was there. A program
has at most 27 components of its own, 26 in a 3D project, and only the structs that entities use count.
A component cannot have an array.

**Queries** are loops. They visit the entities that have every named component,
of which there is at least one, and none of those marked with `!`:

```rust
for (pos: mut Pos, brick: Brick, !Falling) { ... }
for (ball: Entity, at: Pos, Ball) { ... }          // `ball` is the entity
```

A component is bound to a name to use its fields, with `mut` to change them, and
`name: Entity` names the entity being visited. In a query it is fine to spawn,
despawn and change components, also of the entity being visited. A slot is reused
after a despawn, so an entity kept in a variable for long may come to mean another
one.

A query costs time for the entities it visits, and little for others: it passes over
them eight slots at a time, as long as none of the eight has all that it asks for. A new
entity gets the first free slot, so those that are spawned one after the other are mostly
together.

**Systems** run once per frame, 60 times per second. With `if`, one runs only in the
frames where the condition holds:

```rust
system paddle if game.mode == Mode::Play { ... }
```

### Events

**Events** connect parts of a game that should not know each other. An event is a
function without a body. `on` adds one, as often as wanted and in any file:

```rust
fn brick_broken(x: fix, y: fix);

on brick_broken(x, y) { game.score += 10; }
on brick_broken(x, y) { sparkle(x, y); }

system smash {
    for (pos: Pos, brick: Brick) {
        if brick.hits == 0 { brick_broken(pos.x, pos.y); }
    }
}
```

Calling an event runs its bodies at once, in the order they are written. It gives
no value, so it is declared without a result. `on` names the values without types,
and leaves the parentheses out when there are none: `on round_over { ... }`.

`start` is an event of the language. `on start { ... }` runs once, before the
first frame. A program cannot call it.

### Components that come with the language

| Component | Meaning |
|---|---|
| `Pos { x: fix, y: fix }` | the top-left corner on the screen, in pixels |
| `Sprite { image: image, frame: u8, flip: u8 }` | drawn at `Pos` every frame. `flip`: 1 mirrors x, 2 mirrors y |
| `Depth { feet: i16 }` | sprites with it stand behind each other: whoever has `Pos.y + feet` lower on the screen is in front. Sprites without it are in front of them all, the first one made on top |
| `Hitbox { w: fix, h: fix }` | the size used by `touching(a, b)` |

## Scripts

A system does its work within one frame. A **script** takes its time: it is a
function that is run beside the game, so it can `wait`, and the game goes on around
it.

```rust
struct Talk { what: script }

fn greet() {
    say("Welcome!");
    wait(30);
    say("Mind the step.");
}

fn say(words: text) {
    front.text(2, 20, words);
    wait(1);    // the press that started this script is over
    while !pad.pressed.a { wait(1); }
    front.fill(2, 20, words.len(), 1, blank);
}

system talk if !script.running {
    if pad.pressed.a { run(greet); }
}
```

| | |
|---|---|
| `wait(frames)` | goes on after so many frames; systems run and the screen is drawn in between |
| `run(greet)` | puts a script in the queue; it starts after this frame's systems. `none` does nothing |
| `greet()` | an ordinary call: does what `greet` says and comes back |
| `script.running` | true for systems while a script runs or waits |

Any function can wait, also the bodies of `on start` and of other events. A system
cannot: the compiler refuses one that would wait, also through a call. The name of a
function that takes nothing and gives nothing is a value of type `script`, so a
component or a constant can hold one: `run(e[Talk].what)`,
`let DOORS: [script; 2] = [door_a, door_b];`.

One script runs at a time, in the order of `run`. The queue has 8 places, and more
are ignored. No frame passes between a script and the next in the queue, so one
that puts itself back must `wait` first, or the game stands still.

## The screen

Two **playfields** of 64x32 tiles, `back` and `front`, scroll independently;
sprites are drawn over both, except for [tiles that are `over()` them](#tiles-over-sprites). `screen.width` is 320 on Mega Drive and PC and 256 on
Super Nintendo; `screen.height` is 224. Lay things out from these constants.

| | |
|---|---|
| `front.put(x, y, tile)`, `front.get(x, y)` | one tile; positions wrap |
| `front.fill(x, y, w, h, tile)`, `front.clear()` | many tiles |
| `front.text(x, y, "HELLO")` | letters, drawn over sprites |
| `letter(code)` | the tile of one letter, for a text that appears bit by bit |
| `words.len()`, `words.at(i)` | the length of a `text`, and the ASCII code of a letter, or 0 outside |
| `front.number(x, y, value, digits)` | right-aligned, padded with 0; a `-` takes the first place |
| `front.map(x, y, LEVEL, TILES)` | a whole map; empty cells are left alone |
| `front.part(x, y, w, h, LEVEL, TILES)` | [a part of a map](#maps-larger-than-a-playfield), for a camera that moves over it |
| `front.part_over(x, y, w, h, LEVEL, TILES)` | the same with tiles over sprites |
| `front.scroll(x, y)` | the pixel of the playfield at the screen's corner |
| `screen.draw(STAR, frame, x, y, flip)` | a picture for this frame only, without an entity; the earlier one covers the later |
| `screen.draw_over(STAR, frame, x, y, flip)` | the same in front of [tiles that are `over()`](#tiles-over-sprites) |
| `screen.fade(level)` | brightness from 0 (black) to 15, and on to 30 (white): [light](#light-on-everything) on all that is seen |
| `screen.stage(STAGE)` | loads the graphics of a [stage](#assets); do it while the screen is dark |
| `screen.picture(DAWN)`, `screen.end_picture()` | shows [one picture](#a-picture-that-fills-the-screen) in place of the game, in as many colours as there are, and the game again |
| `screen.backdrop(color)` | the colour behind everything; ends a gradient |
| `screen.ticks` | frames since the start, wrapping (`u16`) |
| `t.over()`, `t.flip_x()`, `t.flip_y()` | a tile drawn over sprites, or mirrored |

### A picture that fills the screen

For a title, or a scene between two chapters, a game can show a picture in more colours than
its tiles and sprites have:

```rust
let DAWN = picture("gfx/dawn.png");

screen.picture(DAWN);
front.write(4, 24, "Dawn over the lake, long ago.");
// ... and after a while
screen.end_picture();
```

The file is 320 pixels wide and may have any number of colours. Each machine makes the best of it
when the game is compiled:

| | |
|---|---|
| PC | all colours, as they are in the file |
| Super Nintendo | 256 colours, chosen for the picture; it shows the middle 256 pixels |
| Mega Drive | 58 colours, each also darker and, in places, lighter (its shadow and highlight); near ones are mixed in patterns of dots |

- The height is 224 for the whole screen, or a multiple of 8 up to 184. Below a lower one, **text goes on the
  `front` playfield**, in rows that the picture leaves free, on black. That playfield is empty
  when the picture comes and again after `screen.end_picture()`. A picture of the whole screen
  leaves both playfields as they are.
- A field or a variable of the type `picture` that was never given one shows nothing: `screen.picture`
  then leaves the screen as it is.
- Nothing else is seen meanwhile: no sprites, no `back`, no scroll, no gradient, no spotlight.
  All of these go on once the picture is gone.
- `screen.fade` works as ever. On a Mega Drive the colours are coarser while it is dark or light.
- For the machine, a picture is a [stage](#assets): loading it turns the screen off for some
  frames, letters of the game are to be written again afterwards, and so is the backdrop
  to be set. `screen.end_picture()` loads the stage of before, `screen.stage(NEXT)` another
  one, and one picture can follow another. Stages and pictures are at most 128
  together; without stages, the game counts as one.
- [`examples/lake`](../examples/lake/src/main.rv) goes through three of them with a script.
- One picture takes up to 60 KiB of the cartridge, or less with [`pack_pictures`](#assets).
- A project with a [`[canvas]`](#the-canvas) or a 3D project cannot have any.

### Light on everything

`screen.fade` goes from black at 0 to the colours as they are at 15. From there on it adds white to
every colour, sprites and letters included, until all is white at 30. So an explosion can light up
the whole screen, and a picture can come out of the light instead of the dark:

```rust
let mut lit: u8 = 0;

fn explode() { lit = 8; }

system light {
    if lit > 0 { lit -= 1; }
    screen.fade(15 + lit);
}
```

A Super Nintendo does this without work, in 15 steps. A Mega Drive sends all colours again when the
level changes, and has 7 steps, so every second level may look like the one before.

### Tiles over sprites

A tile is behind all sprites or, with `over()`, in front of them all. To let
someone walk behind a tree, paint the ground and the tops of things apart, the tops
see-through where there is nothing, and scroll both playfields together:

```rust
back.put(x, y, GROUND.at(cell));
front.put(x, y, TOPS.at(cell).over());
```

A tile that is over sprites hides all of them, so a top is only what nobody can
stand in front of: the crown of a tree and not its trunk. Windows can share `front`
with the tops. Add the tile at the corner of the screen to their places, open them
while the picture stands still, and put the tops back when they close. `corner` in
[`examples/emberfall/src/ui.rv`](../examples/emberfall/src/ui.rv) does that.

What has to be in front of such tiles too, such as a bird over the trees, is drawn with
`screen.draw_over`. Two things to know of it:

- Which of two sprites is on top is still up to their order alone. Where one that was drawn
  *earlier* and is not over the tiles overlaps it, that one shows, or the tile that is over
  that one. So draw what is over tiles first.
- It covers texts as well, but on a Super Nintendo not those with letters of `[font] letters`,
  which are over everything there.

### Maps larger than a playfield

`front.part` shows what a map has from the cell `x`, `y` on, `w` cells wide and `h`
high, in the cells of the playfield with the same numbers, which wrap. Empty cells and
those outside the map become blank. A camera scrolls to the pixel of the map at the corner
of the screen, and draws the row or column that comes next:

```rust
back.scroll(view.x, view.y);
back.part(view.x / 8 + 41, view.y / 8, 1, 29, LEVEL, LAND);
```

It is the fastest way to a map on a screen: a cell takes a Super Nintendo about a quarter
of the time of a `put` with `at`, or less. To start a row or a column takes as long as 6 to
8 of its cells, so one long line is better than several short ones. If one map says what is on both playfields,
`LAND.from(n)` is the sheet from its tile `n` on. [`examples/rally/src/world.rv`](../examples/rally/src/world.rv)
draws a world of 128 by 128 cells this way.

### Letters of their own width

`front.text` puts every letter in a tile of its own, so an `i` is as wide as an
`M`. `front.write` sets them side by side by the pixel. The letters are drawn into tiles
that are set aside for them in `rivet.toml`:

```toml
[font]
file = "gfx/font.png"    # optional: without it, the built-in font
letters = 100            # tiles to draw letters into, 1 to 256
```

```rust
on start {
    let end = front.write(20, 3, "Will it fill the inn? ");
    front.write_number(end, 3, 42);
}
```

| | |
|---|---|
| `front.write(x, y, "Hello")` | a text; `x` is in **pixels**, `y` in tiles |
| `front.write_letter(x, y, code)` | one letter, for a text that appears bit by bit |
| `front.write_number(x, y, value)` | a number, without padding |
| `words.width()`, `letter_width(code)` | pixels, to centre a text or to wrap it |

The first three give the `x` behind what they wrote. The compiler measures the
letters: each is as wide as its ink and a gap of one pixel, and a character
without ink is 4 pixels wide. In a font of several colours, the darkest is taken
for a shadow and falls into the gap, unless a letter begins with it, as with an
outline.

Letters like `g` and `y` can hang below the line. A font has these tails in 96 more
tiles after the first 96, in the same order, so its picture is twice as high; most of
them are empty. A tail is drawn into the tile below its letter, and a letter without
one takes away what an older one left there. So lines are at least two tiles apart
with such a font, and nothing else belongs right below a line.
`front.text` leaves tails out.

These letters are drawn into the tiles set aside for them, as many as `letters`
says. On a Mega Drive they take room from the other tiles. PC and Super Nintendo have memory
for them beside the 1024 tiles of the playfields, the latter for 255 and under two
conditions: the font has at most three colours besides clear, and the
program never writes on `back`, nor uses `front.get` together with `back.put` or `back.fill`,
which could bring a letter there. Else they take room from those tiles there, too. A tile belongs to the cell a
letter was written to and is free again when that cell shows something else, so
clear a text as any other, with `fill`. Count one for each 8 pixels of text on the
screen, and one or two for each tail; when all are taken, the oldest text loses its tiles to the new one.

Where letters take room from other tiles, a [stage](#assets) whose pictures need it takes some of these, and has
fewer to draw letters into; one that leaves none is an error. A stage forgets the
letters drawn before it, so call `screen.stage` first and write after it. The tiles
of `front.text` are only in video memory if the program uses `text`, `number` or
`letter`.

A letter drawn covers what was right of it in its tiles and keeps what was left, so
write a line from left to right. It costs a console about a thirtieth of a frame,
many times a tile of `front.text`. Write a text when it changes, not in every frame.

### The canvas

A bitmap to draw into, for lines, shapes and solids in space:

```toml
[canvas]                                        # in rivet.toml
width = 224
height = 128
inks = ["#dbb692", "#924924", "#ffffff"]        # its colours, as #rrggbb
```

```rust
let mut turn: u8 = 0;

system show if canvas.ready() {
    canvas.clear();
    canvas.camera(turn, 24, 7.0);
    canvas.row(0, 2, -1.0, 0.0, 1.0, 2.0, 0.0, 0.0);     // points 0 and 1: far
    canvas.row(2, 2, -1.0, 0.0, -1.0, 2.0, 0.0, 0.0);    // points 2 and 3: near
    canvas.face(0, 1, 3, 2, 1);                          // a square on the ground
    front.canvas(6, 6);
    turn += 2;
}
```

A program has one canvas, set in `rivet.toml`. Its sides are multiples of 8, up to 256x224,
and it has 1 to 15 colours, the **inks**, numbered from 1; ink 0 is transparent and wipes. What is
drawn stays until `clear`, and later shapes cover earlier ones. Positions are `i16`
pixels from its corner, and what is outside of it is cut off.

| | |
|---|---|
| `canvas.clear()` | makes it transparent |
| `canvas.rect(x, y, w, h, ink)` | |
| `canvas.line(x0, y0, x1, y1, ink)` | |
| `canvas.triangle(x0, y0, x1, y1, x2, y2, ink)` | |
| `canvas.quad(x0, y0, x1, y1, x2, y2, x3, y3, ink)` | four corners without a dent |
| `canvas.edge(x0, y0, x1, y1)`, `canvas.fill(ink)` | any shape that each line crosses once: its sides, then its colour |
| `canvas.swap(ink, other)` | instead of `fill`: what has one of the two inks gets the other |
| `front.canvas(x, y)`, `back.canvas(x, y)` | shows it on a playfield, from the tile at `x`, `y` on |
| `canvas.ready()` | whether the picture shown last is complete |
| `canvas.width`, `canvas.height` | constants |

Corners go **clockwise**. A shape whose corners go the other way is seen from behind
and draws nothing. Shapes that share a side fit without a gap or an overlap.

`swap` saves shapes: a checked floor of 64 squares is one face and 8 strips that
change two inks. What has a third ink gets some other one, so swap where there are
only the two.

`front.canvas` sends a picture to the screen, which takes some frames; until it is
complete, the one before stays. **Wait for `canvas.ready()` before drawing the next**,
or it mixes with this one. The new picture is shown at the end of the first frame
in which `ready` is true, together with the sprites of that frame. A canvas of up to
16 tiles in height changes at once, and of a higher one the lower part may follow a
frame later. On a Mega Drive no part of a canvas is sent in a frame that changes
colours or fades, and on neither console in one that draws letters with `write`, so a
game that does this in every frame never gets to see it.

**Space.** `x` goes to the right, `y` up and `z` away. The camera looks at 0, 0, 0,
which is in the middle of the canvas:

| | |
|---|---|
| `canvas.camera(turn, tilt, distance)` | how far it is around, and how far above, in 256ths of a full turn, and its distance |
| `canvas.point(n, x, y, z)` | puts point `n`, of 256, in space |
| `canvas.row(n, count, x, y, z, dx, dy, dz)` | puts `count` points in a line, a step apart; much faster than one by one |
| `canvas.face(a, b, c, d, ink)` | a face between four points, clockwise as seen from its front; for a triangle, repeat the last |
| `canvas.swap_face(a, b, c, d, ink, other)` | the same, but `swap` instead of a colour |
| `canvas.wire(a, b, ink)` | a line between two points |
| `canvas.x(n)`, `canvas.y(n)`, `canvas.depth(n)` | where a point is on the canvas, and its distance, to put sprites into the scene |

Something of size 1 at distance 1 is 256 pixels large. Points and `camera` must come
in this order, and lengths, distance included, stay below 64. Nothing comes nearer
than 2: a camera does not go through things. There is no depth buffer, so draw what
is far first.

The canvas takes twice its tiles of the playfields' 1024 (1536 on Mega Drive, with
the sprites). A canvas of 224x128 is on its way for 3 frames on Mega Drive and 4 on
Super Nintendo, and a small face takes a console about a tenth of a frame. So let a
picture take its time over several frames, as [Chess 3D](../examples/chess) does, and
keep what moves in sprites. If nothing else moves, longer frames are quicker: the
picture before still goes up meanwhile. Music keeps its tempo however long a frame
takes.

### Lines with a colour or a scroll of their own

The backdrop can change its colour from line to line, and a playfield its scroll:
skies, copper bars, water, and clouds that pass at several speeds.

```rust
// Lines and their colours; those between are mixed.
let DUSK: gradient = gradient(0, color(16, 16, 64), 90, color(150, 60, 120), 223, color(255, 170, 90));
let COPPER: gradient = gradient(0, color(60, 0, 0), 8, color(255, 200, 90), 15, color(60, 0, 0));
// Up to 3 pixels each way, repeating every 32 lines.
let RIPPLE: wave = wave(3, 32);

system coast {
    screen.gradient(DUSK, 0);
    screen.bar(COPPER, 40 + sin_times(screen.ticks as u8, 20));
    back.scroll_lines(0, 48, (screen.ticks / 4) as i16);    // far clouds
    back.wave(150, 74, RIPPLE, screen.ticks);               // water
}
```

| | |
|---|---|
| `gradient(line, color, line, color, ..)` | made by the compiler: lines 0 to 1023, going up, and `color(..)` colours |
| `wave(pixels, lines)` | made by the compiler: 0 to 256 pixels each way, a period of 2 to 1024 lines |
| `screen.gradient(DUSK, from)` | behind everything, with its line `from` at the top; stays until `screen.backdrop` or another gradient |
| `screen.bar(COPPER, y)` | a short gradient over it; the earlier covers the later |
| `back.scroll_lines(y, h, x)` | these lines of the screen show the playfield from pixel `x` |
| `back.wave(y, h, RIPPLE, phase)` | these lines sway around the scroll of `back`; add to `phase` to move the wave |
| `DUSK.height` | the last line named, plus 1 |

[Copper Coast](../examples/copper) shows them all. `front` has the last two methods as
well. Both types are values: a variable can
hold the gradient of the hour, and a constant array waves that swell.

- What has a `y` is for **one frame**, as with `screen.draw`, so a system repeats it.
- Lines are those of the **screen**, not of the playfield.
- Gradients and bars show only where both playfields are **transparent**: leave
  the sky out of the picture.
- In one frame there can be 8 bars, and 8 `scroll_lines` and `wave` for each
  playfield; more are ignored. What is off the screen is cut off.
- The gradients and waves of a program share 16160 lines. A gradient takes as many
  as its height, and a wave its period and 223 more.

**What it costs.** A gradient that stays as it is takes a Super Nintendo about 4%
of a frame, and a Mega Drive 0.16% for each change of colour. That console has only
8 steps of each of red, green and blue, so a sky shows stripes, some 10 to 30. When
bars move, or the gradient does, the colours are made again: at least another 6% on
a Super Nintendo and 12% on a Mega Drive. A wave over the whole screen is about 9%
and 4%. A period that is a power of two is faster. Bars, bands and waves that are as in the
frame before are not made again and cost next to nothing, so a wave that need not move at
every frame can take its `phase` from `screen.ticks / 2`.

On a **Mega Drive**, nothing may take long just before a change of colour, or the
first pixels of that line keep the old one. In a program with gradients or waves,
each division therefore waits when a line is about to end. That makes one of 16 bits
about half as slow again (some 240 cycles instead of 160), and one of `fix` numbers
too. In a program with recordings it waits earlier: a short loop with one division took
up to three quarters longer than without a gradient, and a quarter longer without
recordings. Each slanted side of a shape on the canvas takes two. Multiplications do not wait:
one just before a change can leave up to 18 pixels at the left edge in the old colour.
In a gradient that is hard to see; avoid very many of them in a game with bars.
While a recording plays, 2 pixels may be late now and then whatever the program does.

The border above the picture has the colour of the first line, or in a frame that is
late, of the last.

### A light in the dark

On a Super Nintendo and a PC, a frame can show only what is in a circle of light. Elsewhere
there is only the backdrop, so make that black. The rim of the circle is half as bright as its
middle:

```rust
// Bright up to 54 pixels from the middle, and 12 more that are half as bright.
let LANTERN: spotlight = spotlight(54, 66);

system carry_light {
    screen.spotlight(LANTERN, hero_x, hero_y);
}
```

| | |
|---|---|
| `spotlight(bright, all)` | made by the compiler: two radii, `all` from 1 to 255 pixels, `bright` from 0 to that |
| `screen.spotlight(LANTERN, x, y)` | the light is around this corner between four pixels of the screen |
| `screen.spotlight_between(y, h, from, to)` | on these lines the light goes no farther than from pixel `from` up to `to`, and all of `front` is seen |
| `screen.spotlight_off(y, h)` | these lines are as without it |

- All of this is for **one frame**, so a system repeats it. A frame without
  `screen.spotlight` hides nothing. Said again in the same frame, it takes the place of the one before
  and of its lines.
- It hides **sprites and letters** too, and tiles that are `over()`.
- To show **a window for a text**, say `spotlight_between` for its lines, with the part of the screen beside it.
  Whatever else `front` has on them is also seen, so clear that where it is dark.
- The other two come after `screen.spotlight`. There can be 8 of them in a frame, and more are
  ignored. The later covers the earlier.
- `screen.fade` goes with it. Above 15, while [light](#light-on-everything) is added, the rim is
  as bright as the middle.
- A **Mega Drive** has nothing like it, and these methods are an error there. Put them in [a file for
  the other machines](#files-for-a-machine).
- On a **Super Nintendo** a program has either this or [a canvas](#the-canvas).

**What it costs.** A light that stays where it is on the screen takes a Super Nintendo about 6% of a frame. When it
moves there, a radius of 72 takes another third of one, and half with two windows for texts. So let the camera go along
with whoever carries it: then it only moves on the screen at the edge of a map.

## The machine

`target.pc`, `target.megadrive`, `target.snes`, `target.ps1` and `target.n64` are constants; an `if` on them
leaves only one branch in the program.

`targets` in `rivet.toml` names the machines a project is for, of `"pc"`, `"md"` and `"snes"`.
Only these are checked and built. Without it, that is all three:

```toml
title = "Star Catcher"
targets = ["pc", "snes"]
```

### Files for a machine

A source can have versions for certain machines, with their names of `rivet.toml` between
the dots:

| | |
|---|---|
| `src/veil.rv` | for all machines that have none of their own |
| `src/veil.md.rv` | instead of it on a Mega Drive |
| `src/veil.snes.pc.rv` | instead of it on a Super Nintendo and on the PC |

A machine gets one of them, and nothing of the others is in its game. If all machines of the project
are named, there need be no `veil.rv`. [Sound files](#sound) can have versions too, but `main.rv`
cannot. Systems run in the order of the common name: those of `veil.md.rv` where those of `veil.rv` would.

**What the other files use, each version must have**, in the same form as the first: `veil.rv` or, without it,
the first by name. This is checked:

- a function or an event with the same types of its values and its result, and one with `@place`
  also with the same names;
- a constant or a variable with the same type; the value and the length of an array may differ;
- an enum with the same names in the same order, a struct with the same fields. This is also so for a type that only
  shows in one of the others.

```text
src/veil.md.rv:1:1: `veil_covers` is missing; src/world.rv:385 uses it
src/veil.md.rv:12:4: `veil_follows` is `fn(i16)` here, but `fn(i16, i16)` in src/veil.rv:30
```

Anything else in a version is its own business, as are its systems and its bodies of `on`. So is what only files
use that no machine has beside the first version, such as a `dark.md.rv` that calls a helper of `veil.md.rv`. Tests and the debugger
run on the PC, and so know only its version.

**Pictures** can have versions too, as can the one of a font. The program and the maps go on naming the common one:

| | |
|---|---|
| `gfx/village.png` | for all machines that have none of their own |
| `gfx/village.snes.pc.png` | instead of it on a Super Nintendo and on the PC |

These two show [more colours at a time](#assets) than a Mega Drive, so where that has to mix two colours in dots,
their version can have the ones between. All versions of a picture are of the same size, with the same tile or
frame in each place, as the program and the maps count them. Nothing else has to be the same. This is checked:

```text
gfx/village.snes.pc.png is 256x192 pixels, but gfx/village.png 256x200; versions of a picture are of the same size
gfx/village.sness.png: there is no machine `sness`; between the dots are the machines that a file is for, of `pc`, `md`, `snes`
```

## 3D projects

3D projects run on a PC, a PlayStation and a Nintendo 64. [Your first 3D game](guide/first-3d-game.md) builds one step by step.

A project is for 2D or for 3D, which `kind` in `rivet.toml` says. It is `"2d"` if left out.

```toml
title = "Crate Yard"
kind = "3d"
targets = ["pc", "ps1", "n64"]  # all of these if left out
rate = 30                       # pictures a second on a console: 30, or 60 if left out
```

**Systems run 60 times a second on every machine**, so a game is as fast on each, and the PC always shows 60
pictures a second. With a `rate` of 30, a console shows what every second round of the systems draws, and leaves
out what the others draw. Drawing then has twice the time; the systems themselves do not. A game that needs more
time than there is runs slower.

Values, functions, entities, events, scripts, `pad`, `random`, `log` and [saved games](#saved-games) are the same in
both, and [sounds](#sound) are as well, with [more of them at once](#sounds-in-space).
What makes pictures is not: a 3D project has no playfields, sprites or canvas,
and says so where one is used. Its screen is 320x240 on all three machines. It has [stages of its own kind](#stages-in-space).

| | |
|---|---|
| `screen.backdrop(color)` | what is behind everything, black at first |
| `screen.text(x, y, "HELLO")` | letters for this frame only, 8 pixels wide and in front of everything; `x` and `y` are pixels, and may be off the screen |
| `screen.number(x, y, value, digits)` | right-aligned, padded with 0; a `-` takes the first place |
| `screen.write(x, y, "Hello")` | letters as wide as their ink and a gap of one pixel, so an `i` takes less than an `M`; else as `screen.text`. Returns the `x` behind them |
| `screen.write_letter(x, y, code)` | one of these, for a text that appears bit by bit. Returns the `x` behind it |
| `screen.write_number(x, y, value)` | a number of these, without padding. Returns the `x` behind it |
| `words.width()`, `letter_width(code)` | the pixels that `screen.write` takes, to centre a text or to wrap it |
| `screen.draw(TEXTURE, frame, x, y, tint)` | a frame of a [`texture`](#textures-and-boards) as large as it is, with its corner at a pixel, for this frame only. White leaves its colours as they are |
| `screen.ticks` | frames of the display since the start, wrapping (`u16`) |
| `screen.shows` | whether what this round of the systems draws is shown. With a `rate` of 30, a console [leaves every second one out](#3d-projects), and a game need not measure texts for it |

Letters and pictures lie over all meshes, and what is drawn later lies over what came before. A picture has at most 256x256
pixels, so one that fills the screen is two: 256x240 and 64x240.

`[font]` can name a [`file`](#assets) of its own, with up to 15 colours and none. For `screen.write`, the pixels around its
letters should be clear, as each is drawn with all 8 columns of its tile. Letters are measured
[as in 2D](#letters-of-their-own-width), but need no `letters` set aside, and tails in a second half of the font are not drawn.

### Places and ways

A `vec` is three `fix`: `x` goes to the right, `y` up and `z` away. `vec(1.0, 0.5, -2.0)` makes one, and `.x`, `.y`
and `.z` are its parts, which can be changed where it is stored. It can be a field, an element of an array, a
constant, a parameter and a result.

| | |
|---|---|
| `a + b`, `a - b`, `-a`, `a * 2.0`, `a == b` | for each of the three; `+=`, `-=` and `*=` too. The number is on the right |
| `a.length()` | how long it is, also between two places: `(a - b).length()` |
| `a.normal()` | the same way with a length of 1; one without a length stays |
| `a.dot(b)`, `a.cross(b)` | the products |
| `a.yaw()`, `a.pitch()` | the angles of a camera that looks this way |
| `a.turned(yaw)` | turned about `y` |

Angles are `u16`, with 65536 for a full turn, so that they wrap by themselves. `yaw` turns to the right and `pitch`
down.

### Components in space

| Component | |
|---|---|
| `Pos { at: vec }` | where an entity is |
| `Turn { yaw: u16, pitch: u16, roll: u16 }` | how its model is turned: rolled, then pitched, then yawed |
| `Model { mesh, tint, behind: fix, size: vec }` | a [mesh](#meshes) with its middle at the `Pos`. White, which is the `tint` at first, leaves its colours as they are. `size` is how many times as large it is along each of its own axes, from 0.25 to 4 |
| `Figure { figure, plays, tick: u16, still: bool, tint, size: vec, glide: u8 }` | a [model in parts](#figures) that moves, standing on the `Pos` |
| `Board { texture, frame: u8, size: fix, tint }` | a [flat picture](#textures-and-boards) that stands on the `Pos` and faces the camera |

Whatever has a `Pos` and one of the others is drawn after the systems.

**Faces are sorted by the distance of their middle**, from the farthest to the nearest, so that large ones beside small
ones may cover what they should not. The ground would hide the feet of what stands on the far half of one of its
faces. `behind` counts the faces of a model as so many units farther away, up to 15: for a ground, about the length
of a face. [`rivet models`](guide/checking.md#models) tells how well the models of a project are sorted.

That is so on a PlayStation. On a PC and a Nintendo 64 each pixel has a depth, so that what is nearer covers what is
farther, even where things go through each other. `behind` moves things only by a 16th there. Of things that lie on each
other, the one with less of it is seen.

### The camera and the light

| | |
|---|---|
| `camera.at` | the place the picture is seen from, a `vec` that can be changed |
| `camera.yaw`, `camera.pitch` | where it looks |
| `camera.look(at)` | turns it to a place |
| `space.light(way, light, shade)` | light that shines along `way`, its colour, and the colour that is everywhere. Without it everything is as bright as it is |
| `space.lamp(at, reach, color)` | light [around a place](#lamps), for this frame only |
| `space.fog(from, to)` | things begin to take the colour of the backdrop at the first distance, and are gone at the second. What is behind it takes no time |
| `space.lens(distance)` | how strongly far things shrink: how many pixels something one unit wide has at a distance of one unit, 64 to 1024. 256 at the start |

They stay until they are changed, but for lamps. **Nothing is seen** that is nearer than half of `distance / 256` units, so a player
should not come closer to a wall than 0.7, or farther than 256 units. If a frame is full, which on a PlayStation is after
630 to 3,276 faces, the rest is left out: faces with a texture, a colour for each corner and fog take the most. A PC has
room for four times as many, and says when a PlayStation has not.

Things can also be drawn without an entity, for one frame:

| | |
|---|---|
| `space.draw(MESH, at, yaw, pitch, roll, tint)` | a mesh |
| `space.board(TEXTURE, frame, at, size, tint)` | a board |

`space.on_screen(at)` is the pixel where a place is seen, for a bar or a word over somebody: a `vec` with `x` and `y` for
`screen.draw` and `screen.text`, and in `z` how far into the picture it is. That is 0 if the place is behind the camera
or more than 256 units away. Beside the picture, the pixel is one that `screen` has not. Ask after the camera is moved:

```text
system names {
    for (pos: Pos, foe: Foe) {
        let seen = space.on_screen(pos.at + vec(0.0, 2.0, 0.0));
        if seen.z > 0.0 { screen.number(seen.x as i16 - 8, seen.y as i16, foe.life as i32, 2); }
    }
}
```

```text
let CRATE = mesh("models/crate.mesh");

on start {
    camera.at = vec(0.0, 2.0, -6.0);
    camera.look(vec(0.0, 0.0, 0.0));
    spawn(Pos { }, Turn { }, Model { mesh: CRATE });
}

system spin {
    for (turn: mut Turn) { turn.yaw += 256; }
}
```

### Lamps

`space.lamp(at, 8.0, color(255, 180, 90))` adds light around a place to that of `space.light`: a lantern, a fire, a
shot. It is strongest at the place and gone at its reach, which is 2 to 64 units. A lamp shines for one frame, on what is
drawn after it: levels, models of entities, and what is drawn by hand further on. So call it in a system, in each round:

```text
system lantern {
    for (pos: Pos, Hero) { space.lamp(pos.at + vec(0.0, 1.5, 0.0), 9.0, color(255, 180, 90)); }
}
```

- There are up to four in a frame. The rest is left out, and the game view of BitStudio says so while it happens.
- **A mesh that a level puts** gets the light at each of its corners, which the machine blends in between. So a floor
  needs corners: with one every 4 units, a reach of 8 or more looks round. On a floor that is one large face
  whose corners are out of reach, a lamp in the middle is not seen at all.
- **Any other mesh** gets one amount of light, for the distance of its middle, most of it on the side of the lamps.
- Boards are not lit. Give them a `tint`.
- In a mesh that is more than 120 units across, a reach below 8 is rough. Smaller meshes are exact enough for any.
- Lamps shine through walls. Make lights that are always there with colours at the corners of a mesh,
  which take no time.
- Meshes of a level in the light of lamps get a colour for each corner, and [take more](ps1-hardware.md#what-a-face-costs) of
  the list and of the time. Three lamps take a PlayStation no longer than one. The level editor says in its status bar how much
  that is at most, from where its camera is.

### Textures and boards

`let FIRE = texture("gfx/fire.png", 16, 32);` is a picture for boards, with the width and height of its frames, which
are counted from left to right and then down. `texture("gfx/tree.png")` is one frame. Boards are `size` units high, up to
32, and as wide as their frame is then. Light does not change them; `tint` and fog do. After the last frame comes the
first.

Pictures on boards and on meshes are PNG files of at most 256x256, with up to 255 colours and none. Those with up to 15
colours and none take half the room of others. A PlayStation has room for 704 KiB of them, 22 pictures of 256x256
with 15 colours; `rivet size` tells how much is taken.

A last value says how a picture is [mixed](#water-glow-and-shadows) with what is behind it:
`texture("gfx/fire.png", 16, 32, add)`, `texture("gfx/web.png", half)`.

**Textures bend** a little on faces that go away from the camera, because a PlayStation knows nothing of their depth
while it draws. The PC and a Nintendo 64 do know it, and theirs stay straight. The editors draw like the
PlayStation, so that they show how much a texture will bend there. Faces with a texture that are nearer than 12 units are cut into pieces while
the game runs, so that a wall may be made of large faces. Textures do not repeat on a face: 3 or 4 units
with one picture of 32x32 is a good size.

### Meshes

`let CRATE = mesh("models/crate.mesh");` is a solid shape from a text file, which [the mesh editor](guide/ide.md#a-mesh-of-your-own) writes too:

```text
# A box without most of its sides.
texture wood gfx/wood.png

point a -1  1 -1
point b  1  1 -1
point c  1 -1 -1
point d -1 -1 -1
point top 0 2 0

face a:0,0 b:32,0 c:32,32 d:0,32 texture=wood
face top b:#ff8000 a #ffffff
```

- `texture NAME FILE` names a picture from the project's folder. With frames, it [moves](#textures-that-move).
- `point NAME x y z` is at most 127 units from the middle.
- `face` has three or four corners, **clockwise from where it is seen**; from behind it is not there. On a texture, each
  corner says which pixel it lies on. A corner may have a colour of its own, `b:#ff8000` or `b:32,0:#ff8000`; a
  colour at the end is that of all others. Textures are tinted by it.
- `mix=half` or `mix=add` behind the corners [mixes](#water-glow-and-shadows) the face with what is behind it.
- A mesh has at most 1024 points and 2048 faces. `#` and a space begin a comment.

`mesh("models/tree.obj")` reads an **OBJ file**, as Blender, Blockbench and most other programs export them. Its
materials are in the file that it names (`mtllib`), beside it: the colour of one (`Kd`, as on a screen; Blender's own export writes it darker), or its picture (`map_Kd`) with a
path from that file. A material that is not solid (`d` below 1, "Alpha" in Blender) becomes `mix=half`, however solid it is.
Colours of points are read too. `z` is turned around, as it comes towards the viewer in these
files. Faces with more than four corners are cut, and a texture may lie anywhere but not
repeat on a face. Where the corners of a face have normals (`vn`) that differ, as after "Shade Smooth", its
[light is smooth](#light-on-round-things); all others are worked out anew. There is no scale: export with one unit for each of the game's.

A program has at most 1024 meshes, with each frame of a `texture` as one, and 256 pictures.

#### Water, glow and shadows

A face, or a picture of a `texture`, covers what is behind it, or is mixed with it in one of two ways:

| | | For |
|---|---|---|
| `half` | half of its colour, and half of what is behind it | water, glass, webs; black for shadows |
| `add` | its colour is added to what is behind it, so black is nothing | fire, sparks, beams of light |

```text
face a b c d #000000 mix=half
face e:0,0 f:32,0 g:32,32 h:0,32 texture=water mix=half
```

- How strong it is, is its colour: `add` with a dark colour or tint is a faint glow. `half` is always half.
- Light and lamps fall on such faces as on others. A glow that is to shine in the dark is best a board, on which none
  falls.
- In the fog, what is added fades away, and the rest takes the colour of the fog.
- On a Nintendo 64 `add` is softer on what is bright already: there a sum beyond the brightest would begin anew at black.
- The machine draws the farthest first, and on a PC and a Nintendo 64 what is mixed after all else. What is mixed and
  as deep as something else lies over it; a shadow on a large floor needs a floor with some `behind`, like feet.
- What is behind is drawn as well, so much of the picture seen through several faces takes the drawing chip long.

#### Textures that move

`texture water gfx/water.png 32 32 8` in the file of a mesh is a picture of several frames, here of 32 by 32 pixels, which
are counted from left to right and then down. Each is seen for 8/60 of a second, and after the last comes the first.
The corners of faces lie on one frame, so they go up to 32 here. The program has nothing to do for it.

- The sides of a frame are multiples of 4, and its time is 1 to 255. The frames fill their picture.
- All meshes that name the same picture with the same frames move together. The same picture with another time moves
  apart from it.
- A program has at most 16 such textures. Each takes room for one frame more than its picture has.
- They move also while the game stands still, and in a stage they begin with the first frame. The level editor shows
  the first.
- An OBJ file has no words for this. Boards have theirs in the program: count their `frame`.

#### Light on round things

Each face has one brightness, for the way it looks. A line `smooth 60` in the file of a mesh spreads light over the
edges where two faces turn by no more than 60 degrees, so that something round looks round; sharper edges stay as they are.
The number goes from 0 to 180. An OBJ file brings this with it.

A point on a sharp edge counts once for each side of it, also among the 1024 of a mesh. Faces with smooth light [take
more](ps1-hardware.md#what-a-face-costs) of the list and of the time, like those with a colour for each corner.

### Figures

`let HERO = figure("models/hero.figure");` is a model in parts, with its movements. The file is text, and
[Blender can write it](guide/figures.md):

```text
# Somebody who can stand, walk and fall.
part body   models/body.mesh   0 0.9 0
part head   models/head.mesh   0 0.6 0       on=body
part arm    models/arm.mesh    0.25 0.45 0   on=body
part hand   0 -0.5 0           on=arm

move stand
pose 60

move walk
pose 8  arm=0,30,0
pose 8  arm=0,-30,0  body=0,0,0,0,0.05,0

move fall once
pose 6  body=0,-40,0
pose 6  body=0,-90,0,0,-0.8,0  arm=off

moves models/people.figure
```

- `part NAME FILE x y z` puts the middle of a mesh there, counted from the middle of the part that it is `on`, or from
  the place of the figure. **A mesh turns about its middle**, so that of an arm is its shoulder. A part without a file is only a place, such as
  a hand that holds something. A part is written after the one that it is on.
- `move NAME` begins a movement. It starts again at its end, or stays there if it is only `once`. The first of the
  file is the one that a figure begins with.
- `pose TICKS` holds the parts for so many 60ths of a second, 1 to 255. `arm=yaw,pitch,roll` turns a part, and all that is on it, in
  **degrees**, in the order of a `Turn`; three more numbers move it. `arm=off` leaves it out, with what is on it. All others are as they were
  put. A figure jumps from one pose to the next unless its `glide` is set. 15 in a second look like the games of the time.
- `moves FILE` takes the movements of another figure that this one has none of the same name for, for the parts
  with the same names. So all people can share a walk. Those that the other one takes itself are not among them.
- A figure has at most 16 parts and 64 movements, and a movement 128 poses. No part is more than 63 units from the place of
  the figure. A program has at most 255 names of movements, and as many of parts.
- All poses of a program that differ have at most 65,535 parts together, also counting those that are off. That is 9,362 poses in seven parts. On a
  PlayStation the memory ends first: a pose in seven parts, all of them different, [takes 230 bytes](rivet3d-plan.md#what-emberfall-undergrounds-asks-for).

```text
let HERO = figure("models/hero.figure");

on start {
    spawn(Pos { }, Turn { }, Figure { figure: HERO }, Hero);
}

system walk {
    for (figure: mut Figure, Hero) {
        figure.plays = if pad.up { movement("walk") } else { movement("stand") };
    }
}
```

| | |
|---|---|
| `movement("walk")` | the movement with this name, of whatever figure plays it. One that has none [does its first](#a-movement-that-is-lacking). A name that no figure has is a mistake |
| `figure.plays` | what it does. Another one begins at its first pose; the same one goes on |
| `figure.tick` | how far it is, in 60ths of a second. Set it to 0 to begin again, or give a new figure another number, so that a crowd does not walk in step |
| `figure.still` | while it is true, the figure is held as it is |
| `figure.glide` | 0 at first: poses follow each other without anything in between. With 8, each part goes on from one pose to the next, and takes 8/60 of a second from what it did last into another movement, which goes on meanwhile. Poses 4 to 6 ticks long are enough then |
| `space.over(who)` | whether a movement that is `once` has come to its end. If the figure lacks it, that is as soon as it begins, so nobody waits for ever |
| `space.part(who, "hand")` | where the middle of a part is, for what a hand holds or throws. Without such a part, it is the place of the figure |
| `space.swap_part(who, "hand", HAMMER)` | gives a part of `who` another mesh, also one that is only a place |
| `space.hide_part(who, "scarf")` | the part is not drawn; what is on it still is |
| `space.tint_part(who, "coat", tint)` | tints a part, on top of the `tint` of the figure |
| `space.reset_part(who, "hand")` | the part is as it is in the file again |

- A part stays changed until it is changed again, whatever the figure plays, and all of them can be. Another `figure`, or a new
  `Figure`, has none of it. What a pose leaves out with `off` stays out.
- What tells the game that a blow lands is `tick`: `if figure.tick == 12 { .. }`.
- With a `glide`, a point goes straight from where it is in one pose to where it is in the next, so a limb that turns by more than about 60 degrees
  is a little shorter on the way. `space.part` is where the part is seen. A part that is `off` in one of the two does not glide.
- A `movement` is a value: it can be in a component, an array or a constant.
- A figure is lit as models are, with one amount from [lamps](#lamps) for all of its parts. It costs about as much as
  its parts would as models, whatever they are on.
- Parts are meshes of their own, so their faces are sorted among each other. A part that reaches into another shows through it,
  so let a leg end where the coat does, and close both.

#### A movement that is lacking

Figures that share code need not have the same movements: `movement("guard")` is right if any figure has it. One that does not
does its first movement instead, and `space.over` is true for it at once. It is told in two places:

- **As a warning**, in BitStudio and in [`rivet check`](guide/checking.md), where a `Figure { figure: RAT, plays: movement("guard") }` is given to
  `spawn` or `add` and both values are constants.
- **In the game view** of BitStudio, below the picture, for as long as a figure plays such a movement, however it came to it. It says so also for one that is not seen.

### Levels

`let YARD = level("levels/yard.level");` is a place to be: meshes that stand there, light and fog, and
[things](#things-in-space). It is a text file:

```text
# The yard at dusk.
light 0.5 -0.8 0.4 #ffd6aa #605c80
fog 4 15
backdrop #585070
near 40

mesh ground models/ground.mesh
mesh crate models/crate.mesh

put ground 0 0 0 behind=3
put crate -6 0 7.5 yaw=1200 tint=#ffe0c0
put crate 2 0.5 1 ghost
put crate 0 0 9 name=gate

thing gem 3 0.8 4 phase=9000
```

- `light`, `fog` and `backdrop` are what `space.light`, `space.fog` and `screen.backdrop` do. What is left out is as in
  a new program: as bright as it is, clear, and black.
  The three numbers for the way of light go from -500 to 500.
- `mesh NAME FILE` names a mesh for the lines below.
  `mesh NAME FILE beyond 26 OTHER` draws the mesh in the other file where its place is farther ahead of the camera than that:
  one with fewer faces, for what is small in the picture. What one walks into is always the first.
- `put NAME x y z` puts one there. `yaw`, `pitch` and `roll` turn it, and `tint` and `behind` are those of a `Model`.
  Whoever walks into it is [stopped](#floors-and-walls), but not by a `ghost`. One that is `hidden` stops and is not seen.
  A `name` is for [switching it](#rooms) on and off; several may have the same.
- `thing KIND x y z` places a thing. `near` is how far from the camera things live, 40 if left out.
- Places are at most 500 units from the middle, with up to three digits after the point. A level has at most 512 meshes
  put in it and 512 things. `#` and a space begin a comment.
- What all levels of a program have in common are tables with at most 65,535 numbers each, for their floors, their walls and
  the squares that these are found by. That is some 40 levels with 320 faces on 68 by 52 units.

| | |
|---|---|
| `space.open(LEVEL) -> u8` | takes away all that is open with its things, and opens this one. Gives the number of its [room](#rooms) |
| `space.close()` | takes away all that is open and its things; light, fog and backdrop stay |

What was put in a level is drawn as long as it is open and in sight, and is no entity: it takes no room among them and does
not move. Whatever moves is a thing. Levels are values: `let YARDS: [level; 2] = [FRONT, BACK];`.

### Rooms

Up to eight levels can be open at once, each in a *room*: at a place, turned and mirrored as you like.

| | |
|---|---|
| `space.add(LEVEL, at, quarters, mirrored) -> u8` | opens one more level and gives the number of its room, or 0 if there are eight. It is mirrored first, left for right, then turned by quarters to the right, and then moved by `at` |
| `space.remove(room)` | takes away a room and its things |
| `space.switch(room, "gate", on)` | switches all meshes of a room that have this `name` in the file of its level |

```text
let here = space.open(HALL);
let next = space.add(HALL, vec(0.0, 0.0, 24.0), 2, true);
space.switch(here, "gate", false);
```

- `space.floor` and `space.slide` know all rooms. A place in one is a place in the world.
- **Light, fog and backdrop** are those of the level that was opened, also for what is added.
- **Things** are placed in their room, and those of two rooms are apart even if both are of the same level. A `u16`
  that is called `yaw` is turned with the room; other values are as the file has them.
- **Switched off** means that a mesh is not drawn, is no floor and stops nobody. In a room that was just opened, everything is on. The
  name is written as a string. One that no level of the program has is a mistake; if only the level in this
  room lacks it, nothing happens. A program has at most 255 names.
- Switching moves nothing. While a door falls, leave the mesh off and move an entity; and look who stands
  there before you switch it on, as walls push only those who come from their front.

### Stages in space

A PlayStation has 2 MiB of memory for the program and all it shows, and 1 MiB for pictures, of which textures have 700 KiB.
What is never needed together can take turns:

```rust
let CAVES = stage(CAVES_LEVEL, RAT, WALLS);     // names of levels, figures, meshes and textures
let TOWER = stage(TOWER_LEVEL, KNIGHT, BRICKS);

on enter_tower { screen.stage(TOWER); space.open(TOWER_LEVEL); }
```

- A level brings all meshes that are put in it, a figure its parts, and a mesh its textures. **What no stage names is always there**,
  such as the hero. What several name is in each of them. A stage can name others, and has all that is in them.
- The first stage as written, in `main.rv` and then in the other files by name, is there from the start. A program has at most 128, and they are values, as in
  `let PLACES: [stage; 2] = [CAVES, TOWER];`.
- **What is not there is not drawn**, and nothing says so. Its floors, walls and things are still there, as only meshes and textures come and go.
- `screen.stage` waits until all has come: at once on the PC, nearly so from the cartridge of a Nintendo 64, and on the PlayStation a second for each 300 KiB, once the drive has found the place. The last
  picture stays meanwhile and the song goes on. What was drawn before in the same round is not shown, and no time passes for the game.
  A stage that is there already does not come again.

**A PlayStation game with stages is a disc**: two files, `.bin` with the data and `.cue`, which emulators open. Without
stages it is a single `.exe`. Every bought disc also begins with data of Sony's that may not be copied. Ours leave it empty, so they run in
emulators, on modified consoles and from replacements of the drive. **A console as it was sold does not start them.**

### Things in space

They are as [in a map](#things-in-a-level), with an `@place` before the function that makes them. The place is one value:

```text
@place(GEM) fn gem(at: vec, phase: u16 = 0) -> Entity {
    spawn(Pos { at: at }, Turn { }, Model { mesh: GEM }, Gem { phase: phase })
}
```

- `@place(life, MESH, yaw)`, `@place(life, FIGURE, yaw)` or `@place(life, TEXTURE, frame, size)` says how an editor shows it.
- Things come and go by themselves around `camera.at`; there is no `things.look`. When the camera jumps, as into a new
  level, all that is near is there at once. While it walks, 8 things are looked at in each frame, so that one of
  512 may be a second late.
- A value in a level has no spaces, unless it is between quotes: `way=vec(0.0,4.0,1.0)`.
- `things.count(LEVEL, gem)` is how many a level has.

### Floors and walls

Faces of the meshes that are put in a level are what one stands on and is stopped by. Faces that rise by 45° or
less are floors, steeper ones are walls, and those seen from below are neither.

| | |
|---|---|
| `space.floor(at) -> fix` | how high the highest floor is that is not above `at`; -1000 if there is none |
| `space.slide(from, way, reach, high) -> vec` | where one comes to who goes `way` and stays `reach` away from the walls, sliding along them |

```text
let knees = space.slide(feet + vec(0.0, 0.4, 0.0), way, 0.7, 1.2);
feet = vec(knees.x, space.floor(knees), knees.z);
```

- `slide` looks at the walls between `from.y` and `from.y + high`. Beginning at the knees makes everything below them a step.
- `reach` is at most 6 units, and more than 2 takes longer: 7 times as long with 4, and 25 times with 6. Nothing is stopped by a mesh that an entity has: compare places, as for what is flat.
- A wall is upright for `slide`. One that leans stands where it comes out farthest.
- Both look only at what is in one square of the ground, so that a large level is as fast as a small one.
  A crowd in one place is not: make what is only to be looked at a `ghost`, and put a simple `hidden` mesh in its stead.

## Assets

```rust
let BALL = image("gfx/ball.png", 8, 8);     // frames of 8x8 pixels
let BRICKS = tiles("gfx/bricks.png");       // 8x8 tiles, numbered row by row
let LEVEL_1 = map("maps/level1.map");
```

A value of an asset type is made by calling the type's name. `image`, `tiles`, `map`,
`stage` and `picture` can only be the whole value of a `let` at the top of a file, without `mut`;
the type may be written, as in `let BALL: image = image("gfx/ball.png", 8, 8);`. A path
is written as a string, and the numbers of an `image` as plain numbers. The names
are constants like any other: they can be elements of an array.

The font is a setting of the project and not a value. `file` under `[font]` in
`rivet.toml` replaces the built-in one: 96 tiles from the space on.
[Letters of their own width](#letters-of-their-own-width) are set aside there too.

A `.map` file starts with `map WIDTH HEIGHT` (1 to 1024 and 1 to 256), then has one line
per row of tile numbers (0 to 16383), `.` for an empty cell. `#` starts a
comment. The comment `# tiles gfx/bricks.png`, before the first row, names the
tile set the map editor draws the map with; the compiler ignores it, and the
program chooses the tiles it really loads. `# block 64` tells the editor that a cell
is a square of 64 pixels of that sheet (8, 16, 32 or 64), for games that put their
maps together from blocks, and `# snap 16` on what grid things are placed. The editor keeps the other comments
and blank lines: those above the header, above a row and after the last row, and
a comment at the end of a row, which goes only if a resize removes the row.

Paths are relative to the project. An image may use 15 colours and transparency.
A tile sheet may use more, but each of its 8x8 tiles only 15. Together, pictures
must fit in the palettes of the machine, of 15 colours each, which the compiler arranges:

| | for tiles | for images | colours that a sheet may use |
|---|---|---|---|
| Mega Drive | 4 for both together | | 60 |
| Super Nintendo, PC | 7 | 4 others | 105 |

So what fits on a Mega Drive fits everywhere. For the others there can be [versions of a
picture](#files-for-a-machine) that use what they have.

`BRICKS.at(n)` is tile `n` of a sheet, and `BRICKS.from(n)` the sheet without the tiles before that. A sheet with at most 15 colours and 256
tiles is simple: its name is a `tile`, and `BRICKS + n` is the same as `BRICKS.at(n)`.
In a table (`let LANDS: [tiles; 2] = [BRICKS, FOREST];`), in a field of a struct, and where a function gets
`tiles`, it is one of these, too. A function can give such a sheet if one of these can hold it.
Larger and richer sheets are paintings, of the type `tiles`: a tile
that they repeat, mirrored or not, is in video memory once, and `n` is looked up.
The paintings of a program have at most 65535 tiles in all.

Graphics that are never on the screen together can take turns in video memory:

```rust
let FOREST = stage(TREES, WOLF, HERO);      // names of `tiles` and `image` assets
let CASTLE = stage(WALLS, GUARD, HERO);

screen.fade(0);
screen.stage(CASTLE);
```

Each stage has video memory and all palettes for itself. Whatever no stage names
is in all of them, and so is the font if it is used. A [picture that fills the screen](#a-picture-that-fills-the-screen) is a stage for itself. The first stage as written, in
`main.rv` and then in the other files by name, is there from the start.
`screen.stage` turns the picture off while it loads, which takes some frames.
Stages are values: `let PLACES: [stage; 2] = [FOREST, CASTLE];`. A program has at
most 128.

A stage can name others, before or after them, and has all that is in them. So what goes together
has one name, which can stand for something else in a [file for a machine](#files-for-a-machine):

```rust
let RAIN = stage(DROPS, CLOUDS);           // in another file, it could be `stage(DROPS, PUDDLES)`
let FOREST = stage(TREES, WOLF, RAIN);
```

A recoloured copy of a sheet, such as a forest by night, is stored once on every
machine, so it costs almost nothing. The two pictures have the same size and, for
`image`, frames of the same size, and each colour of one stands for exactly one
colour of the other, in the same pixels. That has to hold for the colours the
machine can tell apart: two colours of either picture that look the same on the
Mega Drive spoil it there. The copy also needs the same palette entries as the
first, which it gets if they are free in its stages; give it the company the first
has. If it cannot, it is stored like any other sheet.

A sheet has one place in video memory, the same in all the stages that it is in. So a
sheet that a full stage shares with an empty one can lie behind all the pictures of the
full one, and the empty stage cannot draw letters into anything before the last of its
tiles: a menu with few pictures of its own may have the least room for
[letters](#letters-of-their-own-width) of all. `rivet size`, and the memory panel of the
IDE, name the stage that has the least room and say how many tiles it leaves. If that is
too few, give the stage a copy of the sheet for itself: another file with the same
picture, under another name, that only this stage names. It takes room in the cartridge
only once if it is stored like a recoloured copy.

When the cartridge is full, `rivet.toml` can have its pictures packed:

```toml
pack_pictures = true            # above [font] and [canvas]; it is false if left out
```

Consoles then unpack the tiles of a stage when `screen.stage` loads it. The pictures are the
same, but a stage takes longer to come. In Emberfall, whose cartridge is more pictures than
anything else, they shrink to about half on a Mega Drive and to two thirds on a Super
Nintendo, and most stages load in 10 to 12 frames instead of 2 or 3. It takes about 2 KiB of
work RAM. Frames that are sent while the game runs, as below, stay as they are. A 3D project
has no such setting.

A game that has to compute a lot can bring a processor with it, on its Super Nintendo cartridge:

```toml
snes_chip = "sa1"               # above [font] and [canvas]; there is none if left out
```

The game then runs on an SA-1, which is several times as fast as the console. Other machines
do not care. This is a prototype: it has no saved games, no values for single lines, no
spotlight and no images with a number of frames, and `rivet build` says so if a game needs one.

All frames of an `image` are in video memory, although few of them are on the screen
together. A 4th number says how many *different* ones are, at most, and only those get
room there:

```rust
let HERO = image("gfx/hero.png", 24, 32, 3);    // three of all its frames at once
```

A frame is sent when it is drawn and not there yet, just before the picture that shows it.
Nothing else changes: any frame can be drawn at any time, and the machines show the same.

- Frames that look alike count once, and so does one that is drawn many times. What is
  wholly off the screen does not count.
- If a program draws more different ones, the PC stops and says so. The consoles leave out
  those that are too many.
- A blank has time for a certain number of tiles. A frame of `w` by `h` tiles takes
  `w * h + 4` of the 160 on a Mega Drive, and `h * (w + 1) + 2` of the 120 on a Super
  Nintendo: 10 or 6 figures of 24x32 can change at once. If more is to be sent, with new
  letters, changed cells and a canvas on its way, the picture before stays for one blank
  more, or several, and `screen.ticks` counts them.
- While the picture stays, frames may only be sent to room that it does not use. If there
  is too little of that, a figure can change a moment too early. Room for one or two more
  avoids it.
- An image that is not in the current stage is not drawn if it has such a number. Those
  without one show whatever is in its place.

`rivet size` says for the fullest stage which pictures take the most room, and how much of
a tile sheet is ever within one screen of a map.

Constants: `BALL.width`, `BALL.height`, `BALL.frames`,
`LEVEL_1.width`, `LEVEL_1.height`. A map is stored as blocks of 2 by 2 cells:
all maps of a program have at most 65536 blocks, and 16384 different ones, the empty one
among them. Past 16384 blocks or 4096 different ones, reading any map of the program
takes up to a third longer. `LEVEL_1.at(x, y)` is the tile number there
as an `i16`, or -1. Maps are values: `let LEVELS: [map; 2] = [LEVEL_1, LEVEL_2];`

### Things in a level

What stands in a level is placed in the map editor. The map can name the functions
that have an `@place` before them:

```rust
@place(near, DRONE, 0, -8, -8)
fn drone(x: i16, y: i16, reach: i16 = 24) -> Entity {
    spawn(Drone { x: x, y: y, reach: reach })
}
```

- Its first values are the place, `x: i16, y: i16`, in pixels of the level. More can
  follow, with or without a usual value. Only a function with `@place` can have usual
  values, and only a map can leave values out: code calls it like any function, with all
  of them.
- It gives the entity that it made, or `none` if it made none, or has no result.
- In `@place(life, image, frame, x, y)` everything can be left out from the end on, and the
  life also alone. `@place` by itself needs no parentheses.
- The life is `near`, `again` or `always`, and says when it is there; without one, `near`.
- The rest is how the editor shows it: the image, what frame, and where from its place. It
  may use the function's values. It costs the program nothing, and changes nothing of what
  the thing looks like in the game.

The map has a line for each, below its rows. At most 512 fit in one map:

```text
margin 48
thing drone 456 184 reach=40
thing drone 900 120 always
```

A value is what a constant can be: a number, `Item::Key`, the name of a script. A `script`
can also be a call with such values, of a function that gives nothing or of an event. So one function is
enough for all doors, and where a door leads is written at the door:

```text
thing way 160 128 to=warp(Area::Village, 21, 31, Dir::Up) wide=2
```

Things with the same call share one script. Space is allowed between the parentheses and in a `"text"`.
In code the name of a function is all that a `script` can be: `let DOORS: [script; 2]` takes no calls.

A life after the place goes before the one of the declaration.

| | |
|---|---|
| `things.open(LEVEL)` | takes away the things of the level before, and makes the `always` things of this one |
| `things.look(x, y)` | once per frame: the pixel of the level at the corner of the screen. Makes what comes near and takes away what is far |
| `things.clear()` | takes away all things, and closes the level |
| `things.count(LEVEL, drone)` | how many a level has, there or not |

| Life | It is made | It is taken away |
|---|---|---|
| `near` | when its place comes near the screen. Once the game despawned it, never again | when it is no longer near |
| `again` | like `near`, but what the game despawned is back the next time its place comes near | when it is no longer near |
| `always` | when the level opens | when the level closes |

Near is at most `margin` pixels beyond the screen, 64 unless the map says otherwise. A
thing goes when neither its place in the level nor its `Pos` is near the screen, so an
enemy that follows the player stays. A system needs no test for what is out of sight: it
is not there. When all entities are in use, or a thing gives `none`, a `near` or `again`
thing is tried again while it is near. When the camera moves up or down,
looking for things is spread over some frames, so leave the margin some room.

## Input

`pad.left`, `pad.right`, `pad.up`, `pad.down`, `pad.a`, `pad.b`, `pad.c` and
`pad.start` are true while held; `pad.pressed.a` is true in the first turn of the
program that sees it. A press shorter than a long turn is seen too, also one made while such a turn
drew what it is not meant for: a list that must not take it waits a turn first.
`pad2` is the second pad.

A 3D project also has `pad.y`, `pad.l`, `pad.r` and `pad.select`. On a PlayStation A, B, C and Y are cross,
circle, square and triangle, and L and R are L1 and R1. On a Nintendo 64 A, B, L, R and start are what they say, C is the
trigger Z, and Y and select are the yellow buttons up and down.

Its `pad.stick` is where somebody wants to go: a `vec` with `x` to the right and `z` away, at most 1 long. It is the stick
of a controller, the left one where there are two. Where that rests, or where there is none, the four directions give it, so
a program need only ask for this one:

```rust
let way = pad.stick.turned(camera.yaw);
```

A stick that is pushed halfway also holds `pad.up` and the others, for menus. On a PlayStation a pad with sticks
has to be told to use them with its button ANALOG.

A 2D project has only the first eight: there the Y of a
controller is C too.

## Saved games

What has `@saved` before it is kept for the next time the game is played: in the battery memory
of a cartridge, also on a Nintendo 64, on the memory card of a PlayStation, in a file on a PC, in the browser's storage on a
web page. There are three slots, and `save.slots` is that number.

```rust
let MOST_GOLD: i32 = 999999;

struct Party {
    @saved(1..=3) size: i16 = 1,
    @saved(0..=MOST_GOLD) gold: i32,
    // This is not saved.
    resting: bool,
}
let mut party = Party {};
@saved let mut keys: [bool; 8] = [false; 8];

fn keep(slot: u8) -> bool { save.keep(slot) }

fn show(slot: u8) {
    if save.kept(slot) { front.number(0, 0, save.peek(party.gold), 6); }
}
```

| Call | Does |
|---|---|
| `save.keep(slot)` | saves all that is marked, reads it back, and tells whether the game is saved |
| `save.load(slot)` | brings it all back; `false`, and nothing changes, if there is no such game |
| `save.kept(slot)` | whether a slot has an undamaged game that this program can load |
| `save.peek(value)` | what a marked value is in the game that `save.kept` found last, without loading it |

- A number, an `enum` or a `bool` can be marked, and arrays of them. Other values are numbers that
  mean something else in the next version of the program, so save a name or a number that says which
  it is.
- `@saved` stands before a `let mut`, or before a field of a `struct` that is a variable. Each variable
  with that struct is saved, an array of them and one in another struct too. The marks are at the
  fields that are numbers, not at a variable or field that is a struct. Entities are not: copy what matters of them into variables first.
- `@saved(low..=high)` is the range of a number. A checksum finds damage, but not a file that someone
  made on purpose. So a value from outside is brought into its range, and one that the game itself has
  outside is saved in it. Without a range it is that of the type. An `enum` is always one of its names.
- What the ranges cannot say comes after loading: `if hp > most_hp { hp = most_hp; }`.
- A slot takes up to 1348 bytes, or 1268 in a 3D project, and more is an error. A number whose range has at most 256 values
  needs one byte, with at most 65536 it needs two, and otherwise four. Eight flags share a byte.

There is no version to raise. A saved game begins with a mark that the compiler makes of the names,
types, lengths and ranges of all that is saved, and of the names of each `enum` in it. If one of them
changes, older games count as none, instead of being read wrong. These changes are safe: moving a
declaration, another value at the start, and a wider range that begins at the same number and needs
as many bytes.

To keep older games when something is added, say that it came later:

```rust
@saved(0..=99) let mut lives: i16 = 3;
@saved(0..=10, since 2) let mut loudness: i16 = 8;
```

What has `since 2` comes after all that has not. Older games are loaded, and leave the new values as they
are. The next time it is `since 3`. For a new name in an `enum` there is no such way, as the names after
it would change; begin another `enum`.

What was saved before stays until the new game is whole, also when the power fails.

### Saving by hand

What is not a variable can be written value by value:

| Call | Does |
|---|---|
| `save.begin(slot, version)` | starts writing to a slot |
| `save.open(slot, version)` | starts reading; `false`, with nothing to read, if there is no such game |
| `save.flag(b)`, `save.byte(n)`, `save.word(n)`, `save.long(n)` | store a `bool`, `u8`, `i16` or `i32`, and give it back; when reading, they give the stored one |
| `save.end()` | finishes writing, reads it all back, and tells whether the game is saved |
| `save.found(slot, version)` | whether a slot has an undamaged game of this version |

Here the version is yours, a `u8` from 1 on: raise it when what you save changes. Nothing is brought into
a range, so limit numbers that you use as an index. With nothing left to read, the calls give
back the value they got. A slot takes 1352 bytes, or 1272 in a 3D project; with more, or a slot that does not
exist, `save.end()` is `false`.

A console stands still while it saves: about 3 frames for 150 bytes, 17 for a full slot.
`save.kept` and `save.load` read the slot to check it, which takes a part of that.

**A memory card** in the first port of a PlayStation holds the saves of a game in one of its 15
blocks, whatever the slots have in them. The console's own menu shows the block with the title of the
game, up to 32 letters, and with the first of them as its picture. The title is also how the
game finds the block again, so with another one it begins anew. A card can be missing, full,
never formatted, or not the one from before. Every `save.keep`, `save.load` and `save.kept` looks which
card is there now, and so do `save.begin`, `save.open` and `save.found`. Without one that has room, `save.keep` and
`save.end()` are `false` and there are no saved games. So a game should tell its player when saving fails, and
let them try again. Nothing on a card that belongs to others is changed, and nothing at all before the first
game is saved on a card that has none of it. It takes a frame to save 200 bytes, 7 at most for a full slot, and up to
3 more the first time.

A game that saves can have at most 2 MiB on a Mega Drive. [Packed pictures](#assets) leave more
room in them. Other games have no save memory.
On a PC the file ends in `.sav`. What you play of a PlayStation in BitStudio keeps its whole card in one,
which other emulators can read. `rivet test` starts without saved games each time.
[Saving a game](cookbook/saving.md) is a whole program.

## Sound

Sound is data that an editor draws, not code. It has a small language of its own, in
**sound files**: the files of `src` that end in `.snd`. A sound file holds only `sound`,
`music` and `instrument` declarations and comments; anything else in it is an error, and
these three are not declarations of a `.rv` file.

```snd
sound HIT { instrument: growl, volume: 12, speed: 4, slide: -4, notes: "C6 G5" }

music THEME {
    speed: 7,
    track { instrument: piano, volume: 9, notes: "C4 . E4 . | G4 - . ." }
    track { instrument: bass, volume: 12, notes: "C2 - - . | G2 - - ." }
    track { volume: 10, notes: "kick . hat . | snare . hat hat" }
}
```

Code names them: `play(HIT)` plays an effect, `play_music(THEME)` loops a song of up
to four tracks, or eight in a 3D project, and `stop_music()` ends it. The names are shared with the whole program,
so none can be used twice, and the values of a sound's settings may be constant
expressions that name constants of the code, such as `volume: LOUD + 1`, but none that
need a sound or a song themselves. Instruments have names of their own.

`set_music_volume(v)` and `set_effect_volume(v)` take a `u8` and are how loud the song and
the effects are: 15, which both are at first, is as the sound file says, each step below
is 2 dB (one step of `volume`) quieter, 0 is silent, and a number above 15 counts as 15.
They hold for what sounds now and for what comes. No note is struck again, and the song
and fades keep their time, so a note that fades is as far along when it is turned up as
if it had never been turned down. A note that is too quiet to be heard goes on in
silence, with one exception: on a Mega Drive a recording that begins while it is silent is
left out, and has its sound again with its next note. (Its two recordings are shared, and
a silent one would take one from a note that is heard.) The end of a note that was let go
already keeps the volume it had.

The sources are taken in one order, `main.rv` first and then the others by name, of
both kinds. Instruments are numbered in that order, as the notes first use them,
which makes no difference to how a program sounds. Each track loops on its own. A track has:

- `notes`: one word a step. `C4` or `F#3` strikes a note, `.` lets go, `-` holds
  the note before, and `|` is only for the reader. The name of an instrument
  that has a `note` of its own, such as a drum, strikes that instead.
- `instrument`: what plays the notes, `lead` unless it says otherwise.
- `volume`: 0 to 15, in steps of 2 dB.
- `speed`: the number of frames per step, each a sixtieth of a second.
- `decay`: how much volume a note loses per frame, in quarters of a step.
- `slide`: how many sixteenths of a semitone it rises per frame.
- `vibrato`: how many sixteenths of a semitone it swings each way, up to 15,
  after a quarter of a second.

The last three are the instrument's own unless the track says otherwise.

A `sound` also has a `priority`, 0 to 3, which is 1 if left out. Two effects can sound at
once, or eight in a 3D project, on a voice each (on a Mega Drive in a program with recordings, those with FM notes
share one voice, and those with only recordings have the other). A new effect takes a
voice that is free. If none is, it replaces the one with the lowest priority that is not
above its own; of two alike, the one that the last effect did not take. If all are above
it, it is not played. So a tick with `priority: 0` in every frame cannot end a jingle.
`priority` says nothing about songs, which have voices of their own.

These instruments come with the language:

- for tunes: `lead`, `strings`, `choir`, `brass`, `flute`, `reed`, `organ`,
  `piano`, `guitar`, `harp`, `bell`, `bass`, `growl` and `tom`;
- to be named in `notes`: `kick`, `snare`, `hat`, `crash`, and `tom` at G3;
- `noise`, which is brighter for higher notes.

Notes go up to G#8; higher ones sound as that one. A Mega Drive has one noise
generator, which follows the loudest voice that asks for `hat`, `crash` or `noise`. On the Super Nintendo all noise has the pitch that was set last.

### Sounds in space

In a 3D project an effect can be somewhere. The camera hears it: louder the closer it is, and on
the side where it is.

| | |
|---|---|
| `space.play(HIT, at, reach)` | plays an effect at a place |
| `space.play_from(HUM, who, reach)` | plays one that goes where somebody with a `Pos` does; without them, it stays where they were last |
| `set_layer_volume(layer, volume)` | how loud the tracks with this `layer` are, 0 to 15, beside the volume of the music |

At the distance `reach`, a `fix` in units, an effect is silent, and halfway there it is a quarter as
loud (12 dB less). It is placed anew in each frame, so it wanders as the camera turns. One that is beyond
its reach goes on in silence and holds its voice, like any other. `play` is as loud everywhere.

**Layers** are songs that change without a break. A `track` of a song in a 3D project can have a `layer`,
0 to 3, which is 0 if left out:

```snd
music CAVE {
    speed: 8,
    track { instrument: choir, volume: 9, notes: "A3 - - - | F3 - - -" }
    track { layer: 1, instrument: tom, volume: 12, notes: "A2 . A2 A2 | . A2 . A2" }
}
```

`set_layer_volume(1, 0)` silences the drums, which go on unheard, and with 15 they are back at the right
beat. All layers are at 15 at first, and keep their volume from song to song. To fade one, change it by a
step every few frames.

### The editor and the machines

In BitStudio, the **Sound** face of a `.snd` file (F6) shows all of this as a piano roll
and dials, plays it on each machine, and writes the same text: see
[The sound editor](sound-editor.md).

### Your own instruments

An instrument is written for the FM chip of the Mega Drive, and sounds nearly the
same on every machine: the PC imitates the chip, and a Super Nintendo plays short
recordings of it, which the compiler makes.

```snd
instrument PLUCK {
    decay: 1, vibrato: 2,
    fm {
        algorithm: 4, feedback: 3,
        operator { attack: 31, decay: 12, sustain: 4, level: 28, multiple: 2 }
        operator { attack: 31, decay: 10, sustain: 3, fade: 9, level: 6 }
        operator { attack: 31, decay: 14, sustain: 6, level: 36, multiple: 3 }
        operator { attack: 31, decay: 10, sustain: 3, fade: 9, level: 8, detune: 1 }
    }
}
```

`decay`, `slide` and `vibrato` are what tracks use, and `note: "C2"` lets `notes`
name the instrument. One of your own may have the name of one of the language's.

`fm` has the settings of the YM2612. `algorithm` (0 to 7) is how the four
operators are connected, `feedback` (0 to 7) how much the first bends itself. Of
algorithm 4 the second and fourth are heard, each bent by the one before it; of
7, all four. Each `operator` has:

| Setting | Range | Default | |
|---|---|---|---|
| `attack` | 0 to 31 | 31 | how fast it starts |
| `decay` | 0 to 31 | 0 | how fast it falls to `sustain` |
| `sustain` | 0 to 15 | 0 | how far that is, in steps of 3 dB |
| `fade` | 0 to 31 | 0 | how fast it goes on falling |
| `release` | 0 to 15 | 8 | how fast it ends when let go |
| `level` | 0 to 127 | 0 | how much quieter it is, in steps of 0.75 dB |
| `multiple` | 0 to 15 | 1 | its frequency, times the note's; 0 is half |
| `detune` | -3 to 3 | 0 | a little lower or higher |
| `scaling` | 0 to 3 | 0 | how much faster high notes develop |

`fm { noise: true }` is noise instead, and has no other settings. A program has at most
255 instruments, and the `notes` of a track name at most 128 of them.

A Mega Drive and the PC have room for 32767 steps in all sounds and songs together,
and as much again, 32 KiB, for what tracks and songs say besides.

A Super Nintendo has 64 KiB for all recordings, sounds and songs of a program; a step
of a track takes a byte. It needs one recording for each
instrument, and another for every two octaves more that its notes span; noise needs
none. There can be 64 of them, and the more there are, the shorter they get: a note is
then steady sooner. They are sent when the console is turned on, which takes about a
second if they fill it, so a program with many instruments starts later there.

A PlayStation has 512 KiB for the recordings of a program, and those of FM instruments and of
its noise, 16 KiB, are among them. They are part of the program as well, and are made like those of the Super
Nintendo: with more instruments than fit, all get shorter. On a Nintendo 64 they get what the rest of the program leaves of its 4 MiB.

The language's own are written the same way, in
[instruments.snd](../crates/rivet-compiler/src/prelude/instruments.snd).

### Recorded instruments

In place of `fm`, or beside it, an instrument can have a `sample`, which is a recording:

```text
instrument TRUMPET { sample { file: "samples/trumpet.wav", root: "C4", release: 8 } }
```

| Setting | Default | |
|---|---|---|
| `file` | | a WAV file, by its path from the project's folder |
| `root` | what the file says, or C4 | the note at which it plays as it was recorded |
| `release` | 8 | 0 to 15: how fast it ends when let go; 0 is 1 dB a second, and each step twice that |

The file has 8, 16 or 24 bits and one or two channels, which are mixed. If it has a loop
(the `smpl` chunk that sound editors write), that part goes on for as long as a note is
held; without one the recording is played once. It can have up to 1,048,576 samples.
`rivet sample <font.sf2>` makes such files of SoundFonts: see
[the guide](guide/sound.md#recordings).

The compiler converts a recording for each machine:

- **PC**: it is played as it is.
- **Super Nintendo**: it is one of the 64 recordings, at up to 22 kHz. If all do not fit into
  the 64 KiB, their rate is lowered, so short ones sound better.
- **PlayStation**: the same, at up to 44 kHz and in 512 KiB.
- **Nintendo 64**: the same, at up to 32 kHz and in the memory that is left.
- **Mega Drive**: it is played with 8 bits at about 10.5 kHz, and is as large in the ROM as
  that takes, or twice that if it is struck at several notes. One that goes on while it is held has at most 32 KB. Two sound at a
  time, one of which is a drum: an instrument that all notes of the program strike at the
  same pitch, without `slide` or `vibrato`, and whose recording has no loop and is over within
  three seconds. A new note ends the one before of its kind. Together they are cut off at
  the loudest the machine can do. A program with samples has five FM voices, as the
  sixth gives way to them.

An instrument with both parts plays its `sample` on the PC and the Super Nintendo, and its
`fm` on the Mega Drive, which so has its few recorded voices for the instruments that have
only a `sample`:

```text
instrument HARP {
    fm { algorithm: 4, feedback: 1, /* four operators */ }
    sample { file: "samples/harp.wav", release: 4 }
}
```

On the PC and the Super Nintendo, instruments with the same recording and `root` and
`release` share its room.

## Other functions

`random(n)` is a `u16` below `n`. How long the player takes has a say in it, so no two games are alike.
Where a number of the game is to give the same each time, as for a map that is made from it, there is a series of its own:

```text
seed_random(4711);                       // begins the series of any i32
let wide = 4 + seeded_random(5);         // the next one, a u16 below 5
```

Only `seed_random` and `seeded_random` change this series, and it is the same on all machines. It can be used for as many
frames as it takes. Numbers beside each other give series that have nothing in common, so `seed_random(mission + floor)`
is fine. There is one series at a time, so what is made from a number is made before anything else asks.

`sin(angle)` and `cos(angle)` take a `u8` angle
(256 is a full turn) and give a `fix`. `sin_times(angle, size)` and `cos_times(angle, size)` give `size` times as
much as an `i16`, to the nearest whole number: `40 + sin_times(screen.ticks as u8, 3)` sways by 3 pixels each way. They are
much faster on the consoles than a product with a `fix`. `log(value)` prints to BitStudio's console
on PC and does nothing on the consoles.

## Tests

Tests are in the `.rv` files of the project's folder `tests`, and `rivet test` runs them, on the PC only.
The [guide](guide/testing.md) shows how they are used. No build reads these files.

```rust test
let PRICES: [i16; 3] = [2, 5, 12];

test "whatever comes later costs more" {
    for i in 1..PRICES.len() { expect(PRICES[i] > PRICES[i - 1]); }
}
```

`test "name" { .. }` declares a test, and no two have the same name. The files can also have
functions, structs, enums, constants and variables, which share the names of the game. They cannot have what
would change it: systems, `on`, events, `@place` and assets.

A test runs beside the game, and the game goes on only while the test waits. It begins
before the first frame and instead of `on start`, in a new game. These words mean something in the files
of tests alone, also in their functions, and hide functions of the game with the same name there:

| | |
|---|---|
| `expect(condition)` | ends the test if it does not hold. A comparison is shown with both values; the parts of `a && b` are checked one by one |
| `press(a)` | holds a button for one frame and releases it for one |
| `hold(up, a)` | holds buttons until they are released |
| `mash(a)` | presses buttons in every other frame until they are released |
| `release(up, a)` | releases what is held or mashed |
| `wait(n)` | lets `n` frames of the game pass |
| `shot(x, y)` | lets a frame pass. In a [tour](guide/testing.md#maps-of-whole-areas), the picture of the frame before it becomes a part of a map, with its upper left corner at `x`, `y` |
| `start()` | runs the bodies of the game's `on start` |

The buttons are those of [`pad`](#input), by name, and of the second pad as `pad2.a`.

A test may call any function of the game. In one that waits, frames pass as they do for a script, and the
test goes on after it. For the systems `script.running` is true meanwhile. `run(greet)` queues a script
as it does in the game.

A test fails if an `expect` does, if the game or the test stops with an error, if either runs
50 million instructions in one frame, or after 36000 frames.

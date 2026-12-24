# Title, game and game over

A game is several programs that take turns: a title, the game itself, the end. This is
often called a state machine. In Rivet it is an `enum`, a variable of the whole game, and
the `if` of a system.

## Which one it is

```rust
enum Mode { Title, Play, Over }

let mut mode: Mode = Mode::Title;
```

The `if` of a system says in which frames it runs. The body needs no test, and a reader
sees at once which part
of the game it belongs to:

```rust
system title if mode == Mode::Title && !script.running {
    if pad.pressed.start || pad.pressed.a { run(begin); }
}

system fall if mode == Mode::Play {
    for (star: Entity, pos: mut Pos, falling: Falling) {
        pos.y += falling.speed;
        if pos.y > screen.height as fix { star.despawn(); }
    }
}
```

After the crash, `mode` is `Over`. The systems of the game stop, so the last picture
stands still behind "GAME OVER".

An `enum` is better than two or three `bool`s: the game cannot be on the title and over
at the same time.

## Going from one to the other

Changing `mode` is one line. What belongs to the change is more: clear the screen, set
the score to 0, make the ship. Put it all in one place for each mode, and do it on the
way **in**. A game that cleans up on its way out always forgets something.

A script is right for this, as a change may take time:

```rust
fn begin() {
    fade_out();
    clear_all();
    game.score = 0;
    game.time = 0;
    front.text(1, 1, "SCORE");
    spawn(
        Pos { x: 120.0, y: 190.0 },
        Sprite { image: SHIP },
        Hitbox { w: 16.0, h: 16.0 },
        Player,
    );
    mode = Mode::Play;
    fade_in();
}
```

Between `fade_out` and `fade_in` the screen is black, and nobody sees how the new
picture is made:

```rust
fn fade_out() {
    for level in 0..=15 {
        screen.fade((15 - level) as u8);
        wait(2);
    }
}
```

Systems go on running during a script. That is why `rain` and `crash` ask for
`!script.running` too: nothing falls before the player can see it, and one crash does
not end the game twice.

## Starting over

What a round needs is in one group, so it is easy to see whether all of it is set
again:

```rust
struct Game {
    score: i32 = 0,
    time: u16 = 0,
}
let mut game = Game {};
```

`best` is not in the group, because it outlives the round. (It does not outlive the
power switch: there are no saves yet.)

Entities are the other half. Everything that is drawn has a `Pos`, so this gets them
all:

```rust
fn clear_all() {
    front.clear();
    for (thing: Entity, Pos) { thing.despawn(); }
}
```

## The whole program

```rust
let SHIP = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);

enum Mode { Title, Play, Over }

struct Player;
struct Falling { speed: fix }

let mut mode: Mode = Mode::Title;
let mut best: i32 = 0;

struct Game {
    score: i32 = 0,
    time: u16 = 0,
}
let mut game = Game {};

on start { show_title(); }

// ---- From one mode to the next ----

fn begin() {
    fade_out();
    clear_all();
    game.score = 0;
    game.time = 0;
    front.text(1, 1, "SCORE");
    spawn(
        Pos { x: 120.0, y: 190.0 },
        Sprite { image: SHIP },
        Hitbox { w: 16.0, h: 16.0 },
        Player,
    );
    mode = Mode::Play;
    fade_in();
}

fn end() {
    mode = Mode::Over;
    best = best.max(game.score);
    front.text(11, 12, "GAME OVER");
    front.text(11, 14, "BEST");
    front.number(16, 14, best, 5);
    wait(60);                   // nobody leaves this by accident
    while !pad.pressed.a && !pad.pressed.start { wait(1); }
    fade_out();
    clear_all();
    show_title();
    mode = Mode::Title;
    fade_in();
}

fn show_title() {
    front.text(10, 10, "STAR DODGER");
    front.text(10, 16, "PRESS START");
}

fn clear_all() {
    front.clear();
    for (thing: Entity, Pos) { thing.despawn(); }
}

fn fade_out() {
    for level in 0..=15 {
        screen.fade((15 - level) as u8);
        wait(2);
    }
}

fn fade_in() {
    for level in 0..=15 {
        screen.fade(level as u8);
        wait(2);
    }
}

// ---- The title ----

system title if mode == Mode::Title && !script.running {
    if pad.pressed.start || pad.pressed.a { run(begin); }
}

// ---- The game ----

system steer if mode == Mode::Play {
    for (pos: mut Pos, Player) {
        if pad.left { pos.x -= 2.0; }
        if pad.right { pos.x += 2.0; }
        pos.x = pos.x.clamp(0.0, (screen.width - 16) as fix);
    }
}

system rain if mode == Mode::Play && !script.running {
    game.time += 1;
    game.score += 1;
    // More and more of them: one every 30 frames at first, every 8 at last.
    let pause = (30 - (game.time / 128) as i16).max(8);
    if game.time % (pause as u16) == 0 {
        spawn(
            Pos { x: random(screen.width as u16 - 8) as fix, y: -8.0 },
            Sprite { image: STAR },
            Hitbox { w: 8.0, h: 8.0 },
            Falling { speed: 1.5 + (random(4) as fix) * 0.5 },
        );
    }
}

system fall if mode == Mode::Play {
    for (star: Entity, pos: mut Pos, falling: Falling) {
        pos.y += falling.speed;
        if pos.y > screen.height as fix { star.despawn(); }
    }
}

system crash if mode == Mode::Play && !script.running {
    for (ship: Entity, Player) {
        for (star: Entity, Falling) {
            if touching(ship, star) {
                run(end);
                return;
            }
        }
    }
}

system show if mode == Mode::Play {
    front.number(7, 1, game.score, 5);
}
```

## Going on

- `Paused` is one more name in the `enum`. Start switches between it and `Play`.
- Give each mode its music: `play_music` in `begin` and `end`, and `stop_music()` at the end.
- Modes with much art of their own can each have a
  [stage](../language.md#assets), with all of video memory for itself.

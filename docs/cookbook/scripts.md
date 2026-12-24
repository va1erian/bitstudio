# Scripts: talk and cutscenes

Fly to the star and press A. It tells its story, asks a question, and leaves if you
help it.

A system does its work and is done within a frame. A talk takes minutes. Written as a
system, it would need a variable for how far it has come, and a `match` with a branch
for every line. A **script** is a function that simply waits, and reads from top to
bottom:

```rust
fn ask_for_help() {
    if helped {
        say("Thank you again!");
    } else {
        say("I lost my way home.");
        if ask("Will you help me?") {
            helped = true;
            say("Follow me, then.");
            fly_home();
        } else {
            say("Oh. Well.");
        }
    }
}
```

## Words for your stories

`wait(1)` is all the language has. Everything else is an ordinary function that waits,
and you write those that your game needs. `say` shows a text letter by letter:

```rust
fn say(words: text) {
    open_box();
    for i in 0..words.len() {
        front.put(2 + i, BOX + 1, letter(words.at(i)));
        // Slowly, unless the player is in a hurry.
        if !pad.b { wait(2); }
    }
    until_pressed();
    close_box();
}

fn until_pressed() {
    wait(1);                    // the press that brought us here is over
    while !pad.pressed.a { wait(1); }
}
```

`until_pressed` begins with a `wait`, because the press that started the script is
still "pressed" in this frame.

`ask` returns the answer, so a story can use it in an `if`. Character 62 is `>`:

```rust
fn ask(words: text) -> bool {
    open_box();
    front.text(2, BOX + 1, words);
    front.text(4, BOX + 3, "YES     NO");
    let mut yes = true;
    loop {
        front.put(2, BOX + 3, if yes { letter(62) } else { blank });
        front.put(10, BOX + 3, if yes { blank } else { letter(62) });
        wait(1);
        if pad.pressed.left || pad.pressed.right { yes = !yes; }
        if pad.pressed.a { break; }
    }
    close_box();
    yes
}
```

A cutscene moves people. `walk` comes back only when they are there, so what is
written below it happens after it. `clamp` is what makes the last step end exactly at
the goal:

```rust
fn walk(who: Entity, x: fix, y: fix) {
    while who[Pos].x != x || who[Pos].y != y {
        who[Pos].x += (x - who[Pos].x).clamp(-1.0, 1.0);
        who[Pos].y += (y - who[Pos].y).clamp(-1.0, 1.0);
        wait(1);
    }
}
```

## Who has something to say

The name of a function that takes nothing and gives nothing is a value of type
`script`. `Talk` holds one, and the system that starts it is the same for
everyone in the game:

```rust
struct Talk { what: script }

system talk if !script.running {
    if pad.pressed.a {
        for (hero: Entity, Hero) {
            for (other: Entity, talk: Talk) {
                if touching(hero, other) { run(talk.what); }
            }
        }
    }
}
```

For a second person, spawn an entity with another script. A sign, a chest and a door
work in the same way.

## The world meanwhile

Systems go on while a script waits. That is right for falling snow and wrong for the
player, who should not walk away in the middle of a sentence. `if !script.running`
stops a system for that time.

One script runs at a time. `run` puts one in a queue; a script that wants something to
happen *now* calls the function, as `ask_for_help` calls `fly_home()`.

What happened has to be kept somewhere: `helped` is a global variable, and the next talk
begins by looking at it.

## The whole program

```rust
let HERO = image("gfx/ship.png", 16, 16);
let STAR = image("gfx/star.png", 8, 8);
let SKY = tiles("gfx/sky.png");

let BOX: i16 = 20;            // the first row of the text box
let LINE: i16 = 28;           // letters in a line

struct Hero;
struct Talk { what: script }

let mut helped: bool = false;
let mut friend: Entity = none;

on start {
    screen.backdrop(color(40, 90, 70));
    spawn(
        Pos { x: 60.0, y: 100.0 },
        Sprite { image: HERO },
        Hitbox { w: 16.0, h: 16.0 },
        Hero,
    );
    friend = spawn(
        Pos { x: 160.0, y: 100.0 },
        Sprite { image: STAR },
        // Larger than the picture: this is how near one has to be to talk.
        Hitbox { w: 12.0, h: 12.0 },
        Talk { what: ask_for_help },
    );
}

// ---- The stories ----

fn ask_for_help() {
    if helped {
        say("Thank you again!");
    } else {
        say("I lost my way home.");
        if ask("Will you help me?") {
            helped = true;
            say("Follow me, then.");
            fly_home();
        } else {
            say("Oh. Well.");
        }
    }
}

fn fly_home() {
    walk(friend, 160.0, 40.0);
    wait(20);
    walk(friend, 220.0, 40.0);
    say("Here it is!");
}

// ---- What stories are made of ----

fn say(words: text) {
    open_box();
    for i in 0..words.len() {
        front.put(2 + i, BOX + 1, letter(words.at(i)));
        // Slowly, unless the player is in a hurry.
        if !pad.b { wait(2); }
    }
    until_pressed();
    close_box();
}

// Shows a question, and tells whether the answer was yes.
fn ask(words: text) -> bool {
    open_box();
    front.text(2, BOX + 1, words);
    front.text(4, BOX + 3, "YES     NO");
    let mut yes = true;
    loop {
        front.put(2, BOX + 3, if yes { letter(62) } else { blank });
        front.put(10, BOX + 3, if yes { blank } else { letter(62) });
        wait(1);
        if pad.pressed.left || pad.pressed.right { yes = !yes; }
        if pad.pressed.a { break; }
    }
    close_box();
    yes
}

fn until_pressed() {
    wait(1);                    // the press that brought us here is over
    while !pad.pressed.a { wait(1); }
}

// Moves someone to a place, a pixel a frame, and comes back when they are there.
fn walk(who: Entity, x: fix, y: fix) {
    while who[Pos].x != x || who[Pos].y != y {
        who[Pos].x += (x - who[Pos].x).clamp(-1.0, 1.0);
        who[Pos].y += (y - who[Pos].y).clamp(-1.0, 1.0);
        wait(1);
    }
}

fn open_box() {
    back.fill(1, BOX, LINE + 2, 5, SKY);
}

fn close_box() {
    back.fill(1, BOX, LINE + 2, 5, blank);
    front.fill(1, BOX, LINE + 2, 5, blank);
}

// ---- The game around them ----

system steer if !script.running {
    for (pos: mut Pos, Hero) {
        if pad.left { pos.x -= 1.5; }
        if pad.right { pos.x += 1.5; }
        if pad.up { pos.y -= 1.5; }
        if pad.down { pos.y += 1.5; }
        pos.x = pos.x.clamp(0.0, (screen.width - 16) as fix);
        pos.y = pos.y.clamp(0.0, 144.0);
    }
}

system talk if !script.running {
    if pad.pressed.a {
        for (hero: Entity, Hero) {
            for (other: Entity, talk: Talk) {
                if touching(hero, other) { run(talk.what); }
            }
        }
    }
}
```

## Going on

- Texts of two lines: give `say` a second `text` and put it in the next row.
- `screen.fade(level)` in a loop with `wait(2)` makes a door to another place; see
  [the next recipe](modes.md).
- `front.write` gives letters of their own width; see
  [the language](../language.md#letters-of-their-own-width).
- [Emberfall](../../examples/emberfall) tells a whole adventure this way.

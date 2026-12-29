---
name: rivet-code
description: How to write Rivet code that compiles and runs smoothly on the Mega Drive, the Super Nintendo and the PC - layout of a project, traps for those who know Rust, and speed. Load it before writing any .rv file.
---
# Writing Rivet

Read first, in this order: the project itself; `reference/language.md` up to and with "The screen" and "Assets"; the recipe in
`reference/cookbook/` that is nearest to your game. Later look things up with grep. A larger game is in `reference/examples/bricks/`.

## The loop
1. Write a little. 2. The tool `rivet` with command `check`. 3. Command `test`. 4. Command `play` with `shots`, and look (skill `rivet-test`).
Never write 200 lines before the first check. There is no shell: `rivet` and `px` are tools. To delete a file, write it empty.
Leave no trial files behind.

**Do not work things out at length in your head.** Write the simplest version that could do, run it, look at it, and go on from what you see.
What needs a long sum, such as angles or tables, the program can work out itself. A design says what the player sees; if a simpler way shows
the same, take it.

## Begin with what is there
A new project is a small game that runs: title, play, pause, won, lost, a hero, coins, foes, a level with things in it, song, tests and
`play/smoke.keys`. Read its files first; they show how all of this is written. Then **change it into yours one file at a time, so that it runs after
each step**: first the figure that the player moves, then what it meets, then winning and losing, then the rest. Your first change comes within
your first dozen steps. What the new game has no use for goes away, its pictures and tests too.

## It is not Rust
- No references, no `impl`, no generics, no closures, no `Option`, no `Vec`, no strings made while the game runs, no recursion.
- `let` at the top of a file is a constant; `let mut` a global variable. A struct value cannot be a local, a parameter or a result.
- Numbers: `fix` has a point (`2.0`), a whole number is an `i16` unless something else is expected. Convert with `as`. `i16` ends at 32767:
  scores are `i32`. `u8` wraps below 0.
- `random(n)` gives 0 to n-1 and takes a `u16`.
- `match` on an enum covers every name or has `_`. Arms with assignments are fine.
- All files of `src/` share one namespace. **Systems run in the order they are written**, `main.rv` first, then the files by name.
- A component has no arrays. A program has at most 27 components.
- Only scripts, events and functions called by them may `wait`. A system may not.
- Texts are ASCII, at most 255 letters.
- `e[Thing]` of an entity that is `none`, gone or without a `Thing` stops the PC, and is silent nonsense on a console. Ask `e.has(Thing)`.
- After `despawn` in a query, do not go on using that entity: `continue` or `return`.
- Playfields stay as they are until changed. Draw a score when it changes.
- `front.text` and `front.put` count in tiles of 8 pixels, sprites in pixels.

## How a game is laid out
`main.rv` holds the modes and what leads from one to the next, and says in a comment at its top what each file is for. Then a file for each
matter: `hero.rv`, `foes.rv`, `levels.rv`, `hud.rv`, `sound.snd`. Under 500 lines each. Public numbers stand at the top of their file.

```rust program
// The smallest whole game: title, play, over. A press starts it, and the clock ends it.
enum Mode { Title, Play, Over }

let ROUND: u16 = 300;

let mut mode: Mode = Mode::Title;
let mut left: u16 = 0;
let mut score: i32 = 0;

on start { enter(Mode::Title); }

fn enter(next: Mode) {
    mode = next;
    front.clear();
    match next {
        Mode::Title => centre(12, "PRESS START"),
        Mode::Play => {
            left = ROUND;
            score = 0;
            show_score();
        }
        Mode::Over => {
            centre(12, "TIME IS UP");
            show_score();
        }
    }
}

// The screen is 40 tiles wide, or 32 on a Super Nintendo.
fn centre(y: i16, words: text) {
    front.text((screen.width / 8 - words.len() as i16) / 2, y, words);
}

fn show_score() { front.number(2, 1, score, 5); }

system begin if mode != Mode::Play {
    if pad.pressed.start { enter(Mode::Play); }
}

system round if mode == Mode::Play {
    if pad.pressed.a {
        score += 10;
        show_score();
    }
    left -= 1;
    if left == 0 { enter(Mode::Over); }
}
```

A press of start that begins the game is still a press for the systems after it in the same frame. If that hurts, wait a frame.

## Rules for every task
- Change only the files that your task names; others change theirs right now. What you need from elsewhere, use as it is.
- Use the names, sizes and numbers of the design and of your task exactly.
- `gfx/` and `maps/` are made by `px` from `art/`. Never write them by hand.
- Comments say why. No leftovers: `check` warns of what nobody uses.
- Leave a way out of every mode, and set everything anew when a round begins again: foes, shots, timers, the picture, `front.scroll`.

## Speed
A PC hides everything that is slow; the consoles are checked for late frames. Command `pace` counts them: run it before you end.
It judges the worst two seconds, and plays on by itself after your script, holding each direction and button. So a game has to keep up while
the player does the most, not only at rest. One stop to draw a level or a screen is fine.
To find what is slow, take one thing out, count again. Pairs of all with all, a division of `fix`, drawing what has not
changed, and loops over whole maps are what costs. See `reference/guide/machines.md`, "When it gets slow".
When pictures do not fit, command `size` says what is full; `stage(..)` gives title and game a memory of their own.

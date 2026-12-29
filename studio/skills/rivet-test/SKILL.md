---
name: rivet-test
description: How to prove that a Rivet game works - tests in tests/*.rv, scripts of buttons in play/*.keys, and pictures of the game on each console. Load it before saying that anything works.
---
# Proving it

## Tests: `tests/*.rv`
The tool `rivet` with command `test` runs them all, or with `filter: "level 1"` some. Read `reference/guide/testing.md`.

```rust test
test "a press scores" {
    enter(Mode::Play);
    press(a);
    expect(score == 10);
}

test "a round ends, and another can begin" {
    start();
    press(start);
    wait(ROUND);
    expect(mode == Mode::Over);
    press(start);
    expect(mode == Mode::Play && score == 0);
}
```

A test begins before the first frame, **instead of** `on start`; `start();` runs that. Only `press`, `hold`, `wait` and functions that wait let
frames pass. Names of helpers must differ from those of the game, and from other test files.
Test each rule with its number, each way out of a mode, that each level can be won (a small player that walks it), and what
happens at the edge: no lives, a full list, the last level. Chance is the same in each run. `watch: ["NAME"]` prints a value whenever it changes.

## Playing: `play/*.keys`
`FRAME PLAYER BUTTONS`: from that frame on the player holds exactly those buttons (`left right up down a b c start`, joined by `+`), or `none`.

```keys
# shot 300 title
320 1 start
326 1 none
400 1 right+a
440 1 right
# shot 520 the hero jumps
600 1 none
# shot 900 among foes
```

`play/smoke.keys` is what the studio plays on all three machines after each task. To try something else, write `play/try_NAME.keys`.
The smoke script has 2 to 6 lines `# shot FRAME CAPTION`, starts at the title and
**ends in the thick of play, neither dark nor paused**, 600 to 1800 frames in all. Super Nintendo games start later: no shot before frame 240, no press
before 300. Its pictures are what the person sees while the game is made, so show what is new.

## Looking
The tool `rivet` with `command: "play", target: "snes", script: "smoke", shots: [300, 520, 900]` shows you these frames. They stay in
`shots/snes_520.png`. Targets are `pc`, `md`, `snes`. **Look at each picture you caused**, and ask: is text whole and inside the screen, also at 256 wide? Is the hero
seen at once? Is anything in the wrong colours, torn, over the edge, or missing? Is it what the design says?

## What the studio checks after you
`px`, `rivet check`, files under 500 lines, `rivet test`, `play/smoke.keys` on all machines (no crash, no empty picture, the pictures differ), at most a
tenth of the frames late on the consoles at the busiest moment (command `pace`), and that you changed only your files. Run what you can yourself before you finish.

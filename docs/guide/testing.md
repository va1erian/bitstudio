# Testing

A game grows, and what worked last week breaks without a sound. A test plays a piece of the
game in a moment and says whether it still does what it should. Tests are written in Rivet,
and run on the PC, without a window and as fast as the computer can.

## A first test

Here is a game with a shop. Pressing A buys a key, if there is enough gold:

```rust
enum Door { Shut, Open }

let mut gold: i16 = 30;
let mut door = Door::Shut;

on start { front.text(2, 2, "GOLD"); }

system show { front.number(7, 2, gold as i32, 4); }

system talk if !script.running {
    if pad.pressed.a { run(buy_the_key); }
}

fn buy_the_key() {
    say("A key? That is ten gold.");
    if gold < 10 {
        say("Come back when you are rich.");
        return;
    }
    gold -= 10;
    door = Door::Open;
    say("Mind the step.");
}

fn say(words: text) {
    front.text(2, 20, words);
    wait(1);    // the press that started this script is over
    while !pad.pressed.a { wait(1); }
    front.fill(2, 20, words.len(), 1, blank);
}
```

Make a folder `tests` beside `src`, with a file `main.rv` in it:

```rust test
test "a key costs ten gold" {
    press(a);
    while script.running { press(a); }
    expect(gold == 20);
    expect(door == Door::Open);
}

test "nobody buys on credit" {
    gold = 9;
    mash(a);
    buy_the_key();
    expect(gold == 9 && door == Door::Shut);
}
```

That is all there is to set up. `rivet test`, in the folder of the project, runs them:

```text
ok     a key costs ten gold (6 frames)
ok     nobody buys on credit (3 frames)
2 passed, 0 failed, 9 frames; built in 4.04ms, ran in 1.95ms
```

A test sees everything the game has: it calls its functions, and reads and changes its
variables. The first of these plays as somebody at the pad would. The second goes straight to
the function, with a purse of its own.

## Where a test begins

Each test has a new game to itself, so none depends on another. It begins **before** the
first frame, and *instead of* `on start`: a game that opens with a title and a story would
otherwise tell both of them in every test. So a test puts the game where it wants it, as the game
itself would:

```text
test "the captain lends forty gold" {
    enter_area(Area::Village, 21, 8, Dir::Up);
    press(a);
    while script.running { press(a); }
    expect(party.gold == 40);
}
```

`start();` runs what the game has in `on start`, for a test that wants that.

What several tests need goes into a function in one of the files in `tests`. They can have
functions, values and types of their own, and all of them share these. Their names have to be
other ones than those of the game.

## The buttons, and time

| | |
|---|---|
| `press(a);` | down for a frame, and up for one |
| `hold(right);` | down until `release(right);` |
| `mash(a);` | pressed again and again until `release(a);`, while the test does something else |
| `wait(60);` | lets so many frames of the game pass |

A `press` always reaches the game as a press of its own: if the button is still down, it comes up for a
frame first. What was held or mashed before a `press` is so again after it.

The buttons are `up`, `down`, `left`, `right`, `a`, `b`, `c` and `start`, and those of the
second pad `pad2.a` and so on. Several can go down at once: `hold(right, a);`.

Only these and calls of functions that wait let the game go on. Between them it stands still.

**Conversations** wait for a button. Call one with `mash(a);` before it, and the test goes on when
it is over. Or let the game start it with a `press`, or the test with `run(buy_the_key);`, and press on
while `script.running`.

## When a test fails

`expect` ends the test if its condition does not hold, and says what there was instead:

```text
FAILED nobody buys on credit (3 frames)
    tests/main.rv:12: expect(door == Door::Open)
        left:  door = Door::Shut
        right: Door::Open
        in frame 3
```

Of conditions with `&&` between them it names the one that failed. If the `expect` is in a function,
the lines that called it follow.

A mistake that stops the game fails the test too, with the line of the game. So does a loop without an
end, and a test that has not ended after 36000 frames, which is ten minutes of play.

To see how it came to that, watch a value. `--watch` prints it in each frame that changes it, and
`--filter` runs only the tests with a text in their name:

```text
> rivet test --filter credit --watch gold
ok     nobody buys on credit (3 frames)
    frame 0: gold = 30
    frame 1: gold = 9
```

What can be watched is what the debugger can [watch](debugging.md#watches): `gold`,
`board[3]`, `hero[Pos].x`. The game's own `log(value)` is printed as well. `--watch` also works
without a test: `rivet test --frames 600 --watch gold` plays the game for ten seconds, and `--script`
[a recording](machines.md#playing-the-same-thing-twice) of yours.

## What to test

- **Rules**: what a thing costs, who wins, when a door opens. Put the game right before it, let it
  happen, look at the variables.
- **Every branch of a story**, also those that few players see.
- **Tables**: a loop over all items finds the one without a price.
- **A mistake that you have just found.** Write the test first, see it fail, then correct the game.

Do not test what a picture looks like; take a `--shot` of that.

## Maps of whole areas

A tour is a test that takes pictures. It is in the folder `tours`, takes the camera to one place after the
other, and says with `shot(x, y)` where in the area the upper left corner of the screen is:

```text
test "Harbour" {
    enter(Area::Harbour);
    for i in 0..3 {
        camera.x = i * screen.width;
        wait(4);
        shot(camera.x, camera.y);
    }
}
```

`rivet map` plays all tours, puts the pictures of each together, and writes them into `build/maps`, here
`harbour.png`. With `--filter` it plays only some, and `--out` names another folder. It shows what the game
draws, with everybody who stands there. Before a `shot`, `wait` until all is drawn; stop whoever walks, or they
may be in two pictures; and a picture that is wider or higher than the rest of the area may lie over the one before.

The tours of [Emberfall](../../examples/emberfall/tours/areas.rv) have a picture of each of its areas.

## What tests cost

Nothing: builds do not read the folders `tests` and `tours`, so not a byte of it is in a ROM or in an exported game.
**Check** and **Build** in BitStudio do not report mistakes in them either; `rivet check` does.

Tests run on the PC only. The rules of a game are the same on all machines, but whether a frame takes too
long on a console, or its memory is full, [has to be seen there](machines.md).

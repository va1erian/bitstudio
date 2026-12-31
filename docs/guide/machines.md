# One game, three machines

F5 runs the game on the machine that is chosen at the top right. The same source makes all
three, and the console builds are real ROM files.

| | PC | Mega Drive | Super Nintendo |
|---|---|---|---|
| Screen | 320 x 224 | 320 x 224 | 256 x 224 |
| Sprite pieces at a time | 80 | 80 | 128 |
| Sound | wavetables | FM | wavetables |
| Recordings at a time | any | one, and one drum | any |

A large sprite is made of several pieces. More than fit are not drawn; those
drawn first stay.

A game that is not for all three says so in `rivet.toml`, with `targets = ["pc", "snes"]`. The
others are then not checked or built. A game for the PlayStation or the Nintendo 64 is a [3D project](../language.md#3d-projects). For the second it becomes a
cartridge, a `.z64`; for the first, a program that emulators start. Once that has [stages](../language.md#stages-in-space), it is a disc of two files, `.bin` and `.cue`: open the `.cue`.

## Write for all of them

**Never write 320.** Use `screen.width`, and the game is right on all machines:

```rust
let SHIP = image("gfx/ship.png", 16, 16);

struct Player;

on start {
    let middle = (screen.width / 2 - 8) as fix;
    spawn(Pos { x: middle, y: 180.0 }, Sprite { image: SHIP }, Player);
    front.text(screen.width / 8 - 9, 1, "TOP RIGHT");
}
```

Where a machine needs something else, ask which one it is. Only the branch that fits is in
the program, so this costs nothing:

```rust
let RAIN: i16 = if target.pc { 60 } else { 30 };

on start { front.number(1, 1, RAIN as i32, 2); }
```

**Where the machines go about it differently**, give each a [file of its own](../language.md#files-for-a-machine).
`light.snes.rv` takes the place of `light.rv` on a Super Nintendo, and the rest of the game calls
the same functions. If one of them lacks something or has other values, `rivet check` and BitStudio say so
in that file. BitStudio looks at a file for a machine that has it, whichever is chosen.

**Try the consoles early.** Change the target once a day, not at the end. A PC is so much
faster that it hides everything that is slow.

## When it gets slow

A frame that takes too long is shown late, and the game slows down. The usual causes, and
what helps:

- **Drawing what has not changed.** Playfields and texts stay. Write a score when it
  changes.
- **Pairs.** 20 things that all look for each other are 400 tests. Use tags so that only
  those that matter meet, and let some of them wait a frame.
- **Dividing.** A division of `fix` numbers is slow on the consoles. `* 0.5` costs a
  shift, and so does any power of two.
- **`front.write`.** A letter costs about a thirtieth of a frame. Write a line once, or
  letter by letter in a script.
- **Drawing on the canvas.** Spread one picture over several frames.

`random(n)`, `sin` and `cos` need no division. For pixels, `sin_times(angle, 40)` is much faster
than `(sin(angle) * 40.0) as i16`. A short function that only gives a value, such as
`fn solid(kind: u8) -> bool { kind > 2 }`, costs a console no call.

## Mistakes that only a PC reports

A PC stops when an index is outside of an array, or when `e[Brick]` is used for an entity
that is `none`, and says where. A console reads the wrong memory and goes on. So play on
the PC first, look at the **Console**, and use `log(value)` to see numbers there:

```rust
system watch {
    if pad.pressed.a { log(screen.ticks as i32); }
}
```

## Playing the same thing twice

[Tests](testing.md) are the shortest way to a certain place in a game. For anything else there are recordings.

`rivet run --record run.keys` writes down which buttons are held in which frame, and what
the game logs. `rivet test --script run.keys --frames 1893` plays that again without a window
and prints the log; the last line of the list has the number of frames. So a mistake that
took minutes to reach is there again in a moment, and `log` at the start and the end of a
level tells how long somebody took for it. A recording starts without saved games, and
<kbd>F5</kbd> begins another one in a file of its own. Such a list can be written by hand, too: `30 1 right+a` holds
these from frame 30 on, by the first player, and `90 1 none` lets go. In a 3D project `30 1 stick:64,-127` is a stick halfway to
the right and all the way down.

## When it gets big

**Memory**, below the editors, shows how full each console is; see
[How big the game is](ide.md#how-big-the-game-is).

## Giving it to others

- **Build > Build all** makes the ROMs and the PC file, in the folder `build` of the
  project.
- **Build > Export PC program** makes a program that needs no BitStudio.
- **Build > Export web page** makes a single page that runs in a browser.

A [saved game](../language.md#saved-games) of an exported program is in a `.sav` file beside
it, and that of a web page in the browser that played it.

Players of an exported program choose their own keys: <kbd>F1</kbd> opens the settings, and a
line says so for the first five seconds. They can also try keys and controllers there, and switch
the look of an old television and whole-number scaling. The choices are in a `.settings` file
beside the program. <kbd>F5</kbd>, or a row of the settings, resets the game. So name buttons, not keys, in what a game says: *Press Start*.

The ROMs are tested on emulator cores and not on real hardware yet. Games run at 60 frames
a second, as on consoles from Japan and America; European ones are not handled.

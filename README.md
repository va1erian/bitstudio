# BitStudio

Write a game once, and run it on a **Mega Drive**, a **Super Nintendo**, a **PC**
and in a **browser**. BitStudio is a small language, **Rivet**, with compilers that make real
cartridge images, and an IDE with a code editor, a pixel editor, editors for maps,
meshes and levels in space, a music and instrument editor and built-in emulators.

**[Play the demos](https://va1erian.github.io/bitstudio/)**

![Brick Storm on the PC, the Mega Drive and the Super Nintendo](docs/images/bricks.png)

*[Brick Storm](examples/bricks), one source for the PC, the Mega Drive and the
Super Nintendo (left to right).*

![Emberfall: its title on the PC, a fight in the woods on the Mega Drive, a city of mirrors on the Super Nintendo](docs/images/emberfall.png)

*[Emberfall](examples/emberfall), a role-playing game in nine chapters: diced heroes, seven
cities and a boat between them, fights turn by turn, a ride in a mine cart, a ball, and one
source for every machine.*

![Hard Landing: its title on the PC, drones over a foundry on the Mega Drive, a face as large as the screen on the Super Nintendo](docs/images/hard_landing.png)

*[Hard Landing](examples/hard_landing), a run and gun of five stages and ten bosses, with everything
in it rendered from 3D models.*

![Sphere World: a sphere on the PC, a cube on the Mega Drive, a lattice on the Super Nintendo](docs/images/shapes.png)

*[Sphere World](examples/shapes), solids made of 64 sprites that turn in space, at
60 frames a second on all three.*

![Chess 3D: the title on the PC, a move on the Mega Drive, the board turned on the Super Nintendo](docs/images/chess.png)

*[Chess 3D](examples/chess), a board drawn as solids into a bitmap, with pieces that
are sprites, and an opponent that looks up to five moves ahead.*
![Copper Coast: the morning on the PC, sunset on the Mega Drive, night on the Super Nintendo](docs/images/copper.png)

*[Copper Coast](examples/copper), a day by the sea made of raster effects: a colour
and a scroll for each line of the picture.*

![Three Hours by the Lake: dawn on the PC, noon on the Mega Drive, night on the Super Nintendo](docs/images/lake.png)

*[Three Hours by the Lake](examples/lake), pictures that [fill the screen](docs/language.md#a-picture-that-fills-the-screen)
in as many colours as each machine can show.*

![A wooden crate and a gem of coloured faces, the same on the PC and the PlayStation](docs/images/crate.png)

*[Crate](examples/crate), the first [3D project](docs/language.md#3d-projects), on the PC
and the PlayStation.*

![A walled yard with trees in the fog, on the PC and the PlayStation](docs/images/yard.png)

*[The Yard at Dusk](examples/yard), a 3D game to walk around in: gems push the fog back, and
wisps take your light. On the PC and the PlayStation.*

![Somebody with a straw hat beside a lamp that is lit, on the PC and the PlayStation](docs/images/keeper.png)

*[The Keeper's Round](examples/keeper): a [figure in eleven parts](docs/language.md#figures) walks through a garden
in the evening and lights its lamps, and each brings another instrument into the song. On the PC and the PlayStation.*

![Six toy cars race through a garden, on the PC, the PlayStation and the Nintendo 64](docs/images/lawn.png)

*[Lawn Rally](examples/lawn), the sequel to Clay Rally in 3D: six toy cars race around a house, through an office,
down a street and across an airport, with the camera behind yours. On the PC, the PlayStation and the Nintendo 64.*

![Emberfall Undergrounds: eyes on a bandit, on the PC; the same one held up beside a hole, and a stove on legs at the door, on the PlayStation](docs/images/undergrounds.png)

*[Emberfall Undergrounds](examples/undergrounds), the first contract of a [larger plan](docs/undergrounds/README.md): two floors of
rooms from a number, seen from behind one's back, fights eye to eye, throws into holes and walls, and a way out that is not the way in. On the PC and the PlayStation.*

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

![The IDE with Brick Storm running](docs/images/ide.png)

- **Entities, components, systems and events** are part of the language.
- **Scripts** are functions that wait for the player or for time, and read from top to bottom.
- **Sprites, playfields, input and sound** are the same everywhere. The compiler
  arranges tiles and palettes for each machine and says so when they do not fit.
- **A canvas** takes lines, shapes and solids in space, the same to the pixel everywhere.
- **Songs, effects and instruments** are data in `.snd` files, which the editor draws.
- **Instruments** are FM synthesis on every machine, from a library or your own. The
  Super Nintendo plays recordings of them that the compiler makes.
- **Samples** from WAV files, or from a SoundFont with `rivet sample`, fitted to what
  each machine has room for.
- **Gradients, copper bars and waves**: colours and scroll that change from line
  to line, done by the raster hardware of each console.
- **Stages** give each scene of a game all of video memory and all colours. In a 3D project
  they come from a disc on the PlayStation, and from the cartridge on the Nintendo 64.
- **3D projects** for the **PlayStation**, the **Nintendo 64** and the PC: textured and lit meshes, flat
  pictures that face the camera, fog, lamps, figures that move, sounds that have a place,
  saves, and models from Blender or Blockbench. The
  [guide](docs/guide/first-3d-game.md) builds a first game, and the
  [plan](docs/rivet3d-plan.md) says what comes next.
- **Native code** for the 68000, the 65816 and MIPS, and [microcode](docs/n64-hardware.md#how-it-draws) for the Nintendo 64;
  a fast bytecode on the PC.
- No external assembler, SDK or emulator is needed.

## Start

**[Open BitStudio in your browser](https://va1erian.github.io/bitstudio/studio/)**: the whole IDE, with
all examples, and nothing to install. It is built from `main` with each change, and your projects
stay in your browser ([how it works](docs/web-ide.md)).

Programs for Windows and Linux are attached to each
[release](https://github.com/va1erian/bitstudio/releases). To build from source,
you need [Rust](https://rustup.rs). BitStudio is developed on Windows. On Linux
it also needs the development files of ALSA and udev (on Ubuntu,
`libasound2-dev libudev-dev pkg-config`).

```bash
cargo run --release -p bitstudio -- --project examples/bricks
```

or without the IDE:

```bash
cargo build --release
target/release/rivet new mygame
target/release/rivet run mygame --target md
target/release/rivet build mygame --export
target/release/rivet test mygame     # the tests in mygame/tests, written in Rivet
```

`rivet-player`, which `cargo build --release` builds, must be beside the IDE to export
PC programs from it.

A game can also become a single web page, which needs no server:

```bash
python tools/install_web_tools.py   # once
python tools/build_web_player.py
target/release/rivet build mygame --web
```

The IDE has both in its Build menu.

Keys while a game runs: arrows, <kbd>Z</kbd> <kbd>X</kbd> <kbd>C</kbd> for A, B
and C, <kbd>Enter</kbd> for Start; in 3D games also <kbd>V</kbd> for Y, <kbd>Q</kbd> and
<kbd>E</kbd> for L and R, and <kbd>Backspace</kbd> for Select. In the PC and the web player,
<kbd>F2</kbd> switches the look of an old television and <kbd>F3</kbd> whole-number
scaling; <kbd>F11</kbd> is full screen. On a phone the page has buttons.

In a game's own window <kbd>F1</kbd> opens its settings, as a line says when the game
starts. There every key can be changed and tried out, and the old television switched off. The
choices are kept for the next time. <kbd>F5</kbd> resets any game: it begins again, with what it
saved.

On the desktop, in the IDE and in a game's own window, game controllers play
too: the first is player one, the second player two. The d-pad or left stick
steers, A and B are A and B, X is C, Y is Y in 3D games and C in others, and the
shoulders, Start and Select are what they are called. So it is in the
web player too, where a browser shows a controller only once a button on it was
pressed.

![Emberfall with the look of an old television](docs/images/crt.png)

## Documents

- [Guide](docs/guide/index.md) and [cookbook](docs/cookbook/index.md), also in the IDE under F1
- [The language](docs/language.md) and [its keywords](docs/keywords.md)
- [The sound editor](docs/sound-editor.md)
- [Architecture](docs/architecture.md)
- [The game maker](studio/README.md): say what you want to play, and a team of language models builds it in Rivet
- [BitStudio in a browser](docs/web-ide.md)
- [Conventions for contributors](AGENTS.md)
- [Third-party code](THIRD_PARTY.md)

## Limits

- 60 frames a second (NTSC) only; PAL consoles are not handled.
- The console builds are tested on the [jgenesis](https://github.com/jsgroth/jgenesis)
  and [starpsx](https://github.com/va1erian/starpsx) emulator cores, not on real hardware yet.
- Brick Storm keeps 60 frames a second on the consoles in normal play, and slows
  to roughly 40 while about 18 or more things move at once.
- The board of Chess 3D moves at about 8 pictures a second on the Mega Drive and 5 on
  the Super Nintendo, and nothing else moves meanwhile; the rest runs at 60, except
  while the board is drawn anew after a move, and at 30 while the computer thinks.
  With more than 17 pieces on one line of the screen, which is rare, a Super Nintendo
  would leave parts of some out.
- Two playfields of 64x32 tiles and one screen mode per machine: no Mode 7, no
  window layers. Lines of the picture can have their own backdrop colour and
  sideways scroll, nothing else.
- Sound is six voices, and sixteen in 3D projects. A Mega Drive plays two recorded samples at a time, at about
  10.5 kHz: one at any pitch, and one drum that always has the same. It has five voices
  for the rest in a program with samples.
- The picture editor has no Text tool: it needs fonts, which BitStudio does not
  ship yet.
- Exported PC games run on the system they were exported on.

## Licence

GPL-3.0-or-later, because the emulator cores are; see [LICENSE](LICENSE). Every
built game contains a small part of Rivet (its library, and the runtime or the
player), which is under the same licence. There is no exception for games yet.

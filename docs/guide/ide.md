# Working in BitStudio

## The window

The files of the project are at the left, the game at the right, and between them what you
work on. Below the editors are the **Problems**, the **Console** and the [**Memory**](#how-big-the-game-is).

- **Move a panel** by dragging its title: to another side of the window, or away from the
  sides to let it float. Drag the line between panels to resize them.
- **Close a panel** with the cross in its title, and open it again in the **View** menu.
  The game's panel opens by itself when a game runs.
- **View > Reset panels** puts everything back.

BitStudio remembers the arrangement. For small laptops: close the explorer, or let the
game float.

## Tabs

- A double click in the explorer opens a file in a tab.
- **Close a tab** with a click of the middle mouse button on it, or the current one with
  Ctrl+W. You are asked first if it has unsaved changes.
- Drag the tab of a picture or of this guide out of the row, or choose **View > Detach
  tab**, to give it a window of its own. The guide has a button for it too, and one in its
  window to come back. That is handy with a second screen.

## Keys

| Key | |
|---|---|
| F1 | this guide |
| F5, Shift+F5 | run (go on, when debugging is stopped), stop |
| Ctrl+F5 | [debug](debugging.md) |
| F9, Shift+F9 | breakpoint, its condition |
| F10, F11, Shift+F11 | step over, into, out |
| F6 | a sound file as text or as notes |
| F7 | build |
| F8 | play or stop the chosen sound |
| F12 | go to where the name at the caret is declared |
| Ctrl+S, Ctrl+Shift+S | save, save all |
| Ctrl+F, F3 | find, find next |
| Ctrl+Z, Ctrl+Y | undo, redo |
| Ctrl+W | close the tab |
| Ctrl+N, Ctrl+O | new project, open project |

In a running game: arrows, Z X C for A, B and C, and Enter for Start; in a 3D game also V for Y, Q and E
for L and R, and Backspace for Select. Click the game first
if it does not listen.

## While you type

The program is checked all the time, saved or not. What is wrong is in **Problems**; a click
goes to the place. The editor also offers names as you write, and what `front.`, `pad.` and
others can do after their dot.

## What is this name?

**F12**, or **Edit > Go to definition**, goes from the name at the caret to the place that
says what it is. So do **Ctrl+click** on a name, which is underlined while Ctrl is held,
and **Go to definition** in the menu that a right click on a name opens. The right click
itself leaves the caret and the selection where they are.

- A name of the project leads to its declaration, in whichever file that is. That works for
  fields, events, local names, sounds, and the instruments in `notes` too.
- What comes with the language and is written in Rivet, such as `random` or `front.put`,
  leads to its source. It opens in a tab of its own and can only be read.
- A [keyword](../keywords.md) leads to its explanation in this guide, and so does what has
  no source, such as `spawn`, `pad.a` or `fix`.

## How big the game is

**Memory**, below the editors, says what the game takes on a Mega Drive and on a Super
Nintendo, whichever machine is chosen. The numbers follow what you type, a moment after the
program has no problems; until then those from before stay.

| | |
|---|---|
| ROM | the cartridge: code, pictures, sounds and tables. The file is larger, as cartridges come in fixed sizes |
| Work RAM | variables, one place in each component for every entity there can be, and what the language needs itself |
| Tiles in video memory | the pictures of the [stage](../language.md#assets) that has the most, letters and the canvas |
| Sprite tiles in video memory | the same for sprites, which only a Super Nintendo keeps apart |
| Sound memory | the sound processor of the Super Nintendo. Its recordings of instruments are made to fit, so a high number is no reason to worry; the lines below it say how good they are |

Below the tiles are the name of that stage and its largest pictures. For a tile sheet it
says how many of its tiles are ever within one screen of a map: the rest is only there for
elsewhere in the map. For an image it says how many frames it has, and for how many there is
room, if [its declaration](../language.md#assets) says so. **Letters, in memory of their own** are not
in the number above: a Super Nintendo has room for them [beside the
pictures](../language.md#letters-of-their-own-width) in most games.

The recordings of a Super Nintendo game all have one of ten steps, and the build takes the
best that fits beside the songs. **Attack** is how long the beginning of an FM instrument is
recorded before a short part repeats, and **rate** how many samples a second those from
[WAV files](sound.md#recordings) have. More instruments, wider ranges of notes and longer
songs lead to a later step, which sounds duller. Rests and held notes take next to nothing.

The numbers are those of a real build, so they are exact, except for memory that has to be
kept free for the worst case: the stack, and on a Super Nintendo the local variables. If a
game is too big for a machine, its row says so. To save work RAM, lower `entities` in
`rivet.toml` first.

`rivet size` prints the same in a terminal.

## Looking closely at a game

**Pause**, **Step** and **Reset** are below the picture. A step is a single frame, which is
how one finds out why a shot went through a wall. What the program gives to `log` is in the
**Console**.

**Screenshot** saves the picture as a file. While debugging, these buttons work the
debugger.

To stop in the middle of a frame, on a line of your choice, and see the variables and
entities, use the debugger: see [Debugging](debugging.md).

## The other editors

- **Pictures** (`.png`): layers, selections and tools to paint. The program sees a picture as
  soon as it is saved. **View > Map Preview** tries tiles out while you draw them: pick some
  from the sheet, put them on a map, and every stroke shows there at once.
- **Maps** (`.map`): paint levels with the tiles of a sheet, place the
  [things](pictures.md#what-stands-in-a-level) that the code declares, and move the camera
  over them to see which are there.
- **Levels** (`.level`) of 3D projects: put meshes and things into a place in space, and see it
  as the console draws it; see [below](#a-level-in-space).
- **Figures** (`.figure`) of 3D projects: see how each movement looks, and go through its poses; see
  [Figures from Blender](figures.md#seeing-it-move).
- **Sounds** (`.snd`): the second face of a sound file; see [Sound and music](sound.md).

They all write plain files that other programs can read, so you can use your own tools too.
**File > Open as text** opens the selected map, level or figure in the code editor.

## A level in space

**File > New level** makes a level, and a double click opens it. The list at the left has every mesh of the
project and every thing that the code [declares](first-3d-game.md#things-in-the-yard).

- **Place** (P): choose something in the list, and click where it goes. It lands on what is below the pointer: the ground, a
  terrace, or another crate. `y` says how high over that. The fields are for all that you
  place from now on.
- **Choose** (C): click something to change it, and drag it to move it. A second click at the same place chooses what is
  behind. The arrow keys move it by a step of **Snap**, Page Up and Page Down raise and
  lower it, R turns it and Delete takes it away.
- A **right click** on something places more like it.
- A mesh can have a **Name**. A program [switches it on and off](../language.md#rooms) by that, like a door.
- **Light and fog** (L): the light, the fog, the backdrop, and how far around the camera things live.

To **look around**, drag with the right button. W, A, S, D walk, Q and E go down and up, the wheel
goes to where the pointer is, and the middle button drags the level along. **Look at it** (F) goes
to what is chosen, or shows all, and **From above** is the best place to begin.

What is drawn is what the PC and the PlayStation draw, pixel by pixel, and the thin lines are the edges of
their screen. The status bar says **how full the list of faces is** from where the camera is. Go to
where a player will be and look: over 100% the machine leaves something out, and the
game's panel says so too when it happens there.

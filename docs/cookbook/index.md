# Cookbook

Each recipe is one pattern that many games need, built from scratch. It explains
the parts, and ends with a whole program that runs.

| Recipe | What it builds | What it shows |
|---|---|---|
| [Touching things](collisions.md) | a ship that gathers stars and avoids others | hit boxes, taking hits, a moment of safety after one |
| [Walls and floors](platformer.md) | a hero who runs and jumps | solid tiles, gravity, a jump that feels right |
| [Events](events.md) | one catch with points, sparks, sound and a new round | parts of a game that do not know each other |
| [Scripts](scripts.md) | a talk with a question, and a cutscene | text letter by letter, choices, moving actors |
| [Title, game and game over](modes.md) | a game with a beginning and an end | modes, starting over, fading |
| [Shots, enemies and waves](shooting.md) | a small shooter | reload times, waves from a table, enemies with several hits |
| [A world larger than the screen](camera.md) | a landscape to fly through | a camera, drawing at the edge, far hills, a shake |

## To try one

1. Choose **File > New project** and the **Starter** template. The recipes use its
   pictures: `gfx/ship.png`, `gfx/star.png` and `gfx/sky.png`.
2. Copy the recipe's whole program over `src/main.rv`: select it
   here and press Ctrl+C, then Ctrl+A and Ctrl+V in the editor.
3. The Starter has sounds of its own in `src/sound.snd`. Replace what is there with the
   recipe's sound file if it has one, and delete it otherwise.
4. Press F5. Arrows move, and Z is the A button.

Then change things. Every recipe has a few numbers at its top that are made to be
played with, and ends with ideas for going on.

All of them run on the PC, the Mega Drive and the Super Nintendo without a change.
If something in them is new to you, the [guide](../guide/index.md) explains the
features one by one, and [the language](../language.md) has all the details.

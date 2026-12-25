# Working in BitStudio

## The window

The files of the project are at the left, the game at the right, and between them what you
work on. Below the editors are the **Problems** and the **Console**.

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
| Ctrl+S, Ctrl+Shift+S | save, save all |
| Ctrl+F, F3 | find, find next |
| Ctrl+Z, Ctrl+Y | undo, redo |
| Ctrl+W | close the tab |
| Ctrl+N, Ctrl+O | new project, open project |

In a running game: arrows, Z X C for A, B and C, and Enter for Start. Click the game first
if it does not listen.

## While you type

The program is checked all the time, saved or not. What is wrong is in **Problems**; a click
goes to the place. The editor also offers names as you write, and what `front.`, `pad.` and
others can do after their dot.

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
  soon as it is saved.
- **Maps** (`.map`): paint levels with the tiles of a sheet.
- **Sounds** (`.snd`): the second face of a sound file; see [Sound and music](sound.md).

They all write plain files that other programs can read, so you can use your own tools too.

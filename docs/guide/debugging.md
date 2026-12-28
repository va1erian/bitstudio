# Debugging

A game that does the wrong thing does not say why. The debugger stops it in the middle
and lets you look: at the line it is on, at every variable and every entity. It works
with the **PC** target.

## A hunt

A star falls on the ship. The ship catches it, that is a point, and the star should start
again at the top. Make a new project, put this in place of what is in
`src/main.rv` and press F5:

```rust
let STAR = image("gfx/star.png", 8, 8);
let SHIP = image("gfx/ship.png", 16, 16);

struct Player;
struct Falling { speed: fix = 2.0 }

let mut score: i32 = 0;

on start {
    spawn(
        Pos { x: 152.0, y: 192.0 },
        Sprite { image: SHIP },
        Hitbox { w: 16.0, h: 16.0 },
        Player,
    );
    spawn(
        Pos { x: 156.0, y: 0.0 },
        Sprite { image: STAR },
        Hitbox { w: 8.0, h: 8.0 },
        Falling,
    );
    front.text(1, 1, "SCORE");
}

system fall {
    for (pos: mut Pos, falling: Falling) {
        pos.y += falling.speed;
        if pos.y > screen.height as fix { pos.y = -8.0; }
    }
}

system catch {
    for (ship: Entity, Player) {
        for (star: Entity, pos: mut Pos, Falling) {
            if touching(ship, star) {
                score += 1;
                pos.y -= 8.0;
            }
        }
    }
}

system show {
    front.number(7, 1, score, 4);
}
```

The star comes down, meets the ship and stays there, trembling, while the score runs up
for ever. One star, one point was the plan.

**1. Stop where it happens.** Points are made in one line, `score += 1;`. Click in the
gutter, on its line number: a red dot appears. Press **Ctrl+F5**. The game runs in the
**Game** panel, and stops when the ship and the star first touch. The line about to run is
highlighted; it has not run yet.

**2. Look around.** The **Entities** tab of the **Debugger** panel lists both entities;
the arrow beside one opens it. `#0` has `Player`: the ship, at a `y` of 192.0. `#1` has
`Falling`: the star, at a `y` of 186.0. The **Variables** tab shows `score`, which is 0.

**3. Keep an eye on the star.** In the **Watches** tab type `#1[Pos].y` and press Enter.
It says 186.0.

**4. Step.** Press **F10**. The point is counted: `score` is 1, and the highlight is on
the next line, `pos.y -= 8.0;`. Press F10 again. The watch now says **178.0**.

That is the bug. The star should be back at the top, at -8, and it has only hopped up by
8 pixels. It falls 2 pixels a frame, so four frames later it touches the ship again.

**5. Make sure.** Press **F5** to go on. The game stops in the same line almost at once:
the watch says 186.0 again, and `score` is 1, about to be 2.

The line has `-=` where it should have `=`:

```text
pos.y = -8.0;
```

Press Shift+F5, correct it and press Ctrl+F5. Now the game stops once for each catch,
with a whole fall from the top between two stops. Click the red dot to take the breakpoint
away.

## Starting and ending

**Run > Debug**, the **Debug** button of the toolbar or **Ctrl+F5** saves, builds the PC
game and runs it in the Game panel, and opens the **Debugger** panel. With another target
chosen, BitStudio asks you to choose PC.

| Key | |
|---|---|
| Ctrl+F5 | debug |
| F5 | go on, when stopped |
| Shift+F5 | end |
| F9, Shift+F9 | breakpoint at the caret, its condition |
| F10 | step over |
| F11, Shift+F11 | step into, step out |

F5 by itself still runs the game without the debugger.

The rules of a game are the same on all three machines, so a mistake in its logic can be
found on the PC. What depends on a console, such as how long a frame takes there, cannot.

## Breakpoints

A click in the gutter of a `.rv` file, on the line numbers, sets a breakpoint; so does F9
on the line of the caret. A red dot marks it, and it moves along as you edit.

- On a line without a statement (blank, a comment, a `}`) it works at the next statement
  of that function. When debugging starts, the status bar says which line that is.
- On the first line of a function, system or handler it works at its first statement. A
  system with a condition, such as `system alarm if score > 100 {`, has the condition
  there: it stops at it every frame, whether it holds or not.
- Inside a loop or the body of a query it stops for each pass, so for each entity. The
  first line of a `for`, or of a simple `while`, is reached once, when the loop begins. A
  `while` whose condition calls a function stops there on each pass, and on `loop {` a
  breakpoint works at the first statement inside.

**Shift+F9** gives a breakpoint a condition, and the game stops there only when it holds:

```text
lives == 0
hero[Pos].x > 100.0
mode == Mode::Play
!alive
```

A condition is a path, or `!` and a path, or a path, one of `==` `!=` `<` `<=` `>` `>=`
and a value or a second path. One that cannot be worked out, such as `hero[Pos].x > 1`
while `hero` is `none`, stops the game too, and the panel says why.

**Run > Remove all breakpoints** clears them. Breakpoints are kept until you close the
project.

## Stepping

| | |
|---|---|
| **F10** step over | the next statement, without going into the functions it calls |
| **F11** step into | the same, but into a function |
| **Shift+F11** step out | until this function is done |
| **Step frame** (button) | one frame of the game |
| **Pause** (button) | stops a running game |

The buttons are at the top of the **Debugger** panel. **Pause**, **Step** and **Reset**
under the game work too.

Several statements on one line take a press each. On a line that both declares a name and
uses it, the value shown for that name before the line has run may not be the right one.

The highlighted line is the one about to run. Functions of the library, such as
`front.text` or `spawn`, are passed over. A step past the end of a system arrives in the
next one, and stepping over `wait(60)` in a script arrives after the wait.

**Pause** stops before the next statement, so it cannot stop a loop with nothing in it,
such as `while n == 0 {}`: that ends as an error at its line.

While the game is stopped, the picture is that of the last finished frame: what the
current frame has drawn so far is not on it yet.

## The Debugger panel

Values can be read here, not changed.

### Variables

At the top are the calls, the innermost first. Click one to go to its line and see its
variables. A script that waits is listed too, below the systems that run meanwhile. Under
the calls are the local variables and the globals; arrays and structs open.

A `fix` is shown with decimals, an enum by its name, no entity as `none`. A `let` without
`mut` outside functions is a fixed value, not a variable: it is not listed and cannot be
watched.

### Watches

Type a path and press Enter:

```text
score
board[3]
board[i]
player.hp
hero[Pos].x
#5[Pos].x
```

`#5` is the entity in slot 5. A watch is a path, not a calculation.

Tick the box of a watch and the game stops at the statement after the one that
changed the value. That finds who is writing to something that should be left alone.

### Entities

All entities that are alive, by slot, with their components and values. A chooser shows
only those with one component. The list refreshes while the game runs.

After `despawn` a slot is used again, so `#5` can later be a different entity.

### Systems

The systems in the order in which they run, each with its queries, how many entities match
now, and the instructions it took in the last frame, the functions it calls included. To
stop when a system begins, choose it and tick the box under the table. Watches and these
boxes are remembered until you close the project.

The instructions are those of the PC's virtual machine. They are good for comparing one
system with another, and do not tell how long a console takes.

## Errors

An error, such as an index out of range, stops the game at its line, with everything there
to be looked at. From there you can only **Reset** (under the game), **Stop** or debug
again.

Write a [test](testing.md) that shows a mistake before you correct it, and it will not come back.

## Editing while debugging

The game that runs is the one that was built. If you change, rename or delete a `.rv` or
`.snd` file, the panel says that the running game is older. It still loses the breakpoints
you remove, but is not given new ones or new conditions. The highlight, and a click on a
call or a system, follow lines that move and files that are renamed; the panel goes on
naming both as they were built. The highlight goes if its line is deleted. A changed
picture, map or setting is not noticed. Debug again to run what you have now.

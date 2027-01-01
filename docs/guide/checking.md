# Checking

BitStudio checks a project while you type and lists what is wrong below the code. On the
command line, `rivet check` does the same for a whole project:

```text
rivet check mygame
```

```text
src/main.rv:3:13: there is no `gol` here
    did you mean `gold`?
```

It looks at each machine of the project in turn, then at its [tests](testing.md), and shows
the errors of the first that has some. The exit code is 0 only if there are none.

Without errors it tells what the project declares and nothing uses: functions, constants and
variables that neither the code, nor a map or level, nor a test comes to. These are warnings.
Of a [file for certain machines](../language.md#files-for-a-machine) it is told what is of no use on any of them.
So is a [figure that is to begin with a movement](../language.md#a-movement-that-is-lacking) which its file does not have.
They do not change the exit code, and the project can be built:

```text
src/main.rv:7:4: warning: nothing uses the function `greet`
    remove it, or call it `_greet` to keep it
1 warning
```

## Models

A PlayStation has no depth buffer: it draws [whole faces from far to near](../language.md#components-in-space). `rivet models` looks at how
that comes out for the meshes and figures in the folder of a 3D project, also for those that the game does not use yet:

```text
rivet models mygame
```

```text
models/coat.mesh: 48 faces, 2 open edges, 0.4% in the wrong order
    line 31: no face goes on at the edge from `hem3` to `hem4`
    line 31: no face goes on at the edge from `hem4` to `hem5`
models/hero.figure: 293 faces, 14 poses, 0.3% in the wrong order
models/leg.mesh: 25 faces, closed, 0.0% in the wrong order
```

- **Open edges** are where the skin of a model ends, so that one sees into it. Two faces meet at an edge if both have it whole: a point in the
  middle of a long edge opens it, and can be seen as a gap on a console. A floor or a wall is open and right.
- **A face that goes through another** is named with its line. One of the two hides all of the other there. Cut both where they meet, or let one end.
- **In the wrong order** are the pixels that show something which is behind something of another colour or texture. The model is looked at from 16
  sides, 50 degrees from above, and a figure in each of its poses. Below 3% is a good aim. What helps is a closed skin, parts that end where
  the next one begins, and faces of about the same size. A model that reaches more than 32 units from its middle is not looked at.
- Faces that are mixed with what is behind them count for none of this.
- [The mesh editor](ide.md#a-mesh-of-your-own) shows open edges and faces that go through each other at the mesh itself.

With `--most 3` the exit code is only 0 if each figure could be looked at in all of its poses, has at most 3% in the wrong order, and all its parts are closed.
That is for a script that checks a game.

## For programs

With `--json`, each problem is a JSON object on a line of its own, for an editor, a script or
an agent. Nothing else goes to the standard output, and without problems nothing does. The
exit code is the same.

```text
rivet check mygame --json
```

```json
{"severity":"error","target":"pc","file":"src/main.rv","line":3,"column":13,"end_line":3,"end_column":16,"message":"there is no `gol` here","help":"did you mean `gold`?"}
```

| Field | What it is |
|---|---|
| `severity` | `"error"`: the project cannot be built. `"warning"`: it can be |
| `target` | the first machine of the project that has the problem: `pc`, `md`, `snes`, `ps1` or `n64`. A mistake of the tests has the `pc` they run on. A warning is about all machines and has none |
| `file` | the file from the project's folder, with `/`: a source, a map or level, or `rivet.toml`. A map that cannot be read at all is a problem of the source that names it |
| `line`, `column` | where it begins. Both count from 1, columns in characters |
| `end_line`, `end_column` | where it ends: the first place after it. A problem of a map is about its whole line |
| `message` | what is wrong |
| `help` | what to do about it |

A field is left out if there is nothing to say: `help` often, `target` of a warning or if the project cannot
be read at all, and `file` with the lines and columns if the problem is not at one place. Such a
message names the file or the setting itself. More fields may be added later.

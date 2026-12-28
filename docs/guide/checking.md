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
They do not change the exit code, and the project can be built:

```text
src/main.rv:7:4: warning: nothing uses the function `greet`
    remove it, or call it `_greet` to keep it
1 warning
```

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
| `target` | the first machine of the project that has the problem: `pc`, `md`, `snes` or `ps1`. A mistake of the tests has the `pc` they run on. A warning is about all machines and has none |
| `file` | the file from the project's folder, with `/`: a source, a map or level, or `rivet.toml`. A map that cannot be read at all is a problem of the source that names it |
| `line`, `column` | where it begins. Both count from 1, columns in characters |
| `end_line`, `end_column` | where it ends: the first place after it. A problem of a map is about its whole line |
| `message` | what is wrong |
| `help` | what to do about it |

A field is left out if there is nothing to say: `help` often, `target` of a warning or if the project cannot
be read at all, and `file` with the lines and columns if the problem is not at one place. Such a
message names the file or the setting itself. More fields may be added later.

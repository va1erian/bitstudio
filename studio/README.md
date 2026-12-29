# The game maker

Somebody says what they want to play. A designer talks it through with them, a small team builds it in Rivet, and
they get ROMs for the Mega Drive and the Super Nintendo, a PC file and a page that plays in a browser. While it is
made, a page shows who works on what, pictures of the game, what it has cost, and the game itself to play as it is.

```bash
cargo build --release -p rivet-cli -p rivet-player
python tools/install_web_tools.py && python tools/build_web_player.py   # to play in the browser
pip install pillow
python -m studio serve                                                  # http://127.0.0.1:8130
```

A model that OpenCode does not list yet, such as the one set now, goes under `[unlisted]` in `studio.toml` with its prices.

It also needs Python 3.11, git, [OpenCode](https://opencode.ai/docs), and `FIREWORKS_API_KEY` in the environment. Models, efforts and
limits are in [studio.toml](studio.toml). Games go to `BitStudio games` in the home folder, or to `STUDIO_GAMES`.

Beside the ROMs, the page gives the **Rivet project** as a zip: code, pictures, sound, tests and design of all that is finished, to go on with in BitStudio
or with `rivet`. Its `gfx/` and `maps/` are drawn from `art/` by `python studio/art/px.py`, run in the project's folder.

## The way of a game

```text
 interview ──▶ design ──▶ two reviews ──▶ revised ──▶ plan ──▶ core ──▶ tasks side by side ──▶ playtest ──▶ done
     ▲           │                           │                              ▲                     │
  the person   the person: "write it"    the person: "build it",            └──── what to mend ◀──┘
  answers                                 or what to change
```

| Step | Who | It is over when |
|---|---|---|
| Interview | the designer and the person | there is a [brief](skills/game-interview/SKILL.md), and the person says so |
| Design | the designer | all [pages and their parts](design.py) are there |
| Review | two reviewers who do not know of each other: rules and sums, play and pace | each has written a report |
| Revision | the designer | `reviews.md` says what was taken and what was not |
| **Approval** | **the person** | they press "Build this game". What they say instead goes back to the designer |
| Plan | the planner | the [plan](plan.py) can be followed: no rings, and no two at once who own a file |
| Building | up to three workers | every task has passed the checks, together with all that was finished before |
| Playtest | the playtester | two rounds, or nothing important is left |

The form of the design is taken from those of [Emberfall](../examples/emberfall/design/README.md),
[Tether](../examples/tether/design/README.md), [Clay Rally](../examples/rally/design/README.md) and
[Undergrounds](../docs/undergrounds/README.md): one idea behind all of it, pillars that forbid something, a shape in minutes, decisions with
what was not taken, numbers that say whether they were calculated or guessed, an order of work whose first step is a grey box, and
two reviews with their answers.

## Who decides

**Models write, and programs decide.** A cheap model writes good code when it hears at once what is wrong with it, and is a
poor judge of whether it is finished. So the order, the tries and the end are plain code ([pipeline.py](pipeline.py), [team.py](team.py)),
and "done" is what [Rivet's own tools](rivet.py) say:

1. `px` draws all pictures and maps from their sources.
2. `rivet check` finds no error, and no file reaches 500 lines.
3. `rivet test` passes.
4. `play/smoke.keys` plays from the title into the thick of the game on all three machines. Nothing crashes, no picture is nearly empty, and
   not all are the same.
5. Both consoles keep up at the busiest moment ([pace.py](pace.py)): a letter changes in each turn of a copy of the game, and of 120 pictures in
   a row at most 12 may be the same as the one before. The script is played, then the studio holds each direction and button for ten seconds more,
   and the worst 120 count. A picture that stands for longer is a level being drawn, which is fine unless it fills those two seconds. A hidden letter
   is found by playing it on the PC as well, which is never late.

What fails goes back to the same worker with the words of the tool, four times at most. Then the task is stuck, what does not wait for it
goes on, and the page says so. "Go on" tries again.

Four things a real run has taught:

- **A game does not begin empty.** With an empty folder the model planned all of it in its head for ten minutes and wrote nothing. So
  every game begins as the [small one](start) that runs, and is changed step by step.
- **No sums by thinking.** It tried to work out the pictures of a turning beam letter by letter, until its answer was cut off, which OpenCode
  reports as a normal end. Now `px` makes maps from shapes, and an answer that was cut off is asked for small steps.
- **Silence is no failure.** Sound thinking took over three minutes without a sign, so a turn counts as hung after ten.
- **A conversation is finite.** Fireworks takes 120 pictures in one, and an artist who looked at every change had them. Now the shots of
  one run are one picture, and when a conversation is full, somebody new goes on from the files.

Each worker has a git worktree. A finished task takes in what others have finished, is checked **with it**, and only then becomes part of
the game, one task at a time. To look at one moment, a worker writes a script of its own, `play/try_*.keys`, and `pace` tells it of late pictures
before the checks do. What it looks at is on the page at once. Everything is on the disk ([store.py](store.py)), so a game goes on after the studio was closed.

## Why OpenCode, and only for this

OpenCode reads and edits files for the model, keeps sessions, has skills and permissions, and tells tokens and cost as
JSON. It does not lead the team: its own subagents would leave order and end to the model. [worker.py](worker.py) is the only file that knows it.

| | |
|---|---|
| One process for each turn | a turn that hangs is ended with all its children, and goes on in its session |
| A home for each worker | two that begin in one fail with "database is locked"; and yours, with its sessions and settings, is not touched |
| The prompt goes in by stdin | a wish that begins with `--` is no option, and there is no limit of length |
| At most four agents | on the whole computer, those of other programs included |

## What a worker may do

A worker follows what a stranger has typed. So [roles.py](roles.py) forbids everything that is not listed: it reads the project, changes the
files of its task, and has two [tools](tools.py) that check, test, play, measure and draw. There is no shell, no path out of the project, no network, and
no variable of yours but the key. An earlier draft allowed `rivet *` in a shell. A test with forbidden commands got two past the rules, so the shell went. That is also why pictures are [text](skills/rivet-art/SKILL.md) that `px` draws, and not Python scripts: nothing that a model writes
runs on this computer, but for Rivet programs, which run in a machine of their own.

**This is for one person on their own computer.** The server answers `127.0.0.1` only. What it may read and change are rules of OpenCode and no wall, so before strangers use it
over the network, each game needs a container without network but for the model, and there have to be accounts and a limit of cost for each. The place
for the first is `_start` in `worker.py`.

## What it cannot judge

- **Whether a game is fun, and how it sounds.** No check sees that. Play it while it grows.
- **Real consoles.** It runs in emulators only, as [all games of this repository](../docs/guide/machines.md#giving-it-to-others).
- **Slowness anywhere else** than at the end of `play/smoke.keys`.

## Skills

[skills](skills) holds what the workers know: `game-interview`, `game-design` with its templates, `design-review`, `game-plan`, `rivet-code`, `rivet-art`,
`rivet-sound`, `rivet-test` and `game-playtest`. `make-game` is for Claude Code, to run all of this for somebody; copy it to `~/.claude/skills`. The others work
there too. Tests build the examples in them, as a small model copies what it sees.

## Tests

```bash
cargo build -p rivet-cli
python -m unittest discover -s studio/tests -t .
```

They run whole games with workers that make mistakes, and need neither network nor key. `python -m studio check <folder>` runs the checks on any game that has a
`play/smoke.keys`.

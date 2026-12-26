# Plan: a music and instrument editor

Status: phases 1 to 5 are built, the optional sixth is not. Numbers marked *measured* come from
throwaway code, a release build on one Windows PC. Those marked *calculated* do not.
Since then `sound`, `music` and `instrument` have left the `.rv` files for [sound
files](language.md#sound), and instruments have lost their `wave` part: every machine plays the FM one (see
[Your own instruments](language.md#your-own-instruments)), so what this plan says about
waves, their panel and missing parts no longer applies.

## In short

- A tab with a `.snd` file gets a second face, **Sound**, beside **Code**. It shows the
  file's songs, effects and instruments, and edits them with the mouse and keyboard.
- **The text stays the only place anything is stored.** The editor changes just the
  words it must, so comments, bar lines and layout survive, and both faces share one
  undo history.
- **What you hear is the real machine.** Each edit is compiled into a tiny program that
  runs on the PC machine or an emulated console. There is no second synthesizer.
- **All three machines run together**, so switching from Mega Drive to Super Nintendo in
  the middle of a bar only changes which one reaches the speakers.
- The language does not change for it. Five phases, each useful alone; a sixth is optional.

## What it looks like

```text
[Code | Sound]   ▶ ■ ⟳ loop   Bar 5   Hear: (•PC) ( Mega Drive) ( Super Nintendo)   level ▮▮▮▮▯
┌ SONGS ────────┬────────────────────────────────────────────────────────────────────┐
│ TITLE_SONG    │ track 1  flute  vol 12        M S │ piano roll: all four tracks in   │
│ BATTLE_SONG ◀ │ track 2  guitar vol 10        M S │ colour, the chosen one editable; │
│ EFFECTS       │ track 3  bass   vol 15        M S │ bar lines from the `|`; repeats  │
│ HIT  DOOR     │ track 4  (drums) vol 12       M S │ of short tracks drawn faintly    │
│ INSTRUMENTS   ├────────────────────────────────────────────────────────────────────┤
│ mine: PLUCK   │ drum lanes: kick, snare, hat, ...                                    │
│ built in: ... │ chosen track: speed, decay, slide, vibrato                           │
└───────────────┴────────────────────────────────────────────────────────────────────┘
```

**Songs and effects** share the piano roll; an effect has one track. Click to add a
note, drag to move or lengthen it, and select, copy, transpose and repeat ranges. The
computer's keyboard is a piano: it sounds the chosen instrument, and with *step entry*
on it also writes notes. Tracks can have different speeds and lengths and loop
separately, so the roll's axis is **time in frames**, not steps. Emberfall's 16-step
drum track stays 16 steps, drawn again faintly under a 256-step tune.

**Instruments** have a keyboard, the `decay`, `slide`, `vibrato` and `note` settings,
and the two parts side by side:

- **FM:** the eight algorithms as pictures, with the operators that are heard marked,
  from the table the Mega Drive runtime uses (`CARRIERS` in `rivet-m68k/src/tables.rs`);
  for each operator an envelope with draggable corners, and dials for the rest. That
  drawing is a diagram of the settings, without a scale of time.
- **Waves:** a bar per harmonic to draw, up to 16 waves in a row, the sweep and repeat,
  and the envelope. Shapes such as saw, square and organ are starting points. Harmonics
  from 32 up are dimmed, because only the PC plays them.
- **Built-in instruments** are read-only. *Make my own copy* inserts one's text from
  `rivet_compiler::INSTRUMENTS`, under a new name or the same one.

What a note really does over time is on the scope and the level meter, which are drawn
from the machine's output, never from a model of the chip.

## Everything the text can do

The editor is finished when every row works. A test compares this list with the settings
the compiler accepts, so a new setting cannot be forgotten.

| In the text | In the editor |
|---|---|
| `sound`, `music`, `instrument` | new, duplicate, rename (with every use in the project), delete |
| song `speed` | the song's tempo, in frames per step, with beats per minute beside it |
| 1 to 4 `track` blocks | add, remove, reorder |
| `instrument`, or none | a list that can be heard; "none" shows as `lead` |
| `volume` | slider, 0 to 15 |
| track `speed` | "as the song", or its own |
| `decay`, `slide`, `vibrato` | "as the instrument", or its own |
| `C4`, `F#3`, `Bb5` | notes in the roll; the spelling is kept |
| `-`, `.` | the length of a note, and gaps |
| `kick`, or any instrument with a `note` | drum lanes; a track can mix them with pitches |
| `\|` and line breaks | bar lines; *Lay out again* rewrites them, only when asked |
| instrument `note` | "can be named in notes", and a key to pick |
| `fm`, `wave`, or only one | add or remove a part; machines without theirs are marked |
| `noise: true` in either part | a switch, which hides what noise does not have |
| `algorithm`, `feedback`, `operator` and its nine settings | the FM panel |
| `waves`, `sweep`, `repeat`, `cycles`, and the envelope's five settings | the wave panel |
| a value such as `LOUD + 1` | its result, locked, until *Replace with a number* |

Calls to `play` and `play_music` remain code; the list can copy one to paste.

## Keeping the text

`sound_text`, a model without widgets, turns a file into songs and instruments and an
edit into a **splice**: a range and its new text.

- **Never write a declaration anew.** The parser drops comments, so that would lose
  them. A changed volume replaces one number; a changed note replaces one word inside
  the string.
- **The syntax tree lacks two positions**: `Group` and `SoundItem::Sound` know where their
  name is but not where their braces are. Adding a setting or a track needs them, so
  both get a span.
- **Setting names, limits and defaults** are now spread over `sound.rs` and
  `instruments.rs`. They move to one table in `rivet-compiler`, which the compiler and
  the editor both read.
- **Values can be expressions**, such as `LOUD + 1`, and only the compiler can work them
  out. It therefore gives back the number of every setting it checked, with its
  position. The editor shows that number, and the preview programs are written with it
  instead of the expression.
- **Units differ:** spans count bytes, and `Editor::replace` counts characters.
- **Undo:** `Editor::replace` is one undo step and moves the caret. An edit in several
  places is therefore one replacement of the smallest range around them. A drag previews
  all the way and writes once, on release.
- **A file with a mistake** still shows the declarations that parse. One that does not
  is listed with its problem and a link to the code.

## Hearing it

### What was measured

| | PC | Mega Drive | Super Nintendo |
|---|---|---|---|
| All of Emberfall: check and build | 121 ms | 165 ms | 194 ms |
| One song alone: check, build, load | 59 ms, 56 of them to start the machine | 11 ms | 25 ms |
| Frames until its first sound | 2 | 1 | 16 |
| Running one frame of it | 0.4 ms | 1.3 to 1.4 ms | 2.0 ms |
| 96-key instrument: check, build, load | 8 ms | 10 ms | 13 ms |
| Key pressed to first sound, in the machine's own time | 17 ms | 19 ms | 35 ms |

*Measured* with `BATTLE_SONG` and `piano`, 600 frames each. Three conclusions:

1. Building the whole game for each edit is too slow; building one song is fast enough.
2. All three machines together need about 3.8 ms of a 16.7 ms frame, so they can run
   side by side.
3. The Super Nintendo's 16 silent frames cost about 32 ms if they are run ahead,
   unheard.

Not included: the sound queue, which `rivet-machine` keeps at 50 ms, and the device's
own buffer. A key can also wait up to 17 ms for the next frame. How short the queue can
be was *measured* in phase 1, with all three machines playing `BATTLE_SONG` for 12
seconds. This PC's device takes 22 ms of sound at a time, so 20 ms cannot be enough:

| Queue | 10 ms | 20 ms | 25 ms | 30 ms | 40 ms | 50 ms |
|---|---|---|---|---|---|---|
| Samples missing | 930 | 93 | 0 | 0 | 0 | 0 |
| Least left in the queue | 0 | 0 | 3 ms | 8 ms | 18 ms | 28 ms |

The device's 22 ms, the queue, the machine and the wait add up to 89 to 124 ms from key
to ear with the present queue, and 69 to 104 ms with one of 30 ms, *calculated* from
measured parts. Phase 1 kept 50 ms; since phase 2 previews ask for 30 ms, and games keep 50 ms.

From a changed dial until its sound entered the queue took 82 to 84 ms on every machine,
*measured* in phase 2. With a queue of 30 ms that is about 115 ms, and with the 50 ms it
may grow to about 135 ms. The device's own buffer comes on top and was not measured.

Pressing Play in the finished engine was *measured* up to the moment the device takes the
first sound: 99 to 133 ms on the PC, 104 to 113 ms on the Mega Drive and 120 to 126 ms on
the Super Nintendo, four times each. That includes building the song for all three side
by side, about 30 ms. The device's own buffer comes on top; nobody has recorded a speaker.

### The preview programs

They are generated Rivet and use only the public language: a sound file with the
project's `instrument` declarations, with numbers in place of expressions, and the code
that plays one of:

- **The song or effect**, as it is in the editor, with muted tracks silenced.
- **The keyboard:** 96 one-note songs, C1 to B8. The number of the key goes in as **pad
  buttons**, so a key needs no build. It plays one note at a time; chords are not in
  this plan. The seven bits are A, B and C of both pads and Up of the first. *Measured:*
  all 128 numbers arrive on all three machines. Seven buttons of one pad do not work:
  the consoles drop opposite directions held together, and 56 of 128 numbers were wrong.

The program waits for Start, and changes the backdrop once it is ready. The engine sees
that in the picture and starts all three machines on the same frame. *Measured* with the
48 songs and effects of the examples: the first sounds of the three machines are at most
20 ms apart. The Super Nintendo is always last.

### Changing a playing song

1. The machines that are playing go on.
2. The new program is built for all three machines on worker threads.
3. It is run ahead, unheard, to a frame just in the future, and takes over there with a
   short crossfade.

Running ahead from the beginning would be too slow: the end of `TITLE_SONG` is 2,176
frames in, over 4 s on the Super Nintendo, *calculated*. So the generated tracks are
**rotated** to begin shortly before the wanted place: early enough that each note
sounding there has been struck, but at most 2 s. A longer note is silent until its next
strike. Playing from the cursor works the same way. When tracks have different speeds,
the start must be a frame on which all of them begin a step; if none is near, the song
runs from the beginning.

A program that does not compile changes nothing: the last good one plays on, and the
mistake is marked. Starting a preview pauses a running game. The sound device is opened
for each preview: that takes 10 ms, *measured*, and finds the device that is the default
by then.

## Where the machines differ

| Limit | What the editor shows |
|---|---|
| Mega Drive: one noise generator | a mark on steps where two tracks want it |
| Mega Drive: nothing above G#8 | those rows are shaded |
| Super Nintendo: one pitch for all noise | a mark on steps where it matters |
| Super Nintendo: 31 harmonics | the rest are dimmed |
| 64 waves and 255 instruments in a program | a gauge, counted over the whole project |
| an instrument without a part for a machine | a mark on that machine's button |

The last two concern the whole game, and a preview of one song cannot see them. They
come from `rivet_compiler::sounds`, which works out the instruments for all machines in
about 2 ms. The plan was to check the whole game for all three machines instead, which
took 22 to 119 ms each for Emberfall and turned out not to be needed.

**Balance** is the level of a note on each machine, side by side, so that the two parts
can be made equally loud. `rivet-project/tests/instruments.rs` already measures this for
the built-in instruments, and allows 6 dB.

## Where the code goes

| Part | Place |
|---|---|
| Brace positions | `rivet-syntax` |
| The table of settings, the numbers of checked settings, the gauge's counts | `rivet-compiler` |
| A queue length to choose | `rivet-machine`, `audio` |
| `sound_text`, the views and the preview engine | a new crate, `bitstudio-sound` |
| The **Sound** face, its commands, pausing the game | `bitstudio` |

A new crate, because `bitstudio-editors` knows nothing of compilers or machines and need
not. The face belongs to `TextPage`, not to a new kind of `Page`: two tabs for one file
would need two copies of its text. The roll, bars, envelopes and dials are custom nodes,
as in `mapview/surface.rs`. The engine is a thread like `GameSession`: commands go in,
the newest position and levels come out, and nothing queues up.

## Phases

Each ends with the checks of `AGENTS.md`, tests, and pictures of the window from
`tests/ui`.

1. **Listen** (built). The brace positions, the numbers of checked settings, the model
   for reading, the preview engine, and a Sound face with the list, a read-only roll,
   play, stop and the machine buttons. *Done when* every song and effect of the examples
   plays on all three machines, they start within two frames of each other, a preview
   sounds the same as the game's own build, and the delay from key to ear is measured.
2. **Instruments** (built). Splices, the table of settings, both panels, the keyboard, copies of
   built-in ones, a queue of a length to choose. *Done when* changing a dial is heard
   within 150 ms on every machine, and each setting changes only its own words in the
   file.
3. **Songs and effects** (built). Editing the roll, drum lanes, tracks, step entry, playing from
   the cursor, mute and solo. *Done when* a song like `BATTLE_SONG` can be made without
   typing code, and the table above is covered but for renaming and *Lay out again*.
4. **Machines side by side** (built). Marks for limits, the gauge, balance, the scope. *Done
   when* each limit in the table has a test that provokes it.
5. **Finish** (built). Rename across the project, laying bars out again, keyboard use
   throughout, `language.md` and `architecture.md`, a small tune in the starter
   template. A new name is only accepted if the compiled program stays the same, so the
   project must have no mistakes when something is renamed.
6. **Optional.** MIDI keyboards; MIDI file import; *make waves from FM*, which measures
   the harmonics of the Mega Drive's sound and writes `waves` from them; recording to
   WAV.

Tests that matter most:

- **Round trip:** every edit to every declaration of the examples and the prelude
  changes only its own range, and undo restores the file byte for byte, with CRLF,
  comments and letters outside ASCII.
- **Sound:** the preview of a rotated song equals the unrotated one from that place on,
  within a small error.
- **Coverage:** the settings the compiler accepts are the ones the editor has.

## Risks

- **Clicks when programs change places.** The crossfade should hide them. If not, the
  change waits for the next step.
- **A 30 ms queue may run dry** on slow computers or with devices that take more sound
  at a time. It then grows back towards 50 ms.
- **The PC machine takes 56 ms to start** with the three instruments and three drums of
  `BATTLE_SONG`, against 5 ms with one instrument. Most of that is probably rendering
  waves (`rivet-pc/src/audio/table.rs`). Building in the background hides it; keeping
  the waves of unchanged instruments should remove it.
- **Debug builds** were not measured, and may be too slow for three machines at once.
  The engine then runs only the one heard.

## Decisions

- **A piano roll and no tracker.** The code is already a compact step list; a second one
  would add little.
- **No file format of its own**, and no hidden data in comments.
- **No new language features.** Patterns, volume per note and more than four tracks
  would be useful, but each is a change to the language first, and the editor should
  follow it.

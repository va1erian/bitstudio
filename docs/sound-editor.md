# The sound editor

Songs, effects and instruments are written in [sound files](language.md#sound), which end
in `.snd`. A sound file has two faces: **Code** and **Sound** (<kbd>F6</kbd> changes
between them). They are the same document. What you change on the Sound face is written
into the text, and <kbd>Ctrl</kbd>+<kbd>Z</kbd> takes it back.

A new Starter project has `src/sound.snd`. To make another, choose **File > New file**
and give it a name that ends in `.snd`.

## Change an instrument

Instruments with a padlock come with the language and are **locked**. You can play them
and look at them, but their numbers and pictures do not change. To change one:

1. Choose it in the list, for example `flute`.
2. Press **Make my own copy**. The copy, `FLUTE`, is added to your file and shown.
3. Change it, and play the piano to hear it.
4. Your songs still use `flute`. In a song, click the name of the track, click it once
   more for the list of instruments, and choose `FLUTE`.

The gear above the list makes a new instrument instead.

![An instrument of your own](images/sound-editor.png)

### Numbers

Drag a number **up or down**, or click it and:

| Key | |
|---|---|
| digits, then <kbd>Enter</kbd> | gives it that number |
| <kbd>Up</kbd>, <kbd>Down</kbd> | one more or less |
| <kbd>Page Up</kbd>, <kbd>Page Down</kbd> | a bigger step |
| <kbd>Home</kbd>, <kbd>End</kbd> | the least and the most |
| <kbd>Left</kbd>, <kbd>Right</kbd> | the number beside it |
| <kbd>Delete</kbd> | leaves it out of the text, so it has its default |

The bar below a number is where it is between its least and its most. It is coloured if
the number is written in your text, and grey if it is the default. `on` and `off` change
with a click. A number followed by `= LOUD + 1` is worked out by your code; double-click
it to replace that with the number.

### How its notes are played

| | |
|---|---|
| `note` | lets songs name the instrument itself, as they do with drums, and is the pitch it then has |
| `decay` | how quickly every note gets quieter |
| `slide` | bends every note up, or down if it is below 0 |
| `vibrato` | how much the pitch swings |

### Its sound

Every machine plays the same sound: it is made for the **Mega Drive**'s FM chip, which
the PC imitates and the **Super Nintendo** plays recordings of. Four operators each make
a plain wave. A **coloured** one is heard. A **grey** one is not heard itself: it bends
the one it is joined to, which makes that brighter or rougher.

- **The eight pictures** are the `algorithm`: how the operators are joined, with the
  signal running downwards. Click one to use it. The first, a chain, gives the harshest
  sounds; the last, four in a row that are all heard, is like an organ.
- **`feedback`** lets operator 1 bend itself: more is buzzier.
- **The four envelopes** are how strong each operator is while a note lasts. Click one to
  see its numbers below. Drag its corners:

| Corner | Sideways | Up and down |
|---|---|---|
| first | `attack`: how fast it starts | |
| second | `decay`: how fast it falls | `sustain`: how far it falls |
| third | | `fade`: how much it goes on falling while the note is held |
| last | `release`: how fast it ends once the note is let go | |

- **`level`** is how much *quieter* the operator is, so 0 is the loudest. On a coloured
  one it is the volume; on a grey one, a lower number gives a brighter sound.
- **`multiple`** is its pitch, times that of the note. Whole multiples of each other sound
  like a tune, others like a bell.
- **`detune`** puts it slightly out of tune, for a fuller sound.
- **`scaling`** makes high notes develop faster, as on a piano.

- **`noise`** makes a hiss instead, for drums, and leaves only the settings above.

An instrument that is a [recording](language.md#recorded-instruments) shows `release`
here. Its file and its note are written on the Code face.

[The language](language.md#your-own-instruments) has the limits of every number.

## Hear it

- **PC**, **Mega Drive** and **Super Nintendo** choose the machine you hear; in a 3D project, **PC**,
  **PlayStation** and **Nintendo 64**.
- Play the piano with the mouse, or click it and use the computer's keyboard:
  <kbd>Z</kbd> to <kbd>M</kbd> for one octave and <kbd>Q</kbd> to <kbd>P</kbd> for the
  ones above, with the black keys in the row over each. <kbd>Page Up</kbd> and
  <kbd>Page Down</kbd> change the octave.
- <kbd>F8</kbd> plays what is chosen, or stops it.
- Below the list are the sound as it is played, how loud it is on each machine, and how
  much of the room for recordings, which the Super Nintendo needs, and instruments the
  project uses.

## Songs and effects

Above the notes are the tracks. Click one to edit it; **M** silences it and **S** silences
the others. The first `speed` is that of the song: the frames each step lasts, so a lower
one is faster. An effect also has its `priority`: when both voices for effects are taken,
it replaces only one that is not above it.

A song has up to four tracks, or eight in a 3D project. There a track also has a `layer`, by which
a game can [silence and bring back](language.md#sounds-in-space) a part of the song.

| In the notes | |
|---|---|
| click an empty place | adds a note; keep the button down and pull to make it longer |
| drag a note | moves it |
| drag its right end | makes it longer or shorter |
| right-click a note | takes it out |
| <kbd>Shift</kbd> and drag | selects steps |
| wheel, with <kbd>Shift</kbd>, with <kbd>Ctrl</kbd> | scrolls up and down, sideways, and zooms |
| <kbd>Up</kbd>, <kbd>Down</kbd> | a semitone; with <kbd>Shift</kbd>, an octave |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> | repeats what is selected |
| <kbd>Space</kbd> | plays from the cursor |

With the pencil on, the piano and the computer's keys write notes at the cursor.

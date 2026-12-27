# Sound and music

Sound is written as notes, which each machine plays with its own sound chip. An instrument
can also be a [recording](#recordings).

The notes are not code. They go in **sound files**, which end in `.snd` and lie in `src`
beside the `.rv` files; a new Starter project has `src/sound.snd`. A sound file holds only
`sound`, `music` and `instrument`, and comments. The code plays what it declares by name.

## An effect

In a sound file:

```snd
sound JUMP { instrument: lead, volume: 9, speed: 2, slide: 12, notes: "C5 G5" }
sound CRASH { instrument: noise, volume: 12, speed: 6, decay: 2, notes: "C4 G3" }
```

In a `.rv` file:

```rust
on start { front.text(2, 2, "PRESS A OR B"); }

system try_them {
    if pad.pressed.a { play(JUMP); }
    if pad.pressed.b { play(CRASH); }
}
```

`slide` bends the notes and `decay` lets them die away. Most effects are made of these two
and one or two notes: up is good news, down is bad news, `noise` is a crash.

## A song

In the sound file:

```snd
music THEME {
    speed: 8,
    track { instrument: lead, volume: 9, notes: "C5 - E5 G5 | A4 - C5 E5" }
    track { instrument: bass, volume: 12, notes: "C2 . C2 . | A1 . A1 ." }
    track { volume: 8, notes: "kick . hat . | snare . hat ." }
}
```

In the code:

```rust
on start { play_music(THEME); }
```

A word is a step: a note, `-` to hold it, `.` to let go. The `|` is only for the eye. A
song has up to four tracks, which each loop on their own, so a short drum track goes round
under a long tune.

There are six voices in all. A song of four tracks leaves two for effects.

## Hear it and draw it

Open a sound file and press **F6**. Its **Sound** face shows what is in it as notes on a
grid:

- Click to add notes and drag to change them. The keyboard below plays, and so do the
  keys of your computer.
- **Play** or F8 starts and stops. Choose a machine above to hear the song on it: the
  three sound chips are not alike, and a bass that is right on one can be thin on another.
- F6 again shows the text, which has changed with it.

## Instruments

Many come with the language, from `piano` and `strings` to `growl`; the list is in
[the language](../language.md#sound). Your own are written for the Mega Drive's FM chip,
and every machine plays them. To begin with one that is nearly right, copy it on the Sound face and turn the dials.

## Recordings

An instrument can play a WAV file of the project:

```text
instrument CHOIR { sample { file: "samples/choir.wav", root: "A3", release: 5 } }
instrument SNARE { note: "D2", sample { file: "samples/snare.wav", root: "D2" } }
```

Notes then play it faster or slower; `root` is the note at which it sounds as it was
recorded. The compiler makes a version for each machine that fits.

In BitStudio, a double click on a WAV file shows its shape, its rate and length, its root
and where it repeats. **Play** or the space bar plays it once, and a click in the picture
plays from there. You see and hear it as a game gets it: in one channel, and without what
follows the part that repeats.

SoundFonts (`.sf2`) are full of good ones. First list what a font has, then take a note:

```text
rivet sample piano.sf2
rivet sample piano.sf2 --preset 0:0 --note C4 --out samples/piano.wav
```

The second also prints the `instrument` to put in the sound file. `--seconds` limits how
long it is, `--held` makes it go on while the note is held, and `--once` lets it end. For
a drum kit, whose bank is 128, `--note` says which drum: 36 is a bass drum, 38 a snare.
Look at the licence of a font before you share a game with its sounds.

A Mega Drive plays only two recordings at a time: one that has notes, and one drum. A drum
is a recording that the whole program strikes at one note only, that does not go on while
it is held, and that is over within three seconds. Of each kind, the newest wins. So put
recorded drums in one track, let one more track have a recording, and leave the rest to
other instruments. [Sampler](../../examples/sampler) does it that way. Two effects of
recordings still take each other's place there, as they share a voice.

Give an instrument both an `fm` part and a `sample` to have it recorded elsewhere without
taking one of these two places: only the Mega Drive then plays the `fm`. The games in
[examples](../../examples) have their instruments in `src/instruments.snd`: each song has
its main tune from a recording alone, recorded drums, and FM for the rest on a Mega Drive.

The two are added up. What is too loud together is cut off, which you hear as a rough edge:
with both at `volume: 15` that can happen, and a few steps less for the held one avoid it.

## Which effect wins, and how loud

Two effects can sound at once. A third takes the place of one of them, unless that one
matters more: give what the player must hear a higher `priority` (0 to 3, 1 if you say
nothing), and what comes all the time a low one.

```snd
sound FANFARE { instrument: brass, speed: 8, priority: 2, notes: "C5 E5 G5 C6 - -" }
sound TICK { instrument: bell, speed: 2, priority: 0, notes: "C6" }
```

A game can offer its player a volume for the music and one for the effects, from 0 to 15,
at which each is as its sound file says:

```rust
system volume {
    if pad.pressed.up { set_music_volume(15); set_effect_volume(15); }
    if pad.pressed.down { set_music_volume(8); }
}
```

## Good habits

- Give each kind of event its own sound, and short ones for what happens often.
- Keep `volume` of the music below that of the effects.
- Play sounds from [event handlers](events-and-scripts.md#events), all in one file. Then
  the mix is in one place.

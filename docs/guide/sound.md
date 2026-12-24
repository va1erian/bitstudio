# Sound and music

Sound is written as notes. There are no recordings: each machine plays the notes with its
own sound chip.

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

## Good habits

- Give each kind of event its own sound, and short ones for what happens often.
- Keep `volume` of the music below that of the effects.
- Play sounds from [event handlers](events-and-scripts.md#events), all in one file. Then
  the mix is in one place.

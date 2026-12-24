# Sound and music

Sound is written in the program, as notes. There are no recordings: each machine plays
the notes with its own sound chip.

## An effect

```rust
sound JUMP { instrument: lead, volume: 9, speed: 2, slide: 12, notes: "C5 G5" }
sound CRASH { instrument: noise, volume: 12, speed: 6, decay: 2, notes: "C4 G3" }

on start { front.text(2, 2, "PRESS A OR B"); }

system try_them {
    if pad.pressed.a { play(JUMP); }
    if pad.pressed.b { play(CRASH); }
}
```

`slide` bends the notes and `decay` lets them die away. Most effects are made of these two
and one or two notes: up is good news, down is bad news, `noise` is a crash.

## A song

```rust
music THEME {
    speed: 8,
    track { instrument: lead, volume: 9, notes: "C5 - E5 G5 | A4 - C5 E5" }
    track { instrument: bass, volume: 12, notes: "C2 . C2 . | A1 . A1 ." }
    track { volume: 8, notes: "kick . hat . | snare . hat ." }
}

on start { play_music(THEME); }
```

A word is a step: a note, `-` to hold it, `.` to let go. The `|` is only for the eye. A
song has up to four tracks, which each loop on their own, so a short drum track goes round
under a long tune.

There are six voices in all. A song of four tracks leaves two for effects.

## Hear it and draw it

Press **F6** in a file with sounds in it. Its **Sound** face shows them as notes on a grid:

- Click to add notes and drag to change them. The keyboard below plays, and so do the
  keys of your computer.
- **Play** or F8 starts and stops. Choose a machine above to hear the song on it: the
  three sound chips are not alike, and a bass that is right on one can be thin on another.
- F6 again shows the text, which has changed with it.

## Instruments

Many come with the language, from `piano` and `strings` to `growl`; the list is in
[the language](../language.md#sound). Your own have a part for each kind of sound chip.
To begin with one that is nearly right, copy it on the Sound face and turn the dials.

## Good habits

- Give each kind of event its own sound, and short ones for what happens often.
- Keep `volume` of the music below that of the effects.
- Play sounds from [event handlers](events-and-scripts.md#events), all in one file. Then
  the mix is in one place.

---
name: rivet-sound
description: How to write songs and sound effects for a Rivet game in .snd files, so that they are pleasant and carry the game on all machines. Load it before touching a .snd file.
---
# Sound

Read `reference/guide/sound.md`, and "Sound" in `reference/language.md` for all settings and instruments.
`reference/examples/bricks/src/sound.snd` holds two songs that work. A `.snd` file has only `sound`, `music` and `instrument`.

```snd program
sound JUMP { instrument: lead, volume: 10, speed: 2, slide: 12, notes: "C5 G5" }
sound HURT { instrument: noise, volume: 12, speed: 5, decay: 2, priority: 2, notes: "C4 G3" }

music WALK {
    speed: 8,
    track { instrument: harp, volume: 11, notes: "A4 . C5 . E5 . C5 . | F4 . A4 . C5 . A4 ." }
    track { instrument: bass, volume: 13, notes: "A2 - - . A2 . E2 . | F2 - - . F2 . C2 ." }
    track { volume: 9, notes: "kick . hat . snare . hat . | kick . hat kick snare . hat ." }
}
```

- **Keep every name that is there**, as the code plays them by name. New names nobody plays.
- Six voices in all. Songs have at most three tracks in play, four on the title, so that effects are heard.
- A song has a key and four or more bars of chords, such as Am F C G. The bass strikes their roots, the tune steps through their notes
  and rests at the end of a phrase. Eight bars at least, better sixteen, with a second half that differs. All tracks have the same length
  or a whole part of it.
- `speed` is frames a step: 6 is lively, 8 walks, 11 is calm.
- Effects are over within half a second. Up is good, down is bad, `noise` hits. What comes often is quiet and short, `priority: 0`; what one must hear has 2.
- Music at volume 9 to 12, effects 11 to 14. Nothing at 15 together with something else.
- The tool `rivet` with command `check` finds wrong notes. Nobody here can hear, so be careful: count the steps of every bar.

; The sound processor's program, with voice.s: it plays songs and effects by its own clock, and
; the console only says which. Assembled by spc/asm.rs; spc/mod.rs places the
; tables, spc/score.rs the tracks. The notes come out as from the library's
; sound.rv, which other machines use, and spc/tests.rs compares the two.
;
; Registers: fullsnes, "SNES APU Memory and I/O Map", and jgenesis
; snes-core/src/apu.rs. DSP voice n is voice n. KOF is never written: it ends
; every note in 8 ms, so a note let go falls by its GAIN register instead.

TIMER     = $F1         ; timers on, and clears ports
DSP_AT    = $F2         ; a register of the DSP
DSP       = $F3         ; and its value
PORT_TURN = $F4         ; the console counts its commands here; echoed when read
PORT_KIND = $F5
PORT_WHAT = $F6         ; a word
TIMER_2   = $FC
COUNTER_2 = $FF         ; 4 bits, cleared when read

; Timer 2 counts twice per sample. Consoles make about 32040 samples a second
; (jgenesis, `OUTPUT_FREQUENCY`), so that this gives 64080 / 82 / 13 = 60.11 ticks,
; and there are 60.10 pictures. The counter holds 20 ms, and a tick takes 5 at most.
PERIOD    = 82
PERIODS   = 13

; A track: style (5 bytes), volume in quarters with the priority in the two highest
; bits, speed, steps. A style:
S_DECAY   = 1           ; after the instrument
S_SLIDE   = 2
S_VIBRATO = 4
T_VOLUME  = 5
T_SPEED   = 6
TRACK_HEAD = 7
; A step: from 0 on one or more of silence, from HOLD on as many that hold the note, from
; LOWEST_NOTE on a MIDI note, or from $80 on a style with its note
STEPS_END = $FF
; A style that is struck by name
HIT_NOTE  = 5
HIT_SIZE  = 6

; A zone of an instrument: what plays its notes up to one.
Z_ADSR1   = 0
Z_ADSR2   = 1
Z_GAIN    = 2           ; for a note let go
Z_SAMPLE  = 3
Z_OFFSET  = 4           ; what to add to a pitch for the table of pitches
Z_HIGHEST = 6           ; its last pitch
Z_NOISE   = 8           ; 16 for noise, else 0: which volumes it takes
ZONE_SIZE = 9

SWING_AT  = 16          ; ticks before a note swings

PTR       = $00         ; words
ZONE      = $02
STYLE     = $04
WHAT      = $06
PITCH     = $08
AMOUNT    = $0A
SONG      = $0C
TURN      = $0E         ; the last command
CLOCK     = $0F         ; periods since the last tick
LAST_EFFECT = $10       ; its voice
KEYS      = $11         ; the voices struck in this tick
NOISE     = $12         ; those that play noise
STEP      = $13
COUNT     = $15
OWN       = $16         ; the rank of the effect that wants a voice
; For each of the six voices
TRACK_L   = $20
TRACK_H   = $26         ; 0 when it is idle
STEP_L    = $2C         ; the next step
STEP_H    = $32
WAIT      = $38
AGE       = $3E
MOVES     = $44         ; nonzero: the note does more than its instrument does
LEVEL     = $4A         ; the volume in quarters, 0 to 60
PITCH_L   = $50         ; in sixteenths of a semitone
PITCH_H   = $56
STYLE_L   = $5C
STYLE_H   = $62
ZONE_L    = $68
ZONE_H    = $6E
SOUNDS    = $74         ; nonzero until the note is let go
MORE      = $7A         ; steps that go on like this one
QUIET     = $80         ; steps of volume that the game has turned the voice down

start:
    mov x,#$EF
    mov sp,x
    mov TIMER,#$30      ; clear the input ports, and the IPL ROM is out
    mov x,#0
    mov a,#0
clear:
    mov (x)+,a
    cmp x,#$F0
    bne clear
    mov LAST_EFFECT,#4
    mov y,#0
set_up:
    mov a,!dsp_init+y
    mov DSP_AT,a
    inc y
    mov a,!dsp_init+y
    mov DSP,a
    inc y
    cmp y,#DSP_INIT_LEN
    bne set_up
    mov TIMER_2,#PERIOD
    mov TIMER,#$04
    mov PORT_TURN,#0
    mov PORT_KIND,#$5A  ; ready
loop:
    mov a,PORT_TURN
    cmp a,PORT_TURN     ; a port read while it changes can be neither value
    bne loop
    cmp a,TURN
    beq no_command
    call !command
no_command:
    mov a,COUNTER_2
    clrc
    adc a,CLOCK
    mov CLOCK,a
    cmp a,#PERIODS
    bcc loop
    setc
    sbc a,#PERIODS
    mov CLOCK,a
    call !tick
    bra loop

; ---- Commands ----

command:
    mov TURN,a
    mov x,PORT_KIND
    movw ya,PORT_WHAT
    movw WHAT,ya
    mov a,TURN
    mov PORT_TURN,a     ; the console may write the next
    cmp x,#KIND_SONG
    beq start_song
    cmp x,#KIND_VOLUME
    beq set_volume
    ; An effect takes a voice that is free, or else the one of the lowest priority; of
    ; two alike, the one that the last one did not. It is dropped if all there is holds
    ; an effect above it, as `__play` of sound.rv does.
    mov a,#1            ; the rank of effect 0, which is none
    mov y,WHAT+1
    beq own_known
    mov y,#T_VOLUME
    mov a,[WHAT]+y
    and a,#$C0
    inc a
own_known:
    mov OWN,a
    mov x,LAST_EFFECT
    call !rank
    mov COUNT,a
    mov a,x
    eor a,#1
    mov x,a
    call !rank
    cmp a,COUNT
    bcc chosen
    beq chosen
    mov x,LAST_EFFECT
    mov a,COUNT
chosen:
    cmp a,OWN
    bcc effect_voice
    beq effect_voice
    ret
effect_voice:
    mov LAST_EFFECT,x

; Voice X plays the track at WHAT from the next tick on, or nothing if that is 0.
start_voice:
    mov a,WHAT
    mov TRACK_L+x,a
    mov a,WHAT+1
    mov TRACK_H+x,a
    call !rewind
    mov a,#0
    mov WAIT+x,a
    mov MORE+x,a
    jmp !release

; The low byte of WHAT is the steps, the high one the first voice: 0 or 4.
set_volume:
    mov x,WHAT+1
turn_down:
    mov a,WHAT
    mov QUIET+x,a
    mov a,SOUNDS+x
    beq turned
    call !loudness      ; what sounds goes on, neither struck nor moved
turned:
    inc x
    cmp x,#4
    beq started
    cmp x,#6
    bne turn_down
    ret

; A = what voice X holds: 0 when it is free, else 1 and the priority of its effect.
rank:
    mov a,TRACK_H+x
    beq ranked
    mov PTR+1,a
    mov a,TRACK_L+x
    mov PTR,a
    mov y,#T_VOLUME
    mov a,[PTR]+y
    and a,#$C0
    inc a
ranked:
    ret

; A song: the number of its tracks, and where they are.
start_song:
    mov x,#3
silence_song:
    mov a,#0
    mov TRACK_H+x,a
    call !release
    dec x
    bpl silence_song
    movw ya,WHAT
    movw SONG,ya
    mov a,SONG+1
    beq started
    mov x,#0
    mov y,#0
    mov a,[SONG]+y
    mov COUNT,a
next_track:
    inc y
    mov a,[SONG]+y
    mov WHAT,a
    inc y
    mov a,[SONG]+y
    mov WHAT+1,a
    push y
    call !start_voice
    pop y
    inc x
    dbnz COUNT,next_track
started:
    ret

; ---- Tracks ----

; Moves all voices on by a sixtieth of a second. X = the voice, everywhere below.
tick:
    mov KEYS,#0
    mov x,#0
each_voice:
    mov a,TRACK_H+x
    beq voice_done
    mov a,WAIT+x
    beq step_due
    dec WAIT+x
    mov a,MOVES+x
    beq voice_done
    call !move
    bra voice_done
step_due:
    call !next_step
voice_done:
    inc x
    cmp x,#6
    bne each_voice
    mov a,KEYS
    beq started
    mov DSP_AT,#$3D     ; NON
    mov DSP,NOISE
    mov DSP_AT,#$4C     ; KON
    mov DSP,a
    ret

rewind:
    mov a,TRACK_L+x
    clrc
    adc a,#TRACK_HEAD
    mov STEP_L+x,a
    mov a,TRACK_H+x
    adc a,#0
    mov STEP_H+x,a
    ret

next_step:
    mov a,TRACK_L+x
    mov STYLE,a
    mov a,TRACK_H+x
    mov STYLE+1,a
    mov y,#T_SPEED
    mov a,[STYLE]+y
    dec a
    mov WAIT+x,a
    mov a,MORE+x
    beq read_step
    dec MORE+x
held:
    mov a,MOVES+x       ; held, it goes on as in any other tick
    beq nothing
    jmp !move
read_step:
    mov a,STEP_L+x
    mov PTR,a
    mov a,STEP_H+x
    mov PTR+1,a
    mov y,#0
    mov a,[PTR]+y
    cmp a,#STEPS_END
    bne has_step
    cmp x,#4            ; effects end, songs begin again
    bcs track_ends
    call !rewind
    bra read_step
track_ends:
    mov a,#0
    mov TRACK_H+x,a
    bra release
has_step:
    inc STEP_L+x
    bne same_page
    inc STEP_H+x
same_page:
    cmp a,#LOWEST_NOTE
    bcs strike
    mov MORE+x,a
    cmp a,#HOLD
    bcc release
    sbc a,#HOLD         ; the carry is set
    mov MORE+x,a
    bra held

; Lets the note go, if there is one.
release:
    mov a,#0
    mov MOVES+x,a
    mov a,SOUNDS+x
    beq nothing
    mov a,#0
    mov SOUNDS+x,a
    mov y,#5            ; ADSR off: GAIN takes over
    jmp !write
nothing:
    ret

strike:
    mov STEP,a
    mov y,#T_VOLUME
    mov a,[STYLE]+y
    and a,#$3F          ; without the priority
    beq release         ; one that is not heard
    mov LEVEL+x,a
    mov a,#0
    mov AGE+x,a
    mov a,STEP
    bpl note_known
    and a,#$7F          ; an instrument with a style and a note of its own
    mov y,#HIT_SIZE
    mul ya
    clrc
    adc a,#<hits
    mov STYLE,a
    mov a,y
    adc a,#>hits
    mov STYLE+1,a
    mov y,#HIT_NOTE
    mov a,[STYLE]+y
note_known:
    mov y,#16
    mul ya
    mov PITCH_L+x,a
    mov a,y
    mov PITCH_H+x,a
    mov a,STYLE
    mov STYLE_L+x,a
    mov a,STYLE+1
    mov STYLE_H+x,a
    mov y,#S_DECAY
    mov a,[STYLE]+y
    inc y
    or a,[STYLE]+y      ; the slide is a word
    inc y
    or a,[STYLE]+y
    inc y
    or a,[STYLE]+y
    mov MOVES+x,a

    ; The zone of the pitch, where the note stays however far it slides.
    mov y,#0
    mov a,[STYLE]+y
    mov y,a
    mov a,!zones_low+y
    mov ZONE,a
    mov a,!zones_high+y
    mov ZONE+1,a
try_zone:
    mov y,#Z_HIGHEST+1
    mov a,[ZONE]+y
    cmp a,PITCH_H+x
    bcc higher_zone
    bne found_zone
    dec y
    mov a,[ZONE]+y
    cmp a,PITCH_L+x
    bcs found_zone
higher_zone:
    mov a,ZONE
    clrc
    adc a,#ZONE_SIZE
    mov ZONE,a
    bcc try_zone
    inc ZONE+1
    bra try_zone
found_zone:
    mov a,ZONE
    mov ZONE_L+x,a
    mov a,ZONE+1
    mov ZONE_H+x,a
    mov y,#Z_SAMPLE
    mov a,[ZONE]+y
    mov y,#4            ; SRCN
    call !write
    mov y,#Z_ADSR1
    mov a,[ZONE]+y
    mov y,#5            ; ADSR1
    call !write
    mov y,#Z_ADSR2
    mov a,[ZONE]+y
    mov y,#6            ; ADSR2
    call !write
    mov y,#Z_GAIN
    mov a,[ZONE]+y
    mov y,#7            ; GAIN
    call !write
    mov a,!bits+x
    mov SOUNDS+x,a
    or a,KEYS
    mov KEYS,a
    mov a,!bits+x
    or a,NOISE
    mov NOISE,a
    mov y,#Z_NOISE
    mov a,[ZONE]+y
    bne tell
    mov a,!bits+x
    eor a,NOISE
    mov NOISE,a
    bra tell

; One tick of a note that fades, slides or swings.
move:
    mov a,STYLE_L+x
    mov STYLE,a
    mov a,STYLE_H+x
    mov STYLE+1,a
    mov y,#S_DECAY
    mov a,LEVEL+x
    setc
    sbc a,[STYLE]+y
    bcs still_loud
    mov a,#0
still_loud:
    mov LEVEL+x,a
    inc y
    mov a,PITCH_L+x
    clrc
    adc a,[STYLE]+y
    mov PITCH_L+x,a
    inc y
    mov a,PITCH_H+x
    adc a,[STYLE]+y
    mov PITCH_H+x,a
    ; Falls through to `tell` in voice.s.

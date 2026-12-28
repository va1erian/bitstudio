; The sound chip (psx-spx soundprocessingunitspu.md). It plays recordings, one for each
; voice of HalOp::Voice; `sound/mod.rs` has made them and the tables here. All its registers
; are written 16 bits at a time: it misses some that are written as 32.

VOICES = $1C00          ; 16 bytes for each voice
LEFT = $1C00
RIGHT = $1C02
PITCH = $1C04
FIRST = $1C06           ; where its recording begins, in eights of bytes
ENVELOPE = $1C08
ALL_LEFT = $1D80
ALL_RIGHT = $1D82
ECHO_LEFT = $1D84
ECHO_RIGHT = $1D86
STRIKE = $1D88          ; a bit for each voice, and 24 of them
LET_GO = $1D8C
BENT = $1D90            ; by other voices, as noise, and with an echo
NOISES = $1D94
ECHOES = $1D98
SEND_TO = $1DA6
SOUND_CTRL = $1DAA
SOUND_BUS = $1DAC
SOUND_STAT = $1DAE
DISC_LEFT = $1DB0
DISC_RIGHT = $1DB2
SOUND_ON = $C000        ; in SOUND_CTRL
SOUND_SEND = $C020      ; the same, and it takes what channel 4 brings
SEND_FROM = $10C0       ; channel 4
SEND_COUNT = $10C4
SEND_RUN = $10C8
PACKET_WORDS = 16

; What is known of a voice, 16 bytes: the entry of `zones` that it plays, or 0 without a note;
; its volume as the chip has it, but for the sides; and how loud it is on each, up to 256.
ZONE = 0
GAIN = 4
SIDES = 8
VOICE_SHIFT = 4

; Of an entry of `zones`.
HIGHEST = 0
OFFSET = 2
START = 4
ADSR = 6
QUICKEST = 10
QUIETER = 12

UNISON = 1535           ; the last pitch of the octave that `pitches` is for
OCTAVE = 192
TOP_OCTAVE = 7

section data
heard:  dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
        dw 0, 0, 256, 256
section bss
struck: ds 4            ; the voices that begin a note at the end of a tick, a bit each
ended:  ds 4            ; and those that let go of one
section text

; Makes the chip silent and gives it its recordings. No variable is known here yet.
load_recordings:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t0, IO
    sh      zero, ALL_LEFT(t0)
    sh      zero, ALL_RIGHT(t0)
    sh      zero, ECHO_LEFT(t0)
    sh      zero, ECHO_RIGHT(t0)
    sh      zero, DISC_LEFT(t0)
    sh      zero, DISC_RIGHT(t0)
    li      t1, 4                   ; the memory that every console has
    sh      t1, SOUND_BUS(t0)
    li      a0, SOUND_ON
    jal     set_sound
    li      t1, $FFFF
    sh      t1, LET_GO(t0)
    sh      t1, LET_GO+2(t0)
    sh      zero, BENT(t0)
    sh      zero, BENT+2(t0)
    sh      zero, NOISES(t0)
    sh      zero, NOISES+2(t0)
    sh      zero, ECHOES(t0)
    sh      zero, ECHOES+2(t0)
    move    t2, t0
    li      t1, 24
.voice:
    sh      zero, LEFT(t2)
    sh      zero, RIGHT(t2)
    sh      zero, PITCH(t2)
    addiu   t2, t2, 16
    addiu   t1, t1, -1
    bnez    t1, .voice

    li      t1, RECORDINGS
    sh      t1, SEND_TO(t0)
    li      a0, SOUND_SEND
    jal     set_sound
    la      t1, recordings
    la      t2, recordings_end
    sw      t1, SEND_FROM(t0)
    subu    t2, t2, t1
    srl     t2, t2, 6               ; packets of 64 bytes
    sll     t2, t2, 16
    ori     t2, t2, PACKET_WORDS
    sw      t2, SEND_COUNT(t0)
    li      t1, $01000201           ; out of the memory, whenever the chip asks
    sw      t1, SEND_RUN(t0)
    lui     t2, RUNNING
.sent:
    lw      t1, SEND_RUN(t0)
    and     t1, t1, t2
    bnez    t1, .sent
.taken:
    lhu     t1, SOUND_STAT(t0)
    andi    t1, t1, $400
    bnez    t1, .taken
    li      a0, SOUND_ON
    jal     set_sound
    li      t1, $3FFF
    sh      t1, ALL_LEFT(t0)
    sh      t1, ALL_RIGHT(t0)
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Writes a0 to SOUND_CTRL and waits until it holds. t0 is IO. Changes t1 and t2.
set_sound:
    sh      a0, SOUND_CTRL(t0)
    andi    t2, a0, $3F
.wait:
    lhu     t1, SOUND_STAT(t0)
    andi    t1, t1, $3F
    bne     t1, t2, .wait
    jr      ra

; HalOp::Voice: a0 is the voice, a1 the instrument, a2 the pitch and a3 the volume, with
; how much quieter it is in its upper half.
hal_voice:
    sll     t0, a0, VOICE_SHIFT
    la      t1, heard
    addu    t1, t1, t0              ; what is known of it
    li      t2, IO
    addu    t2, t2, t0              ; its registers
    li      t0, 1
    sllv    t0, t0, a0              ; its bit
    lw      t3, ZONE(t1)
    andi    t4, a3, 15
    bnez    t4, .sounds
    beqz    t3, .done
    sw      zero, ZONE(t1)
    lw      t5, ended
    or      t5, t5, t0
    sw      t5, ended
.done:
    jr      ra
.sounds:
    bnez    t3, .held
    la      t3, instruments         ; it begins a note
    sll     a1, a1, 2
    addu    t3, t3, a1
    lw      t3, 0(t3)
.zone:
    lhu     t5, HIGHEST(t3)
    sltu    t5, t5, a2
    beqz    t5, .found
    addiu   t3, t3, 16
    j       .zone
.found:
    sw      t3, ZONE(t1)
    lhu     t5, START(t3)
    lhu     t6, ADSR(t3)
    lhu     t7, ADSR+2(t3)
    sh      t5, FIRST(t2)
    sh      t6, ENVELOPE(t2)
    sh      t7, ENVELOPE+2(t2)
    lw      t5, struck
    lw      t6, ended
    or      t5, t5, t0
    or      t6, t6, t0
    xor     t6, t6, t0
    sw      t5, struck
    sw      t6, ended
.held:
    srl     t5, a3, 4
    lhu     t6, QUIETER(t3)
    subu    t4, t4, t5
    subu    t4, t4, t6
    bgtz    t4, .heard
    li      t4, 0
.heard:
    sll     t4, t4, 1
    la      t5, loudness
    addu    t5, t5, t4
    lhu     t4, 0(t5)
    sw      t4, GAIN(t1)

    lh      t5, OFFSET(t3)
    addu    a2, a2, t5
    bgez    a2, .high
    li      a2, 0
.high:
    li      t5, UNISON
    slt     t6, t5, a2
    beqz    t6, .low
    move    a2, t5
.low:
    li      t5, OCTAVE
    divu    a2, t5
    mfhi    t6
    mflo    t7
    sll     t6, t6, 1
    la      t5, pitches
    addu    t5, t5, t6
    lhu     t5, 0(t5)
    li      t6, TOP_OCTAVE
    subu    t6, t6, t7
    srlv    t5, t5, t6
    lhu     t6, QUICKEST(t3)
    sltu    t7, t6, t5
    beqz    t7, .slow
    move    t5, t6
.slow:
    sh      t5, PITCH(t2)
    lw      a1, SIDES(t1)
    lw      a2, SIDES+4(t1)
    j       tell_sides

; HalOp::Sides: a0 is the voice, a1 and a2 how loud it is on the left and on the right.
hal_sides:
    sll     t0, a0, VOICE_SHIFT
    la      t1, heard
    addu    t1, t1, t0
    li      t2, IO
    addu    t2, t2, t0
    lw      t4, GAIN(t1)
    sw      a1, SIDES(t1)
    sw      a2, SIDES+4(t1)
; Tells the voice whose registers are at t2 to be as loud as t4 with the sides a1 and a2.
tell_sides:
    mult    t4, a1
    mflo    a1
    srl     a1, a1, 8
    sh      a1, LEFT(t2)
    mult    t4, a2
    mflo    a2
    srl     a2, a2, 8
    sh      a2, RIGHT(t2)
    jr      ra

; Lets go of notes and begins others, all at once: of what is written to these registers
; within a sample, only the last may count.
strike_voices:
    li      t0, IO
    lw      t1, ended
    lw      t2, struck
    sw      zero, ended
    sw      zero, struck
    beqz    t1, .none
    sh      t1, LET_GO(t0)
.none:
    beqz    t2, .done
    sh      t2, STRIKE(t0)
.done:
    jr      ra

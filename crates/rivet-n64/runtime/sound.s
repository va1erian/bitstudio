; The sounds. The console has no chip for notes, only one that plays samples from the memory,
; so the processor makes them: at each blank as many as it takes until some time after the
; next one. `sound/mod.rs` has the recordings and the tables.

AI = $A4500000          ; what the registers of that chip are counted from
AI_FROM = 0
AI_LEFT = 4             ; written, the bytes to play; read, what is left of them
AI_CTRL = 8
AI_STATE = 12           ; the highest bit: another part waits already
AI_CLOCKS = 16
AI_BIT_CLOCKS = 20
BIT_CLOCKS = 16         ; the most there are (libdragon, `src/audio.c`)

VOICES = 16
VOICE_BYTES = 64
; What is known of a voice: the entry of `zones` that it plays, or 0 without a note; the sample
; of its recording that it is at, how far it is on the way to the next, and how fast it goes,
; both of $8000; the level of its envelope, and what is taken of that; which part of the
; envelope it is in; its volume, and how loud it is on each side, up to 256; and how loud it
; was at last on each.
ZONE = 0
AT = 4
ON_THE_WAY = 8
SPEED = 12
LEVEL = 16
FALL = 20
PHASE = 24
GAIN = 28
SIDES = 32
WAS = 40

; The parts of an envelope.
LET_GO = 0
TURNED = 1
FALLING = 2
STRUCK = 3              ; it has not been heard yet

; Of an entry of `zones`.
HIGHEST = 0
OFFSET = 2
QUIETER = 4
START = 8
SAMPLES = 12
REPEATS = 16
FIRST_FALL = 20
TURN = 24
THEN_FALL = 28
LAST_FALL = 32

UNISON = OCTAVE*8-1     ; the last pitch of the octave that `pitches` is for
SILENT = $100000        ; a level that nobody hears
CHUNK_BYTES = CHUNK*4
MOST_CHUNKS = 20
AHEAD = 21*CHUNK_BYTES  ; what is played until the next blank, and a sixth of that more
; Three parts of the memory in turns, of which one is played and one waits. None may end at a
; multiple of $2000: the chip goes wrong there (libdragon, `src/audio.c`).
PART_BYTES = MOST_CHUNKS*CHUNK_BYTES

section bss
    align   16
voices: ds VOICES*VOICE_BYTES
mixed:  ds CHUNK*8      ; a chunk, two words for each sample: left and right
part:   ds 4            ; which part comes next, in bytes
section text

start_sound:
    la      t0, voices
    li      t1, VOICES
    li      t2, 256
.voice:
    sw      t2, SIDES(t0)
    sw      t2, SIDES+4(t0)
    addiu   t0, t0, VOICE_BYTES
    addiu   t1, t1, -1
    bnez    t1, .voice
    li      t0, AI
    li      t1, CLOCKS-1
    sw      t1, AI_CLOCKS(t0)
    li      t1, BIT_CLOCKS-1
    sw      t1, AI_BIT_CLOCKS(t0)
    li      t1, 1
    sw      t1, AI_CTRL(t0)
    jr      ra

; HalOp::Voice: a0 is the voice, a1 the instrument, a2 the pitch and a3 the volume, with
; how much quieter it is in its upper half.
hal_voice:
    sll     t0, a0, 6
    la      t1, voices
    addu    t1, t1, t0
    lw      t0, PHASE(t1)
    andi    t4, a3, 15
    bnez    t4, .sounds
    beqz    t0, .done
    lw      t3, ZONE(t1)
    sw      zero, PHASE(t1)
    lw      t4, LAST_FALL(t3)
    sw      t4, FALL(t1)
.done:
    jr      ra
.sounds:
    lw      t3, ZONE(t1)
    bnez    t0, .held
    la      t3, instruments         ; it begins a note
    sll     a1, a1, 2
    addu    t3, t3, a1
    lw      t3, 0(t3)
.zone:
    lhu     t5, HIGHEST(t3)
    sltu    t5, t5, a2
    beqz    t5, .found
    addiu   t3, t3, ENTRY_BYTES
    j       .zone
.found:
    sw      t3, ZONE(t1)
    sw      zero, AT(t1)
    sw      zero, ON_THE_WAY(t1)
    li      t5, $7FFFFFFF
    sw      t5, LEVEL(t1)
    lw      t5, FIRST_FALL(t3)
    sw      t5, FALL(t1)
    li      t5, STRUCK
    sw      t5, PHASE(t1)
.held:
    srl     t5, a3, 4
    lhu     t6, QUIETER(t3)
    subu    t4, t4, t5
    subu    t4, t4, t6
    bgtz    t4, .heard
    li      t4, 0
.heard:
    sll     t4, t4, 2
    la      t5, loudness
    addu    t5, t5, t4
    lw      t4, 0(t5)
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
    sll     t5, t5, 2               ; the table has two bits less behind the point
    li      t6, TOP_OCTAVE
    subu    t6, t6, t7
    srlv    t5, t5, t6
    li      t6, FASTEST
    sltu    t7, t6, t5
    beqz    t7, .slow
    move    t5, t6
.slow:
    sw      t5, SPEED(t1)
    jr      ra

; HalOp::Sides: a0 is the voice, a1 and a2 how loud it is on the left and on the right.
hal_sides:
    sll     t0, a0, 6
    la      t1, voices
    addu    t1, t1, t0
    sw      a1, SIDES(t1)
    sw      a2, SIDES+4(t1)
    jr      ra

; Makes the samples that are missing until after the next blank. Only called at a blank.
mix_voices:
    li      t0, AI
    lw      t1, AI_STATE(t0)
    bltz    t1, .enough
    lw      t1, AI_LEFT(t0)
    li      t2, AHEAD+CHUNK_BYTES-1
    subu    t2, t2, t1
    srl     t2, t2, 7               ; a chunk has 128 bytes
    li      t1, MOST_CHUNKS
    sltu    t3, t1, t2
    beqz    t3, .fits
    move    t2, t1
.fits:
    beqz    t2, .enough
    addiu   sp, sp, -40
    sw      ra, 0(sp)
    sw      s0, 4(sp)
    sw      s1, 8(sp)
    sw      s2, 12(sp)
    sw      s3, 16(sp)
    sw      s4, 20(sp)
    move    s0, t2
    lw      t1, part
    li      s1, SOUND_AT
    lui     t3, UNCACHED
    or      s1, s1, t3
    addu    s1, s1, t1
    addiu   t1, t1, PART_BYTES
    li      t3, PART_BYTES*3
    bne     t1, t3, .next_part
    li      t1, 0
.next_part:
    sw      t1, part
    sll     t2, t2, 7
    sw      s1, 24(sp)
    sw      t2, 28(sp)
.chunk:
    la      t0, mixed
    addiu   t1, t0, CHUNK*8
.clear:
    sd      zero, 0(t0)
    sd      zero, 8(t0)
    sd      zero, 16(t0)
    sd      zero, 24(t0)
    addiu   t0, t0, 32
    bne     t0, t1, .clear
    la      s2, voices
    li      s3, VOICES
.voice:
    lw      s4, ZONE(s2)
    beqz    s4, .silent
    jal     mix_voice
.silent:
    addiu   s2, s2, VOICE_BYTES
    addiu   s3, s3, -1
    bnez    s3, .voice
    jal     write_chunk
    addiu   s0, s0, -1
    bnez    s0, .chunk
    li      t0, AI
    lw      t1, 24(sp)
    lw      t2, 28(sp)
    sll     t1, t1, 3
    srl     t1, t1, 3
    sw      t1, AI_FROM(t0)
    sw      t2, AI_LEFT(t0)
    lw      ra, 0(sp)
    lw      s0, 4(sp)
    lw      s1, 8(sp)
    lw      s2, 12(sp)
    lw      s3, 16(sp)
    lw      s4, 20(sp)
    addiu   sp, sp, 40
.enough:
    jr      ra

; Adds a chunk of the voice at s2, which plays the entry at s4, to `mixed`.
mix_voice:
    lw      t0, LEVEL(s2)
    lw      t1, FALL(s2)
    multu   t0, t1
    mfhi    t1
    subu    t0, t0, t1
    lw      t2, PHASE(s2)
    li      t3, FALLING
    beqz    t2, .released
    bne     t2, t3, .goes_on
    lw      t4, TURN(s4)
    sltu    t5, t4, t0
    bnez    t5, .goes_on
    move    t0, t4
    lw      t5, THEN_FALL(s4)
    sw      t5, FALL(s2)
    li      t5, TURNED
    sw      t5, PHASE(s2)
    j       .goes_on
.released:
    li      t3, SILENT
    sltu    t3, t0, t3
    beqz    t3, .goes_on
    li      t0, 0
.goes_on:
    sw      t0, LEVEL(s2)
    ; How loud it is to be on each side at the end of the chunk, of 2^32.
    lw      t1, GAIN(s2)
    multu   t0, t1
    mfhi    t1
    srl     t1, t1, 7
    lw      t3, SIDES(s2)
    multu   t1, t3
    mflo    a3
    lw      t3, SIDES+4(s2)
    multu   t1, t3
    mflo    v0
    lw      a1, WAS(s2)
    lw      a2, WAS+4(s2)
    sw      a3, WAS(s2)
    sw      v0, WAS+4(s2)
    li      t3, STRUCK
    bne     t2, t3, .old
    li      t3, FALLING             ; a note begins at once
    sw      t3, PHASE(s2)
    move    a1, a3
    move    a2, v0
.old:
    lw      t0, AT(s2)
    lw      t1, SPEED(s2)
    lw      a0, START(s4)
    sll     t3, t0, 1
    addu    a0, a0, t3
    lw      t3, ON_THE_WAY(s2)
    or      t4, a1, a2
    or      t4, t4, a3
    or      t4, t4, v0
    bnez    t4, .heard
    sll     t4, t1, 5               ; it only goes on, if it does
    addu    t3, t3, t4
    bnez    t2, .end
    sw      zero, ZONE(s2)
    jr      ra
.heard:
    subu    a3, a3, a1
    sra     a3, a3, 5
    subu    v0, v0, a2
    sra     v0, v0, 5
    la      t9, mixed
    addiu   v1, t9, CHUNK*8
.sample:
    srl     t4, t3, 15
    sll     t4, t4, 1
    addu    t4, t4, a0
    lh      t5, 0(t4)
    lh      t6, 2(t4)
    andi    t7, t3, $7FFF
    subu    t6, t6, t5
    mult    t6, t7
    lw      t7, 0(t9)
    lw      t8, 4(t9)
    mflo    t6
    sra     t6, t6, 15
    addu    t5, t5, t6
    mult    t5, a1
    addu    t3, t3, t1
    addu    a1, a1, a3
    mfhi    t6
    addu    t7, t7, t6
    sw      t7, 0(t9)
    mult    t5, a2
    addu    a2, a2, v0
    addiu   t9, t9, 8
    mfhi    t6
    addu    t8, t8, t6
    sw      t8, -4(t9)
    bne     t9, v1, .sample
.end:
    srl     t4, t3, 15
    addu    t0, t0, t4
    andi    t3, t3, $7FFF
    sw      t3, ON_THE_WAY(s2)
    lw      t4, SAMPLES(s4)
    lw      t5, REPEATS(s4)
.repeat:
    sltu    t6, t0, t4
    bnez    t6, .there
    subu    t0, t0, t5
    j       .repeat
.there:
    sw      t0, AT(s2)
    jr      ra

; Writes `mixed` to s1 as the chip wants it, and moves s1 on. What is too loud is cut off.
write_chunk:
    la      t0, mixed
    addiu   t1, t0, CHUNK*8
    li      t7, $7FFF
.sample:
    lw      t2, 0(t0)
    lw      t3, 4(t0)
    sra     t4, t2, 15
    sra     t5, t2, 31
    beq     t4, t5, .left
    xor     t2, t5, t7
.left:
    sra     t4, t3, 15
    sra     t5, t3, 31
    beq     t4, t5, .right
    xor     t3, t5, t7
.right:
    sll     t2, t2, 16
    andi    t3, t3, $FFFF
    or      t2, t2, t3
    sw      t2, 0(s1)
    addiu   s1, s1, 4
    addiu   t0, t0, 8
    bne     t0, t1, .sample
    jr      ra

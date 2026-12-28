; Stages, from the disc (psx-spx cdromdrive.md). `stages.rs` writes them there, and the
; table `stages` with where each is. Only programs that have some have this.
;
; Nothing interrupts for the drive: this waits for its answers. The vertical blank still
; interrupts, so that the music goes on.

CD = $1800              ; four registers of a byte each, most of which depend on the bank
CD_BANK = $1800         ; written, the bank; read, the state
CD_COMMAND = $1801      ; bank 0
CD_VALUE = $1802        ; bank 0, written: what goes with a command; read: the data
CD_ASK = $1803          ; bank 0: for data
CD_ANSWER = $1803       ; bank 1: the kind of the answer; written, forgets it
CD_DATA_THERE = $40     ; in the state
CD_BUSY = $80
CD_TIME = $1020         ; how fast the drive's registers are read
CD_TO = $10B0           ; channel 3, from the drive
CD_COUNT = $10B4
CD_RUN = $10B8

; The answers.
SECTOR = 1
DONE = 2
HEARD = 3
WRONG = 5

; The commands.
CD_NOP = $01
CD_PLACE = $02
CD_READ = $06
CD_PAUSE = $09
CD_INIT = $0A
CD_MODE = $0E
FAST_AND_WHOLE = $A0    ; twice the speed, and sectors with their headers

SECTOR_WORDS = 512
SECTOR_BYTES = 2048
HEADER_REST = 9         ; the bytes between the place of a sector and its data
PATIENCE = 600          ; how many blanks until an answer does not come any more
REST = 30               ; and until it is worth trying again

section bss
cd_ready: ds 4          ; whether the drive was set up and nothing went wrong since
cd_stage: ds 4          ; the number of the stage that is there and one, or 0
section text

; The first one is there from the start.
start_stages:
    li      a0, 0

; HalOp::Stage: a0 is its number. What was drawn since the last frame is gone, and what that
; frame has is shown while this lasts.
;
; s0 is where the next sector is on the disc: its minute, second and number, each a byte
; with two decimal digits, from the lowest on. s1 is how many are left that go to the
; drawing chip, s2 how many come after them, and s3 where the next of those goes.
hal_stage:
    addiu   sp, sp, -24
    sw      ra, 0(sp)
    sw      s0, 4(sp)
    sw      s1, 8(sp)
    sw      s2, 12(sp)
    sw      s3, 16(sp)
    sll     t1, a0, 3
    sll     t2, a0, 2
    addu    t1, t1, t2
    la      t2, stages
    addu    t1, t1, t2
    lw      s0, 0(t1)
    lw      s1, 4(t1)
    lw      s2, 8(t1)
    la      s3, meshes
    addiu   t1, a0, 1
    lw      t2, cd_stage
    sw      t1, cd_stage
    bne     t1, t2, .other
    li      s1, 0                   ; it is there already
    li      s2, 0
.other:
    jal     show_frame
    or      t1, s1, s2
    beqz    t1, .there
.begin:
    jal     cd_begin
    beqz    v0, .again
.sector:
    or      t1, s1, s2
    beqz    t1, .done
    jal     cd_wait
    li      t1, SECTOR
    bne     v0, t1, .again
    jal     cd_is_next
    beqz    v0, .again
    beqz    s1, .shapes
    lw      a0, list                ; empty from here on, so that there is room in it
    jal     cd_take
    jal     cd_draw
    addiu   s1, s1, -1
    j       .next
.shapes:
    move    a0, s3
    jal     cd_take
    addiu   s3, s3, SECTOR_BYTES
    addiu   s2, s2, -1
.next:
    jal     cd_next
    j       .sector

.again:                             ; from the sector that is missing
    jal     cd_stop
    sw      zero, cd_ready
    lw      t1, blanks
.rest:
    lw      t2, blanks
    subu    t2, t2, t1
    sltiu   at, t2, REST
    bnez    at, .rest
    j       .begin

.done:
    jal     cd_stop
    lui     t1, $0100               ; textures that the chip remembers are others now
    sw      t1, GP0(t0)
.there:
    lw      a0, list
    jal     begin_list
    lw      t1, blanks              ; none of the time that this took counts
    sw      t1, shown
    lw      ra, 0(sp)
    lw      s0, 4(sp)
    lw      s1, 8(sp)
    lw      s2, 12(sp)
    lw      s3, 16(sp)
    addiu   sp, sp, 24
    jr      ra

; Has the drive read from s0 on. Returns 0 if it does not. Sets t0 to IO.
cd_begin:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t0, IO
    lw      t1, cd_ready
    bnez    t1, .place
    li      t1, $1325
    sw      t1, CD_TIME(t0)
    ; The first one forgets that the drive was open. What it answers does not matter.
    li      a0, CD_NOP
    li      a2, 0
    jal     cd_command
    li      a0, CD_INIT
    li      a2, 0
    jal     cd_command
    li      t1, HEARD
    bne     v0, t1, .wrong
    jal     cd_wait
    li      t1, DONE
    bne     v0, t1, .wrong
    li      a0, CD_MODE
    li      a1, FAST_AND_WHOLE
    li      a2, 1
    jal     cd_command
    li      t1, HEARD
    bne     v0, t1, .wrong
    li      t1, 1
    sw      t1, cd_ready
.place:
    li      a0, CD_PLACE
    move    a1, s0
    li      a2, 3
    jal     cd_command
    li      t1, HEARD
    bne     v0, t1, .wrong
    li      a0, CD_READ
    li      a2, 0
    jal     cd_command
    xori    v0, v0, HEARD
    sltiu   v0, v0, 1
    j       .end
.wrong:
    li      v0, 0
.end:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Has the drive read no more, and waits until it does not.
cd_stop:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      a0, CD_PAUSE
    li      a2, 0
    jal     cd_command
.wait:                              ; more sectors may come before it has heard of this
    beqz    v0, .end
    li      t1, DONE
    beq     v0, t1, .end
    li      t1, WRONG
    beq     v0, t1, .end
    jal     cd_wait
    j       .wait
.end:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Gives the drive the command a0 with a2 bytes, the lowest of a1 first, and returns the kind
; of its answer. Changes a1, a2 and t1 to t3.
cd_command:
    li      t1, 1
    sb      t1, CD_BANK(t0)
    li      t1, $5F                 ; all answers and values from before
    sb      t1, CD_ANSWER(t0)
    sb      zero, CD_BANK(t0)
    lw      t3, blanks
.busy:
    lw      t2, blanks
    subu    t2, t2, t3
    sltiu   at, t2, REST
    beqz    at, .deaf
    lbu     t1, CD_BANK(t0)
    andi    t1, t1, CD_BUSY
    bnez    t1, .busy
    sb      zero, CD_ASK(t0)
    beqz    a2, .command
.value:
    sb      a1, CD_VALUE(t0)
    srl     a1, a1, 8
    addiu   a2, a2, -1
    bnez    a2, .value
.command:
    sb      a0, CD_COMMAND(t0)
    j       cd_wait
.deaf:                              ; as if there was no answer
    li      v0, 0
    jr      ra

; Waits for an answer, and returns its kind, or 0 if none comes. For a sector it asks before
; it forgets the answer: only then the drive keeps it. Changes t1 to t3.
cd_wait:
    lw      t3, blanks
    li      t1, 1
    sb      t1, CD_BANK(t0)
.poll:
    lbu     v0, CD_ANSWER(t0)
    andi    v0, v0, 7
    bnez    v0, .there
    lw      t2, blanks
    subu    t2, t2, t3
    sltiu   at, t2, PATIENCE
    bnez    at, .poll
    jr      ra
.there:                             ; some of its bits may be later than others
    lbu     v0, CD_ANSWER(t0)
    andi    v0, v0, 7
    li      t1, SECTOR
    bne     v0, t1, .forget
    sb      zero, CD_BANK(t0)
    sb      zero, CD_ASK(t0)
    li      t1, $80
    sb      t1, CD_ASK(t0)
    li      t1, 1
    sb      t1, CD_BANK(t0)
.forget:
    li      t1, $1F
    sb      t1, CD_ANSWER(t0)
    jr      ra

; Reads the header of a sector. Returns whether it is the one at s0: if the game was busy
; for too long, some are lost. Returns 0 as well if the data does not come. Changes t1 to t3.
cd_is_next:
    lw      t3, blanks
.data:
    lbu     t1, CD_BANK(t0)
    andi    t1, t1, CD_DATA_THERE
    bnez    t1, .header
    lw      t2, blanks
    subu    t2, t2, t3
    sltiu   at, t2, REST
    bnez    at, .data
    li      v0, 0
    jr      ra
.header:
    li      t1, 0
    li      t3, 3
.place:
    lbu     t2, CD_VALUE(t0)
    srl     t1, t1, 8
    sll     t2, t2, 24
    or      t1, t1, t2
    addiu   t3, t3, -1
    bnez    t3, .place
    li      t3, HEADER_REST
.rest:
    lbu     t2, CD_VALUE(t0)
    addiu   t3, t3, -1
    bnez    t3, .rest
    srl     t1, t1, 8
    xor     v0, t1, s0
    sltiu   v0, v0, 1
    jr      ra

; Copies the data of a sector to a0. The channel does not wait for the drive to ask for it
; (psx-spx `dmachannels.md`, bit 28), so this always ends. Changes t1 and t2.
cd_take:
    sw      a0, CD_TO(t0)
    li      t1, 1<<16|SECTOR_WORDS
    sw      t1, CD_COUNT(t0)
    li      t1, $11000000
    sw      t1, CD_RUN(t0)
    lui     t2, RUNNING
.wait:
    lw      t1, CD_RUN(t0)
    and     t1, t1, t2
    bnez    t1, .wait
    jr      ra

; Sends the sector at a0 to the drawing chip. Changes a0, t1 and t2.
cd_draw:
    li      t2, SECTOR_WORDS
.word:
    lw      t1, 0(a0)
    addiu   a0, a0, 4
    sw      t1, GP0(t0)
    addiu   t2, t2, -1
    bnez    t2, .word
    jr      ra

; Makes s0 the place of the next sector. Changes v0 and t1 to t3.
cd_next:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    srl     t1, s0, 16
    li      t3, $75
    jal     .count
    sll     v0, v0, 16
    andi    s0, s0, $FFFF
    or      s0, s0, v0
    bnez    v0, .end
    srl     t1, s0, 8
    li      t3, $60
    jal     .count
    sll     v0, v0, 8
    andi    s0, s0, $FF
    or      s0, s0, v0
    bnez    v0, .end
    move    t1, s0
    li      t3, $A0
    jal     .count
    move    s0, v0
.end:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra
.count:                             ; the decimal digits t1 and one, or 0 if that is t3
    addiu   v0, t1, 1
    andi    t2, v0, 15
    xori    t2, t2, 10
    bnez    t2, .ten
    addiu   v0, v0, 6
.ten:
    bne     v0, t3, .less
    li      v0, 0
.less:
    jr      ra

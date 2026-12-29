; Stages, from the cartridge. `stages.rs` writes them behind the program, and the table
; `stages` with where each is and how long. Only programs that have some have this.

PI = $A4600000          ; what the registers of the way there are counted from
PI_TO = 0
PI_FROM = 4
PI_FETCH = 12           ; written, the bytes to bring to the memory less one
CACHE_BYTES = $2000     ; what the cache for data holds, in lines of 16 bytes

section bss
stage_there: ds 4       ; the number of the stage that is there and one, or 0
section text

; The first one is there from the start.
start_stages:
    li      a0, 0

; HalOp::Stage: a0 is its number. What was drawn since the last frame is gone, and what that
; frame has is shown while this lasts.
hal_stage:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    sw      a0, 4(sp)
    jal     show_frame              ; which waits until nothing is drawn any more
    lw      a0, 4(sp)
    addiu   t1, a0, 1
    lw      t2, stage_there
    beq     t1, t2, .there
    sw      t1, stage_there
    jal     fetch_stage
.there:
    jal     order_mixed             ; empties the lists of what is mixed
    jal     begin_orders
    la      t0, wanted
    li      t1, MOVING*2+2
.texture:
    sw      zero, 0(t0)
    addiu   t0, t0, 4
    addiu   t1, t1, -1
    bnez    t1, .texture
    lw      t1, blanks              ; none of the time that this took counts
    sw      t1, shown
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

; Brings the stage a0 to the memory.
fetch_stage:
    ; The cache forgets all it has, or the program would see the stage before.
    lui     t0, $8000
    li      t1, CACHE_BYTES
    addu    t1, t1, t0
.line:
    cache   1, 0(t0)
    addiu   t0, t0, 16
    bne     t0, t1, .line
    la      t1, stages
    sll     t2, a0, 3
    addu    t1, t1, t2
    li      t0, PI
    li      t5, PI_STATE
.ready:
    lw      t2, 0(t5)
    andi    t2, t2, AT_WORK
    bnez    t2, .ready
    la      t2, pictures
    sll     t2, t2, 3
    srl     t2, t2, 3
    sw      t2, PI_TO(t0)
    lw      t2, 0(t1)
    sw      t2, PI_FROM(t0)
    lw      t2, 4(t1)
    addiu   t2, t2, -1
    sw      t2, PI_FETCH(t0)
.wait:
    lw      t2, 0(t5)
    andi    t2, t2, AT_WORK
    bnez    t2, .wait
    jr      ra

; The controllers. A small chip, the PIF, asks them what the 64 bytes in its memory say, each
; time it is told to bring those to the main memory. A question is a byte with its length,
; one with that of the answer, itself, and the room for the answer.

SI = $A4800000          ; what the registers of the way there are counted from
SI_MEMORY = 0
SI_FETCH = 4
SI_SEND = 16
SI_STATE = 24
PIF = $1FC007C0
MISSING = $C0           ; in the length of an answer: none has come
HALF_REACH = 45
REACH = 90              ; how far a stick goes to each side, 127 to a program

section bss
    align   16
asked:  ds 64           ; what the PIF brings. Only seen past the cache
pads:   ds 8            ; the buttons held on each, as HalOp::Pad returns them
sticks: ds 8            ; where the stick of each is, as HalOp::Stick returns it
section text

; What the PIF is asked: the buttons and the stick of the first two pads. 1 at the end has it
; begin. Nothing changes this, so that it is in the memory and not only in the cache.
    align   16
questions:
    dw      $FF010401, $FFFFFFFF, $FF010401, $FFFFFFFF
    dw      $FE000000, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1

; Gives the PIF the questions, which it forgets once it has asked them. Changes t0 and t1.
start_pads:
    li      t0, SI
    la      t1, questions
    sw      t1, SI_MEMORY(t0)
    li      t1, PIF
    sw      t1, SI_SEND(t0)
    jr      ra

; Waits until the PIF is done. Sets t0 to SI and changes t1.
wait_pads:
    li      t0, SI
.wait:
    lw      t1, SI_STATE(t0)
    andi    t1, t1, 3
    bnez    t1, .wait
    jr      ra

; Has the PIF ask the pads, which goes on beside the program. Changes t0 and t1.
ask_pads:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     wait_pads
    la      t1, asked
    sw      t1, SI_MEMORY(t0)
    li      t1, PIF
    sw      t1, SI_FETCH(t0)
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

; Reads what the pads have said, and prepares for the next time.
read_pads:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     wait_pads
    la      a0, asked
    lui     t1, UNCACHED
    or      a0, a0, t1
    jal     read_pad
    sw      v0, pads
    sw      v1, sticks
    addiu   a0, a0, 8
    jal     read_pad
    sw      v0, pads+4
    sw      v1, sticks+4
    jal     start_pads
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

; Returns the buttons of the pad whose answer is at a0 in v0, 0 without one, and its stick in
; v1. Changes t0 to t5.
read_pad:
    li      v0, 0
    li      v1, 0
    lw      t0, 0(a0)
    lw      t1, 4(a0)
    andi    t0, t0, MISSING<<8
    bnez    t0, .none
    la      t2, buttons
    la      t3, buttons_end
.button:                            ; from the last one that Rivet has
    addiu   t3, t3, -4
    sll     v0, v0, 1
    lw      t4, 0(t3)
    and     t4, t4, t1
    beqz    t4, .released
    ori     v0, v0, 1
.released:
    bne     t2, t3, .button
    sll     t0, t1, 16              ; to the right, and then up
    sra     t0, t0, 24
    sll     t2, t1, 24
    sra     t2, t2, 24
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     reach
    andi    v1, t0, $FF
    move    t0, t2
    jal     reach
    andi    t0, t0, $FF
    sll     t0, t0, 8
    or      v1, v1, t0
    lw      ra, 0(sp)
    addiu   sp, sp, 8
.none:
    jr      ra

; Makes -127 to 127 of -REACH to REACH in t0, to the nearest. Changes t4 and t5.
reach:
    li      t4, 127
    mult    t0, t4
    mflo    t0
    li      t5, HALF_REACH
    bgez    t0, .half
    li      t5, -HALF_REACH
.half:
    addu    t0, t0, t5
    li      t5, REACH
    div     t0, t5
    mflo    t0
    slt     t5, t0, t4
    bnez    t5, .most
    move    t0, t4
.most:
    li      t4, -127
    slt     t5, t0, t4
    beqz    t5, .least
    move    t0, t4
.least:
    jr      ra

; Where each is in what a pad says: up, down, left, right, A, B, C (the trigger below the
; stick), start, Y (the yellow one that points up), L, R and select (the one that points
; down).
buttons:
    dw      $08000000, $04000000, $02000000, $01000000, $80000000, $40000000, $20000000
    dw      $10000000, $00080000, $00200000, $00100000, $00040000
buttons_end:

; HalOp::Pad: a0 is 0 or 1.
hal_pad:
    andi    a0, a0, 1
    sll     a0, a0, 2
    la      t0, pads
    addu    t0, t0, a0
    lw      v0, 0(t0)
    jr      ra

; HalOp::Stick: a0 is 0 or 1.
hal_stick:
    andi    a0, a0, 1
    sll     a0, a0, 2
    la      t0, sticks
    addu    t0, t0, a0
    lw      v0, 0(t0)
    jr      ra

; The vertical blank interrupts whatever the program does, for the sounds, and so does the
; drawing chip when a picture is drawn. Both are noted here for all that wait for them.

VECTOR = $80000180      ; where the processor goes then
MI = $A4300000          ; what the registers about interrupts are counted from
MI_MODE = 0
MI_INTR = 8
MI_MASK = 12
FORGET_DRAWN = $800     ; in MI_MODE
BLANK = 8               ; in MI_INTR: a blank has begun,
DRAWN = $20             ; and a list of commands has come to its end
WHEN_THEY_COME = $880   ; in MI_MASK: both of them interrupt
KEPT = 176              ; the bytes of what is put back

section bss
blanks: ds 4            ; how many there were
drawing: ds 4           ; 1 while a picture is drawn
section text

start_blanks:
    ; Past the caches, so that the one for instructions finds them in the memory.
    li      t0, VECTOR
    lui     t1, UNCACHED
    or      t0, t0, t1
    la      t1, vector
    lw      t2, 0(t1)
    lw      t3, 4(t1)
    lw      t4, 8(t1)
    lw      t5, 12(t1)
    sw      t2, 0(t0)
    sw      t3, 4(t0)
    sw      t4, 8(t0)
    sw      t5, 12(t0)
    li      t0, VI
    sw      zero, VI_LINE(t0)       ; forgets one that has come already
    li      t0, MI
    li      t1, WHEN_THEY_COME
    sw      t1, MI_MASK(t0)
    li      t0, FLOATS|READY
    mtc0    t0, 12
    jr      ra

vector:
    la      k0, interrupted
    jr      k0

; What the compiled code keeps for its callers is not put back here: it does so itself. It
; knows no floats, and so the interrupted program keeps those too.
interrupted:
    move    k1, sp                  ; the program needs it only at a multiple of 4
    li      k0, -8
    and     sp, sp, k0
    addiu   sp, sp, -KEPT
    sd      k1, 168(sp)
    sd      at, 0(sp)
    sd      v0, 8(sp)
    sd      v1, 16(sp)
    sd      a0, 24(sp)
    sd      a1, 32(sp)
    sd      a2, 40(sp)
    sd      a3, 48(sp)
    sd      t0, 56(sp)
    sd      t1, 64(sp)
    sd      t2, 72(sp)
    sd      t3, 80(sp)
    sd      t4, 88(sp)
    sd      t5, 96(sp)
    sd      t6, 104(sp)
    sd      t7, 112(sp)
    sd      t8, 120(sp)
    sd      t9, 128(sp)
    sd      gp, 136(sp)
    sd      ra, 144(sp)
    mfhi    t0
    mflo    t1
    sd      t0, 152(sp)
    sd      t1, 160(sp)
    mfc0    t0, 13
    andi    t0, t0, $7C
.wrong:
    bnez    t0, .wrong              ; no interrupt: the program did what it may not
    la      gp, __gp
    li      t0, MI
    lw      t1, MI_INTR(t0)
    andi    t2, t1, DRAWN
    beqz    t2, .drawn
    li      t2, FORGET_DRAWN
    sw      t2, MI_MODE(t0)
    sw      zero, drawing
.drawn:
    andi    t2, t1, BLANK
    beqz    t2, .waits
    li      t0, VI
    sw      zero, VI_LINE(t0)       ; writing there forgets the interrupt
    lw      a0, blanks
    addiu   a0, a0, 1
    sw      a0, blanks
    jal     show_ready
    andi    a0, a0, $FFFF
    jal     game_at_blank
    jal     mix_voices
.waits:
    ; Whoever waits for this looks again.
    mfc0    t0, 14
    la      t1, wait_change
    la      t2, rest
    sltu    t3, t0, t1
    bnez    t3, .go_on
    sltu    t3, t2, t0
    bnez    t3, .go_on
    mtc0    t1, 14
.go_on:
    ld      t0, 152(sp)
    ld      t1, 160(sp)
    mthi    t0
    mtlo    t1
    ld      at, 0(sp)
    ld      v0, 8(sp)
    ld      v1, 16(sp)
    ld      a0, 24(sp)
    ld      a1, 32(sp)
    ld      a2, 40(sp)
    ld      a3, 48(sp)
    ld      t0, 56(sp)
    ld      t1, 64(sp)
    ld      t2, 72(sp)
    ld      t3, 80(sp)
    ld      t4, 88(sp)
    ld      t5, 96(sp)
    ld      t6, 104(sp)
    ld      t7, 112(sp)
    ld      t8, 120(sp)
    ld      t9, 128(sp)
    ld      gp, 136(sp)
    ld      ra, 144(sp)
    ld      sp, 168(sp)
    eret

; Waits until the word at a0, which only an interrupt changes, is no longer a1, and returns
; it. Changes at.
;
; `interrupted` begins here again if it comes up to `rest`: else it could come between the
; look and the rest, and another would be waited for. Emulators know a jump to itself, and let
; the computer they run on rest too.
wait_change:
    lw      v0, 0(a0)
    bne     v0, a1, rest.over
rest:
    beq     zero, zero, rest
.over:
    jr      ra

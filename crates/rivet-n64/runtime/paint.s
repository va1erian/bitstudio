; Textures that move. `texture.rs` has their frames one after the other, and the commands that
; load a part of one have its address. Those belong to the RSP while it works on a frame, so
; that what the game wants in a frame is written there before the next but one begins.

MOVING_BYTES = 16       ; the commands with the address, the line in `pictures`, the bytes of
                        ; a frame and how many there are in a row
section bss
wanted: ds 4*MOVING+4   ; what the frame wants: addresses, or 0
coming: ds 4*MOVING+4   ; and what the one before wanted
section text

; HalOp::Paint: a0 is the number of a texture that moves, a1 and a2 are the column and the row
; of a frame.
hal_paint:
    andi    a0, a0, $FFFF
    andi    a1, a1, $FFFF
    andi    a2, a2, $FFFF
    sll     t0, a0, 4
    la      t1, moving
    addu    t0, t0, t1
    lw      t1, 12(t0)
    mult    a2, t1
    mflo    t1
    addu    t1, t1, a1
    lw      t2, 8(t0)
    mult    t1, t2
    mflo    t1
    lw      t2, 0(t0)
    lw      t2, 0(t2)               ; the first word is the address of all of them
    addu    t1, t1, t2
    sll     a0, a0, 2
    la      t0, wanted
    addu    t0, t0, a0
    sw      t1, 0(t0)
    jr      ra

; Once the RSP is done: what the last frame wanted goes to the commands. Pictures on the screen
; ask at once.
paint_all:
    la      t0, wanted
    la      t1, coming
    la      t2, moving
    li      t3, MOVING
    beqz    t3, .done
.texture:
    lw      t4, 0(t1)
    beqz    t4, .none
    lw      t5, 0(t2)
    lui     t7, UNCACHED
.command:
    addiu   t5, t5, 4
    lw      t6, 0(t5)
    beqz    t6, .none
    or      t6, t6, t7
    sw      t4, 0(t6)
    j       .command
.none:
    lw      t4, 0(t0)
    sw      t4, 0(t1)
    sw      zero, 0(t0)
    beqz    t4, .next
    lw      t5, 4(t2)
    sw      t4, 0(t5)
.next:
    addiu   t0, t0, 4
    addiu   t1, t1, 4
    addiu   t2, t2, MOVING_BYTES
    addiu   t3, t3, -1
    bnez    t3, .texture
.done:
    jr      ra

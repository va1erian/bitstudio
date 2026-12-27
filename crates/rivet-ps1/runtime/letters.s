; Letters over the picture. `font.rs` puts them into video memory: 16 in a row, from
; the pixel (0, 0) of the page that `next_frame` chooses, with their colours below.

; HalOp::Letter: a0 is the code, a1 and a2 are the place of its upper left corner.
hal_letter:
    addiu   t1, a0, -32
    sltiu   at, t1, 96
    beqz    at, .none
    addiu   t2, a1, 7               ; places go from -7 to the last pixel
    sltiu   at, t2, 320+7
    beqz    at, .none
    addiu   t2, a2, 7
    sltiu   at, t2, 240+7
    beqz    at, .none
    li      t0, IO
    lui     v1, $0400
.wait:
    lw      v0, GP1(t0)             ; bit 26: ready for a command
    and     v0, v0, v1
    beqz    v0, .wait
    lui     t2, $7500               ; a sprite of 8x8 in the colours of its texture
    sw      t2, GP0(t0)
    sll     t2, a2, 16
    andi    t3, a1, $FFFF
    or      t2, t2, t3
    sw      t2, GP0(t0)
    andi    t2, t1, 15              ; the column and the row in the page
    sll     t2, t2, 3
    srl     t1, t1, 4
    sll     t1, t1, 11
    or      t2, t2, t1
    lui     t3, FONT_COLORS
    or      t2, t2, t3
    sw      t2, GP0(t0)
.none:
    jr      ra

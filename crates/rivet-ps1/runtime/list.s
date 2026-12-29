; What a frame draws, as a list that the drawing chip reads by itself. There are two: the
; game fills one while the chip draws the other.
;
; A list begins with a table of its depths, the farthest last. Each entry leads to the one
; before it, by way of the faces that are as deep, so that the chip comes from far to near
; (psx-spx dmachannels.md, "Linked List DMA"). Behind the nearest is what lies over them,
; letters and pictures, in the order in which it came. All of these follow the table.
;
; The first word of everything in the list has the words that follow it in its upper 8
; bits, and in the others the address of what comes next, or $FFFFFF.

LETTERS = DEPTHS*4      ; where the letters begin, with the choice of their page
LIST = LETTERS + 8 + FRAME_WORDS*4

section bss
lists:  ds LIST
        ds LIST
lists_end:
list:   ds 4            ; the one that is filled
next:   ds 4            ; where the next thing goes
last:   ds 4            ; the last place where there is room for everything
tail:   ds 4            ; the last letter or picture
section text

; Makes the list at a0 the one that is filled, and empties it. Sets t0 to IO.
begin_list:
    sw      a0, list
    li      t0, IO
    addiu   t1, a0, LETTERS-4       ; from the last entry down
    sw      t1, TABLE_FROM(t0)
    li      t1, DEPTHS
    sw      t1, TABLE_COUNT(t0)
    li      t1, $11000002
    sw      t1, TABLE_RUN(t0)
    lui     t2, RUNNING
.wait:
    lw      t1, TABLE_RUN(t0)
    and     t1, t1, t2
    bnez    t1, .wait
    addiu   t1, a0, LETTERS
    sll     t2, t1, 8
    srl     t2, t2, 8
    sw      t2, 0(a0)
    li      t2, $01FFFFFF
    sw      t2, 0(t1)
    li      t2, DRAWING|FONT_PAGE
    sw      t2, 4(t1)
    sw      t1, tail
    addiu   t1, t1, 8
    sw      t1, next
    li      t2, FRAME_WORDS*4-MOST_WORDS*4
    addu    t1, t1, t2
    sw      t1, last
    jr      ra

; Lets the chip draw the list that is full, and begins the other one.
turn_lists:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t0, IO
    lw      t1, list
    addiu   t2, t1, LETTERS-4
    sw      t2, DRAW_FROM(t0)
    sw      zero, DRAW_COUNT(t0)
    li      t2, $01000401
    sw      t2, DRAW_RUN(t0)
    la      a0, lists
    bne     a0, t1, .first
    li      t2, LIST
    addu    a0, a0, t2
.first:
    jal     begin_list
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; HalOp::Letter: a0 is the code, a1 and a2 are the place of its upper left corner. The
; letters are in video memory 16 in a row, from the first pixel of their page.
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
    lw      t0, next
    lw      t2, last
    sltu    at, t2, t0
    bnez    at, .none
    li      t2, $03FFFFFF           ; the end of the list, for now
    sw      t2, 0(t0)
    lui     t2, $7500               ; a sprite of 8x8 in the colours of its texture
    sw      t2, 4(t0)
    sll     t2, a2, 16
    andi    t3, a1, $FFFF
    or      t2, t2, t3
    sw      t2, 8(t0)
    andi    t2, t1, 15              ; the column and the row in the page
    sll     t2, t2, 3
    srl     t1, t1, 4
    sll     t1, t1, 11
    or      t2, t2, t1
    lui     t3, FONT_COLORS
    or      t2, t2, t3
    sw      t2, 12(t0)
    addiu   t4, t0, 16
    j       lay_over
.none:
    jr      ra

; Lays what is written from t0 to t4 over all that the frame has so far.
lay_over:
    lw      t1, tail                ; it leads to this one now
    sll     t3, t0, 8
    srl     t3, t3, 8
    lw      t2, 0(t1)
    srl     t2, t2, 24
    sll     t2, t2, 24
    or      t2, t2, t3
    sw      t2, 0(t1)
    sw      t0, tail
    sw      t4, next
    jr      ra

; HalOp::Picture: a0 is the number of a texture, a1 and a2 are the corner of a part of it and
; a3 its width. On the stack are its height, the place of its corner on the screen, the
; colour that it is tinted with, and how it is mixed (`Mix::number`). `vram.rs` writes what is
; known about textures. A part has the page of its texture before it, and that of the letters
; after it.
hal_picture:
    lw      t5, 0(sp)
    lw      t6, 4(sp)
    lw      t7, 8(sp)
    addu    t2, t6, a3              ; places go from the first pixel that shows its end on
    addiu   t2, t2, -1
    addiu   t3, a3, 319
    sltu    at, t2, t3
    beqz    at, .none
    addu    t2, t7, t5
    addiu   t2, t2, -1
    addiu   t3, t5, 239
    sltu    at, t2, t3
    beqz    at, .none
    lw      t0, next
    lw      t2, last
    sltu    at, t2, t0
    bnez    at, .none
    sll     a0, a0, 3
    la      t1, pictures
    addu    t1, t1, a0
    li      t2, PICTURE_WORDS-1<<24|$FFFFFF
    sw      t2, 0(t0)
    lw      t2, 0(t1)
    lw      t4, 4(t1)
    beqz    t2, .none               ; it is not in this stage
    lw      t8, 16(sp)
    srl     t3, t8, 1               ; the mode is 1 if it is added
    sll     t3, t3, 5
    or      t2, t2, t3
    sw      t2, 4(t0)
    sll     a2, a2, 8               ; the part begins farther on on its page
    addu    t4, t4, a2
    addu    t4, t4, a1
    sw      t4, 16(t0)
    sll     t2, t7, 16
    andi    t3, t6, $FFFF
    or      t2, t2, t3
    sw      t2, 12(t0)
    sll     t2, t5, 16
    or      t2, t2, a3
    sw      t2, 20(t0)
    li      t2, DRAWING|FONT_PAGE
    sw      t2, 24(t0)
    lw      t1, 12(sp)
    li      t2, 0                   ; the tint, with 128 for the most of each part
    li      t3, 3
.part:
    srl     t2, t2, 8
    andi    v0, t1, 31
    srl     v1, v0, 4
    addu    v0, v0, v1
    sll     v0, v0, 18
    or      t2, t2, v0
    srl     t1, t1, 5
    addiu   t3, t3, -1
    bnez    t3, .part
    lui     t3, $6400               ; a rectangle of any size, with its texture tinted
    beqz    t8, .covers
    lui     t3, $6600               ; and mixed
.covers:
    or      t2, t2, t3
    sw      t2, 8(t0)
    addiu   t4, t0, PICTURE_WORDS*4
    j       lay_over
.none:
    jr      ra

; HalOp::Paint: a0 is the number of a texture that moves, a1 and a2 are the column and the
; row of a frame. `moving.rs` writes what is known about them. The chip copies the frame once
; all that the list has so far is drawn, and forgets what it keeps of textures (psx-spx
; graphicsprocessingunitgpu.md, "VRAM to VRAM blitting" and "Clear Cache").
hal_paint:
    lw      t0, next
    lw      t2, last
    sltu    at, t2, t0
    bnez    at, .none
    sll     t1, a0, 1               ; three words for each
    addu    a0, a0, t1
    sll     a0, a0, 2
    la      t1, moving
    addu    t1, t1, a0
    lw      t5, 8(t1)
    lw      t2, 0(t1)
    lw      t3, 4(t1)
    beqz    t5, .none               ; it is not in this stage
    andi    t4, t5, $FFFF
    mult    a1, t4
    mflo    t4
    addu    t2, t2, t4
    srl     t4, t5, 16
    mult    a2, t4
    mflo    t4
    sll     t4, t4, 16
    addu    t2, t2, t4
    sw      t2, 8(t0)
    sw      t3, 12(t0)
    sw      t5, 16(t0)
    li      t2, PAINT_WORDS-1<<24|$FFFFFF
    sw      t2, 0(t0)
    lui     t2, $8000               ; a copy inside the video memory
    sw      t2, 4(t0)
    lui     t2, $0100
    sw      t2, 20(t0)
    addiu   t4, t0, PAINT_WORDS*4
    j       lay_over
.none:
    jr      ra

; Cutting off what of a face is too near, or farther beside the picture than the drawing
; chip can count. `rivet-raster` does the same in `cut.rs`, with the same numbers.
;
; A corner is its place as the camera sees it, its colour, its place on the texture, and how
; far it is on the right side of a plane.

CORNER = 24
MOST_CORNERS = 10       ; each of the five planes adds one at most to the four
SIDE = 480              ; how far a face may reach to each side, in pixels
HEIGHT = 224            ; and up and down

section bss
cut_from:   ds MOST_CORNERS*CORNER
cut_to:     ds MOST_CORNERS*CORNER
; What `z`, and one of the others, are multiplied with, what is added to that, and where
; the other is in a corner. The distance is a 1024th of the sum.
planes:     ds 5*16
planes_end:
section text

; Sets the planes for the distance of the picture in a0. The nearest depth is t1.
set_planes:
    la      t0, planes
    li      v0, 1024
    sw      v0, 0(t0)
    sw      zero, 4(t0)
    subu    v0, zero, t1
    sll     v0, v0, 10
    sw      v0, 8(t0)
    sw      zero, 12(t0)
    subu    v1, zero, a0
    li      v0, SIDE
    sw      v0, 16(t0)
    sw      a0, 20(t0)
    sw      zero, 24(t0)
    sw      zero, 28(t0)
    sw      v0, 32(t0)
    sw      v1, 36(t0)
    sw      zero, 40(t0)
    sw      zero, 44(t0)
    li      v0, HEIGHT
    sw      v0, 48(t0)
    sw      a0, 52(t0)
    sw      zero, 56(t0)
    sw      v0, 64(t0)
    sw      v1, 68(t0)
    sw      zero, 72(t0)
    li      v0, 4
    sw      v0, 60(t0)
    sw      v0, 76(t0)
    jr      ra

; Cuts the face at a0, whose s4 corners have their colours and places in CORNERS. Leaves
; the corners there, and their number in s4. Changes t0 to t7, v0, v1 and at.
cut_face:
    addiu   sp, sp, -32
    sw      ra, 0(sp)
    sw      a1, 4(sp)
    sw      a2, 8(sp)
    sw      t8, 12(sp)
    sw      t9, 16(sp)
    sw      s3, 20(sp)
    sw      s5, 24(sp)
    sw      s6, 28(sp)
    la      a1, cut_from
    la      a2, cut_to
    jal     fetch_corners
    la      s5, planes
    andi    at, s7, NEAR
    bnez    at, .plane
    addiu   s5, s5, 16
.plane:
    jal     measure
    bltz    t9, .nothing            ; all are outside
    bgez    t5, .whole              ; none is
    jal     cut_plane
    move    v0, a1
    move    a1, a2
    move    a2, v0
.whole:
    addiu   s5, s5, 16
    la      v0, planes_end
    bne     s5, v0, .plane
    jal     put_corners
    j       .end
.nothing:
    li      s4, 0
.end:
    lw      ra, 0(sp)
    lw      a1, 4(sp)
    lw      a2, 8(sp)
    lw      t8, 12(sp)
    lw      t9, 16(sp)
    lw      s3, 20(sp)
    lw      s5, 24(sp)
    lw      s6, 28(sp)
    addiu   sp, sp, 32
    jr      ra

; Brings the corners to a1, those of four in the order in which they go around.
fetch_corners:
    li      t1, $210
    andi    at, s4, 4
    beqz    at, .order
    li      t1, $2310
.order:
    move    t6, a1
    move    t0, s4
.corner:
    andi    t2, t1, 15
    srl     t1, t1, 4
    sll     t3, t2, 1
    addu    t3, t3, a0
    lhu     t3, 0(t3)               ; where the point is among those that are seen
    sll     t2, t2, 4
    addu    t3, t3, s0
    addu    t3, t3, s2
    lwc2    0, 0(t3)
    lwc2    1, 4(t3)
    li      t4, CORNERS
    addu    t2, t2, t4
    rtps
    lw      t4, 8(t2)
    lw      t5, 12(t2)
    mfc2    v0, 25
    mfc2    v1, 26
    mfc2    at, 27
    sw      v0, 0(t6)
    sw      v1, 4(t6)
    sw      at, 8(t6)
    sw      t4, 12(t6)
    sw      t5, 16(t6)
    addiu   t6, t6, CORNER
    addiu   t0, t0, -1
    bnez    t0, .corner
    jr      ra

; Finds how far the corners at a1 are on the right side of the plane at s5. The sign of t5
; tells whether any is on the other side, that of t9 whether all are.
measure:
    lw      t1, 0(s5)
    lw      t2, 4(s5)
    lw      t3, 8(s5)
    lw      t4, 12(s5)
    move    t6, a1
    move    t0, s4
    li      t5, 0
    li      t9, -1
.corner:
    addu    v1, t6, t4
    lw      v0, 8(t6)
    lw      v1, 0(v1)
    mult    t1, v0
    addiu   t0, t0, -1
    mflo    v0
    addu    v0, v0, t3
    nop
    mult    t2, v1
    mflo    v1
    addu    v0, v0, v1
    sra     v0, v0, 10
    sw      v0, 20(t6)
    or      t5, t5, v0
    and     t9, t9, v0
    addiu   t6, t6, CORNER
    bnez    t0, .corner
    jr      ra

; Brings what of the corners at a1 is on the right side of a plane to a2, with a new corner
; wherever a side goes through it.
cut_plane:
    move    t6, a1
    move    t7, a2
    move    t0, s4
    li      s4, 0
.corner:
    addiu   t5, t6, CORNER          ; the next one
    addiu   t0, t0, -1
    bnez    t0, .next
    move    t5, a1
.next:
    lw      v0, 20(t6)
    lw      v1, 20(t5)
    bltz    v0, .outside
    lw      t1, 0(t6)
    lw      t2, 4(t6)
    lw      t3, 8(t6)
    lw      t4, 12(t6)
    lw      t8, 16(t6)
    sw      t1, 0(t7)
    sw      t2, 4(t7)
    sw      t3, 8(t7)
    sw      t4, 12(t7)
    sw      t8, 16(t7)
    addiu   t7, t7, CORNER
    addiu   s4, s4, 1
    bgez    v1, .done
    move    t8, t6
    move    t9, t5
    j       .cross
.outside:
    bltz    v1, .done
    move    t8, t5
    move    t9, t6
    move    t1, v0
    move    v0, v1
    move    v1, t1
    ; From the inside at t8 to the outside at t9, whichever way the side goes: a face that
    ; shares it is cut in the same place.
.cross:
    subu    v1, v0, v1
    sll     v0, v0, 12
    div     v0, v1
    addiu   s4, s4, 1
    li      t1, 3
    mflo    t4                      ; how much of the way, of 4096
.number:
    lw      v0, 0(t8)
    lw      v1, 0(t9)
    addiu   t8, t8, 4
    subu    v1, v1, v0
    mult    t4, v1
    addiu   t9, t9, 4
    addiu   t1, t1, -1
    mflo    v1
    sra     v1, v1, 12
    addu    v0, v0, v1
    sw      v0, 0(t7)
    addiu   t7, t7, 4
    bnez    t1, .number
    li      t1, 6                   ; three of a colour and two of a place, and one between
.byte:
    lbu     v0, 0(t8)
    lbu     v1, 0(t9)
    addiu   t8, t8, 1
    subu    v1, v1, v0
    mult    t4, v1
    addiu   t9, t9, 1
    addiu   t1, t1, -1
    mflo    v1
    sra     v1, v1, 12
    addu    v0, v0, v1
    sb      v0, 0(t7)
    addiu   t7, t7, 1
    bnez    t1, .byte
    sh      zero, 0(t7)
    addiu   t7, t7, CORNER-18
.done:
    move    t6, t5
    bnez    t0, .corner
    jr      ra

; Puts the corners at a1 on the screen. The second processor moves a point by a place that
; may be as far away as any corner, and so the point that it is given is 0.
put_corners:
    mtc2    zero, 0
    mtc2    zero, 1
    li      t7, CORNERS
    move    t0, s4
.corner:
    lw      v0, 0(a1)
    lw      v1, 4(a1)
    lw      at, 8(a1)
    ctc2    v0, 5
    ctc2    v1, 6
    ctc2    at, 7
    lw      t1, 12(a1)
    lw      t2, 16(a1)
    rtps
    sw      t1, 8(t7)
    sw      t2, 12(t7)
    mfc2    v0, 19
    swc2    14, 0(t7)
    sw      v0, 4(t7)
    addiu   a1, a1, CORNER
    addiu   t7, t7, 16
    addiu   t0, t0, -1
    bnez    t0, .corner
    lw      v0, place
    lw      v1, place+4
    lw      t1, place+8
    ctc2    v0, 5
    ctc2    v1, 6
    ctc2    t1, 7
    jr      ra

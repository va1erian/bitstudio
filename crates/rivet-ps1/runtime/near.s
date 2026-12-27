; Cutting faces with a texture that are near, since the drawing chip spreads a texture evenly
; over the screen: it bends on a face that goes away from the camera, and the less the
; smaller the pieces are. `rivet-raster` does the same in `near.rs`, with the same numbers.
;
; Each edge decides for itself whether it is cut, by the depths of its ends alone. So two
; faces that share one agree, and there is no gap between them.
;
; The pieces of a piece are drawn by calling the same again, with the new corners on the
; stack. While that lasts, there are in s0 to s2 the numbers that `mark_point` wants, in a1
; the signs of two halves of a word, and in s8 the size of the picture. A corner is what it
; is in CORNERS (`odd.s`). The corners of a piece are at t1 to t4 in the order of a Z, and
; the last one twice if there are three. s4 is their number.

FRAME = 64
ONE = 16                ; a new corner on the stack
OTHER = 40              ; and another
SIGNS = $80008000
OTHERS = $7FFF7FFF
PICTURE = 240<<16|320

section bss
whole:  ds 4*CORNER_BYTES       ; the corners of the face
section text

; Which edges have to be cut: a bit of at for the upper one, the lower one, the right one and
; the left one. t6, t7, v0 and v1 are the depths in the order of a Z. Changes t0, s3 and s4.
;
; An edge is cut if one end is close, and their difference is more than one of BENDS parts of
; their sum. The middle of a texture on it is off by a quarter of that part, and more.
bent_four:
    li      at, 0
    subu    t0, t6, t7
    slti    s3, t7, CLOSE_DEPTH
    bgez    t0, .edge1
    subu    t0, zero, t0
    slti    s3, t6, CLOSE_DEPTH
.edge1:
    sll     t0, t0, BENDS_SHIFT
    addu    s4, t6, t7
    slt     t0, s4, t0
    and     t0, t0, s3
    sll     at, at, 1
    or      at, at, t0
    subu    t0, v0, v1
    slti    s3, v1, CLOSE_DEPTH
    bgez    t0, .edge2
    subu    t0, zero, t0
    slti    s3, v0, CLOSE_DEPTH
.edge2:
    sll     t0, t0, BENDS_SHIFT
    addu    s4, v0, v1
    slt     t0, s4, t0
    and     t0, t0, s3
    sll     at, at, 1
    or      at, at, t0
    subu    t0, t7, v1
    slti    s3, v1, CLOSE_DEPTH
    bgez    t0, .edge3
    subu    t0, zero, t0
    slti    s3, t7, CLOSE_DEPTH
.edge3:
    sll     t0, t0, BENDS_SHIFT
    addu    s4, t7, v1
    slt     t0, s4, t0
    and     t0, t0, s3
    sll     at, at, 1
    or      at, at, t0
    subu    t0, v0, t6
    slti    s3, t6, CLOSE_DEPTH
    bgez    t0, .edge4
    subu    t0, zero, t0
    slti    s3, v0, CLOSE_DEPTH
.edge4:
    sll     t0, t0, BENDS_SHIFT
    addu    s4, v0, t6
    slt     t0, s4, t0
    and     t0, t0, s3
    sll     at, at, 1
    or      at, at, t0
    jr      ra

; The same for a triangle, whose depths are t6, t7 and v0.
bent_three:
    li      at, 0
    subu    t0, t6, t7
    slti    s3, t7, CLOSE_DEPTH
    bgez    t0, .edge1
    subu    t0, zero, t0
    slti    s3, t6, CLOSE_DEPTH
.edge1:
    sll     t0, t0, BENDS_SHIFT
    addu    s4, t6, t7
    slt     t0, s4, t0
    and     t0, t0, s3
    sll     at, at, 1
    or      at, at, t0
    subu    t0, t7, v0
    slti    s3, v0, CLOSE_DEPTH
    bgez    t0, .edge2
    subu    t0, zero, t0
    slti    s3, t7, CLOSE_DEPTH
.edge2:
    sll     t0, t0, BENDS_SHIFT
    addu    s4, t7, v0
    slt     t0, s4, t0
    and     t0, t0, s3
    sll     at, at, 1
    or      at, at, t0
    subu    t0, v0, t6
    slti    s3, t6, CLOSE_DEPTH
    bgez    t0, .edge3
    subu    t0, zero, t0
    slti    s3, v0, CLOSE_DEPTH
.edge3:
    sll     t0, t0, BENDS_SHIFT
    addu    s4, v0, t6
    slt     t0, s4, t0
    and     t0, t0, s3
    sll     at, at, 1
    or      at, at, t0
    jr      ra

; Draws the face whose s4 corners are in `whole` in as many pieces as it takes.
split_face:
    addiu   sp, sp, -20
    sw      ra, 0(sp)
    sw      a1, 4(sp)
    sw      s0, 8(sp)
    sw      s2, 12(sp)
    sw      s8, 16(sp)
    lw      s0, near
    lw      s1, fog_from
    lw      s2, fog_to
    li      a1, SIGNS
    li      s8, PICTURE
    la      t1, whole
    addiu   t2, t1, CORNER_BYTES
    addiu   t3, t2, CORNER_BYTES
    andi    at, s4, 4
    beqz    at, .three
    addiu   t4, t3, CORNER_BYTES
    jal     split_four
    j       .done
.three:
    move    t4, t3
    jal     split_three
.done:
    lw      ra, 0(sp)
    lw      a1, 4(sp)
    lw      s0, 8(sp)
    lw      s2, 12(sp)
    lw      s8, 16(sp)
    li      s1, 0
    addiu   sp, sp, 20
    jr      ra

split_four:
    addiu   sp, sp, -FRAME
    sw      ra, 0(sp)
    jal     look
    beqz    at, split_done
    jal     bent_four
    li      s4, 4
    beqz    at, split_whole
    andi    t0, at, 12
    addiu   t0, t0, -12
    beqz    t0, .across
    andi    t0, at, 3
    addiu   t0, t0, -3
    beqz    t0, .along

    ; One edge without the one across, or two that meet.
    sw      t2, 4(sp)
    sw      t3, 8(sp)
    sw      t4, 12(sp)
    li      s4, 3
    move    t4, t3
    jal     split_three
    lw      t1, 4(sp)
    lw      t3, 8(sp)
    lw      t2, 12(sp)
    move    t4, t3
    jal     split_three
    li      s4, 4
    j       split_done

.across:
    sw      t2, 4(sp)
    sw      t4, 8(sp)
    move    t5, t1
    move    t6, t2
    addiu   t7, sp, ONE
    jal     halve
    move    t5, t3
    move    t6, t4
    addiu   t7, sp, OTHER
    jal     halve
    addiu   t2, sp, ONE
    addiu   t4, sp, OTHER
    jal     split_four
    addiu   t1, sp, ONE
    lw      t2, 4(sp)
    addiu   t3, sp, OTHER
    lw      t4, 8(sp)
    jal     split_four
    j       split_done

.along:
    sw      t3, 4(sp)
    sw      t4, 8(sp)
    move    t5, t1
    move    t6, t3
    addiu   t7, sp, ONE
    jal     halve
    move    t5, t2
    move    t6, t4
    addiu   t7, sp, OTHER
    jal     halve
    addiu   t3, sp, ONE
    addiu   t4, sp, OTHER
    jal     split_four
    addiu   t1, sp, ONE
    addiu   t2, sp, OTHER
    lw      t3, 4(sp)
    lw      t4, 8(sp)
    jal     split_four
split_done:
    lw      ra, 0(sp)
    addiu   sp, sp, FRAME
    jr      ra

; Draws a piece that is not cut any more.
split_whole:
    andi    at, s7, NEAR|BESIDE|FOG
    bnez    at, .odd
    jal     find_depth
    andi    t0, s4, 4
    jal     draw_odd
    j       split_done
.odd:
    sw      s4, 4(sp)
    li      t7, CORNERS
    move    t0, s4
.corner:
    lw      v0, 0(t1)
    lw      v1, 4(t1)
    lw      t5, 8(t1)
    lw      t6, 12(t1)
    sw      v0, 0(t7)
    sw      v1, 4(t7)
    lw      v0, 16(t1)
    lw      v1, 20(t1)
    sw      t5, 8(t7)
    sw      t6, 12(t7)
    sw      v0, 16(t7)
    sw      v1, 20(t7)
    move    t1, t2
    move    t2, t3
    move    t3, t4
    addiu   t7, t7, CORNER_BYTES
    addiu   t0, t0, -1
    bnez    t0, .corner
    jal     draw_corners
    lw      s4, 4(sp)
    j       split_done

; A triangle is cut on the edge that goes farthest away. If any has to be, then this one,
; and cutting it leaves no slivers.
split_three:
    addiu   sp, sp, -FRAME
    sw      ra, 0(sp)
    jal     look
    beqz    at, split_done
    jal     deepest_edge
    beqz    at, split_whole
    sw      t6, 4(sp)
    sw      t7, 8(sp)
    move    t1, t5
    move    t3, t7
    addiu   t7, sp, ONE
    jal     halve
    addiu   t2, sp, ONE
    move    t4, t3
    jal     split_three
    addiu   t1, sp, ONE
    lw      t2, 4(sp)
    lw      t3, 8(sp)
    move    t4, t3
    jal     split_three
    j       split_done

; Leaves the ends of that edge of a triangle in t5 and t6, the corner across in t7, and in
; at whether the edge has to be cut. t6, t7 and v0 are the depths before.
deepest_edge:
    subu    v1, t6, t7
    bgez    v1, .second
    subu    v1, zero, v1
.second:
    subu    s3, t7, v0
    bgez    s3, .third
    subu    s3, zero, s3
.third:
    subu    t0, v0, t6
    bgez    t0, .compare
    subu    t0, zero, t0
.compare:
    slt     at, v1, t0
    beqz    at, .not_last
    slt     at, s3, t0
    beqz    at, .not_last
    move    s3, t0
    move    v1, t6
    move    t5, t3
    move    t6, t1
    move    t7, t2
    j       .found
.not_last:
    slt     at, v1, s3
    beqz    at, .first
    move    v1, t7
    move    t5, t2
    move    t6, t3
    move    t7, t1
    j       .found
.first:
    move    s3, v1
    move    v0, t6
    move    v1, t7
    move    t5, t1
    move    t6, t2
    move    t7, t3
.found:
    sll     s3, s3, BENDS_SHIFT
    addu    at, v0, v1
    slt     at, at, s3
    beqz    at, .not
    slti    v0, v0, CLOSE_DEPTH
    slti    v1, v1, CLOSE_DEPTH
    or      at, v0, v1
.not:
    jr      ra

; Whether a piece may be seen: at is not 0 then. Leaves in t6, t7, v0 and v1 the depths of
; its corners, and in s7 what is odd about any of them.
look:
    lw      t6, 4(t1)
    lw      t7, 4(t2)
    lw      v0, 4(t3)
    lw      v1, 4(t4)
    and     at, t6, t7
    and     t0, v0, v1
    and     at, at, t0
    lui     t0, NEAR|AWAY
    and     at, at, t0
    bnez    at, .none
    lwc2    12, 0(t1)
    lwc2    13, 0(t2)
    lwc2    14, 0(t3)
    lw      s3, 0(t4)
    or      s7, t6, t7
    or      t0, v0, v1
    nclip
    or      s7, s7, t0
    srl     s7, s7, 16
    andi    t6, t6, $FFFF
    andi    t7, t7, $FFFF
    andi    v0, v0, $FFFF
    andi    v1, v1, $FFFF
    ; Whether all are left of the picture or above it is in the signs of at, whether they
    ; are right of it or below in those of t0. This is right also for a corner that is too
    ; near, which has moved towards the middle.
    mfc2    t0, 12
    mfc2    t5, 13
    and     at, t0, t5
    xor     t0, t0, a1
    subu    t0, t0, s8
    xor     t5, t5, a1
    subu    t5, t5, s8
    and     t0, t0, t5
    mfc2    t5, 14
    and     at, at, t5
    xor     t5, t5, a1
    subu    t5, t5, s8
    and     t0, t0, t5
    and     at, at, s3
    xor     s3, s3, a1
    subu    s3, s3, s8
    and     t0, t0, s3
    or      at, at, t0
    and     at, at, a1
    bnez    at, .none
    andi    at, s7, NEAR|BESIDE     ; where those are is not known well enough
    bnez    at, .seen
    lw      t0, around              ; its place is found in `at`, so it comes first
    mfc2    at, 24
    xor     at, at, t0
    blez    at, .none
.seen:
    li      at, 1
    jr      ra
.none:
    li      at, 0
    jr      ra

; Brings the middle between the corners at t5 and t6 to t7. Changes t0, t5, t6, s3, s7, v0,
; v1 and at. The mean of several numbers in one word is what they have in common, and half
; of what they have not.
halve:
    li      s7, OTHERS
    lw      v0, 16(t5)
    lw      v1, 16(t6)
    xor     v0, v0, a1              ; from 0 on instead of from -32768
    xor     v1, v1, a1
    and     at, v0, v1
    xor     v0, v0, v1
    srl     v0, v0, 1
    and     v0, v0, s7
    addu    v0, v0, at
    xor     v0, v0, a1
    sw      v0, 16(t7)
    mtc2    v0, 0
    lw      v0, 20(t5)
    lw      v1, 20(t6)
    xor     v0, v0, a1
    xor     v1, v1, a1
    and     at, v0, v1
    xor     v0, v0, v1
    srl     v0, v0, 1
    and     v0, v0, s7
    addu    v0, v0, at
    xor     v0, v0, a1
    sw      v0, 20(t7)
    mtc2    v0, 1
    li      s7, $7F7F7F7F
    lw      v0, 8(t5)
    rtps
    lw      v1, 8(t6)
    and     at, v0, v1
    xor     v0, v0, v1
    srl     v0, v0, 1
    and     v0, v0, s7
    addu    v0, v0, at
    sw      v0, 8(t7)
    lw      v0, 12(t5)
    lw      v1, 12(t6)
    and     at, v0, v1
    xor     v0, v0, v1
    srl     v0, v0, 1
    and     v0, v0, s7
    addu    v0, v0, at
    sw      v0, 12(t7)
    lw      v0, 4(t5)
    lw      v1, 4(t6)
    or      v0, v0, v1
    mfc2    v1, 19
    sll     v0, v0, 1
    srl     v0, v0, 17
    bnez    v0, .odd
    ; Between ordinary points is another.
    slti    at, v1, CLOSE_DEPTH
    sll     at, at, 31
    or      v1, v1, at
    swc2    14, 0(t7)
    sw      v1, 4(t7)
    jr      ra
.odd:
    mfc2    v0, 14
    move    s3, ra
    move    t0, s0
    move    t5, s1
    move    t6, s2
    sw      v0, 0(t7)
    jal     mark_point
    sw      v1, 4(t7)
    jr      s3

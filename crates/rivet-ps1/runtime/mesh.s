; Meshes, with the second processor (psx-spx geometrytransformationenginegte.md). `mesh.rs`
; writes them into the program and `faces.rs` the loops that draw their faces.

; What is added to a place on the screen, after changing the highest bit of `x`, so that
; none of the bits OUTSIDE is there if it is less than 512 pixels beside the middle, and
; less than 256 above or below it: 352 less the changed bit, which takes one of the 136
; for `y`.
INSIDE = 255-120<<16|$8160
OUTSIDE = $FE00FC00

section data
; The colours of light and shade: red, green and blue of each, with 4096 for the most.
shine:  dw 0, 0, 0
        dw 4096, 4096, 4096
section bss
light:  ds 12           ; where it comes from, as the camera sees it
turn:   ds 36           ; of the mesh, row by row
place:  ds 12           ; of the mesh, in the steps of its points
near:   ds 4            ; the least depth that is not too near
range:  ds 4            ; how many depths from there on are not odd
around: ds 4            ; -1 if the mesh is mirrored, or 0
seen:   ds SEEN_BYTES   ; the points of the meshes that are too large for the fast memory
section text

start_meshes:
    lui     t1, $4000               ; the second processor on
    mtc0    t1, 12
    nop
    nop
    lui     t1, 160                 ; the middle of the picture
    ctc2    t1, 24
    lui     t1, 120
    ctc2    t1, 25
    li      a0, 256

; HalOp::Lens: a0 is the distance of the picture. What is at half of it is too near for the
; second processor, and what is at $FFFF may be farther.
hal_lens:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    ctc2    a0, 26
    srl     t1, a0, 1
    addiu   t1, t1, 1
    sw      t1, near
    jal     set_planes
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    j       set_range

; HalOp::Transform: nine numbers of the turn, then the place in 16.16.
hal_transform:
    la      t0, turn
    lw      t1, 0(sp)
    lw      t2, 4(sp)
    lw      t3, 8(sp)
    lw      t4, 12(sp)
    lw      t5, 16(sp)
    sw      a0, 0(t0)
    sw      a1, 4(t0)
    sw      a2, 8(t0)
    sw      a3, 12(t0)
    sw      t1, 16(t0)
    sw      t2, 20(t0)
    sw      t3, 24(t0)
    sw      t4, 28(t0)
    sw      t5, 32(t0)
    andi    a0, a0, $FFFF           ; two in each word
    sll     a1, a1, 16
    or      a0, a0, a1
    ctc2    a0, 0
    andi    a2, a2, $FFFF
    sll     a3, a3, 16
    or      a2, a2, a3
    ctc2    a2, 1
    andi    t1, t1, $FFFF
    sll     t2, t2, 16
    or      t1, t1, t2
    ctc2    t1, 2
    andi    t3, t3, $FFFF
    sll     t4, t4, 16
    or      t3, t3, t4
    ctc2    t3, 3
    ctc2    t5, 4
    lw      t1, 20(sp)
    lw      t2, 24(sp)
    lw      t3, 28(sp)
    sra     t1, t1, 8
    sra     t2, t2, 8
    sra     t3, t3, 8
    ctc2    t1, 5
    ctc2    t2, 6
    ctc2    t3, 7
    la      t0, place
    sw      t1, 0(t0)
    sw      t2, 4(t0)
    sw      t3, 8(t0)
    jr      ra

; HalOp::Light: a0 to a2 are where it comes from, a3 its colour and 0(sp) that of the shade.
hal_light:
    la      t0, light
    sw      a0, 0(t0)
    sw      a1, 4(t0)
    sw      a2, 8(t0)
    lw      t1, 0(sp)
    la      t0, shine
    sll     t1, t1, 15              ; six parts of 5 bits
    or      a3, a3, t1
    li      t1, 6
.part:
    andi    v0, a3, 31
    srl     v1, v0, 4
    addu    v0, v0, v1
    sll     v0, v0, 7
    sw      v0, 0(t0)
    srl     a3, a3, 5
    addiu   t0, t0, 4
    addiu   t1, t1, -1
    bnez    t1, .part
    jr      ra

; HalOp::Mesh: a0 is its number, a1 the colour that it is tinted with, a2 how many entries
; of the table it is sorted behind where it is, and a3 is 1 if it is mirrored.
;
; The loops of the faces have the next face in a0, how many there are in a1, the end of
; the list in a2, its table in a3, and in t8 the last place where there is room. t9 is
; $00FFFFFF. s0 is where the points are as they are seen, s1 whether nothing is odd about
; any of them, and s2 how much farther on they are as they are in the program. s8 is 0, or
; -1 if the mesh is mirrored: all bits of what `nclip` gives are turned around by it, since
; the corners of a mirrored face go the other way around.
;
; gp is how much farther on the light of a point is than the point as it is seen, or 0 if
; points have none of their own, which is that of lamps and smooth light (`smooth.s`). The
; program has its own there, but nothing in the runtime needs that.
;
; Nothing interrupts this: see `blank.s`, which also needs k0. A blank waits for the end of
; the mesh.
hal_mesh:
    lui     t0, $4000
    mtc0    t0, 12
    addiu   sp, sp, -48
    sw      s0, 0(sp)
    sw      s1, 4(sp)
    sw      s2, 8(sp)
    sw      s3, 12(sp)
    sw      s4, 16(sp)
    sw      s5, 20(sp)
    sw      s6, 24(sp)
    sw      s7, 28(sp)
    sw      ra, 32(sp)
    sw      a2, 36(sp)
    sw      s8, 40(sp)
    sw      gp, 44(sp)
    subu    s8, zero, a3
    sw      s8, around
    lw      t0, lamp_count
    li      gp, 0
    beqz    t0, .light
    jal     shine_lamps

    ; The light takes the first row of the lights, and the first column of their colours. A
    ; second one takes the next.
.light:
    ctc2    zero, 10
    ctc2    zero, 11
    ctc2    zero, 12
    ctc2    zero, 18
    ctc2    zero, 20
    lw      t1, light
    lw      t2, light+4
    lw      t3, light+8
    jal     turn_back
    andi    t5, t5, $FFFF
    sll     t6, t6, 16
    or      t5, t5, t6
    ctc2    t5, 8
    andi    t7, t7, $FFFF
    ctc2    t7, 9

    ; The colours of light and shade times the tint.
    move    a3, a1
    la      t0, shine
    li      t3, 3
.part:
    andi    v0, a1, 31
    srl     v1, v0, 4
    addu    v0, v0, v1
    sll     v0, v0, 7
    lw      v1, 0(t0)
    lw      t1, 12(t0)
    mult    v0, v1
    mflo    v1
    move    t4, t5
    move    t5, t6
    srl     t6, v1, 12
    mult    v0, t1
    mflo    t1
    move    t7, t8
    move    t8, t9
    srl     t9, t1, 12
    srl     a1, a1, 5
    addiu   t0, t0, 4
    addiu   t3, t3, -1
    bnez    t3, .part
    ctc2    t4, 16
    sll     t5, t5, 16
    ctc2    t5, 17
    ctc2    t6, 19
    ctc2    t7, 13
    ctc2    t8, 14
    ctc2    t9, 15
    lw      t0, glows
    beqz    t0, .lit
    jal     shine_glow
.lit:

    ; The points, three at a time.
    sll     a0, a0, 2
    la      t0, meshes
    addu    t0, t0, a0
    lw      a0, 0(t0)
    lw      t1, 12(a0)
    beqz    t1, .flat
    jal     shine_points
.flat:
    li      s3, CLOSE_DEPTH
    lw      s5, near
    lw      s6, range
    subu    s4, s3, s5              ; as many without those that are close
    subu    s4, s6, s4
    bgez    s4, .some
    li      s4, 0
.some:
    lw      s0, 0(a0)
    lw      a1, 4(a0)
    addiu   a0, a0, 16
    li      s1, 1
    move    a2, s0
    subu    s2, a0, s0
    li      k0, INSIDE              ; they stay there
    li      k1, OUTSIDE
.points:
    lwc2    0, 0(a0)
    lwc2    1, 4(a0)
    lwc2    2, 8(a0)
    lwc2    3, 12(a0)
    lwc2    4, 16(a0)
    lwc2    5, 20(a0)
    addiu   a0, a0, 24
    addiu   a1, a1, -1
    rtpt
    mfc2    t1, 17
    mfc2    t2, 18
    mfc2    t3, 19
    mfc2    t4, 12
    mfc2    t5, 13
    mfc2    t6, 14
    sw      t1, 4(a2)
    sw      t2, 12(a2)
    sw      t3, 20(a2)
    sw      t4, 0(a2)
    sw      t5, 8(a2)
    sw      t6, 16(a2)
    subu    t1, t1, s3
    sltu    t1, t1, s4
    subu    t2, t2, s3
    sltu    t2, t2, s4
    and     t1, t1, t2
    subu    t3, t3, s3
    sltu    t3, t3, s4
    and     t1, t1, t3
    xori    t4, t4, $8000
    addu    t4, t4, k0
    xori    t5, t5, $8000
    addu    t5, t5, k0
    or      t4, t4, t5
    xori    t6, t6, $8000
    addu    t6, t6, k0
    or      t4, t4, t6
    and     t4, t4, k1
    bnez    t4, .odd
    beqz    t1, .close
    addiu   a2, a2, 24
.three:
    bnez    a1, .points

    j       .faces

    ; At least one of the three points at a2 is close, or odd. What it is, is written above
    ; its depth (`odd.s`).
.close:
    li      s1, 0
    lw      t1, 4(a2)
    lw      t2, 12(a2)
    lw      t3, 20(a2)
    subu    t4, t1, s5
    sltu    t4, t4, s6
    subu    t5, t2, s5
    sltu    t5, t5, s6
    and     t4, t4, t5
    subu    t5, t3, s5
    sltu    t5, t5, s6
    and     t4, t4, t5
    beqz    t4, .odd
    slt     t4, t1, s3              ; nothing but CLOSE
    sll     t4, t4, 31
    or      t1, t1, t4
    slt     t5, t2, s3
    sll     t5, t5, 31
    or      t2, t2, t5
    slt     t6, t3, s3
    sll     t6, t6, 31
    or      t3, t3, t6
    sw      t1, 4(a2)
    sw      t2, 12(a2)
    sw      t3, 20(a2)
    addiu   a2, a2, 24
    j       .three
.odd:
    li      s1, 0
    move    t0, s5
    lw      t5, fog_from
    lw      t6, fog_to
    li      t4, 3
.which:
    lw      v0, 0(a2)
    lw      v1, 4(a2)
    jal     mark_point
    sw      v1, 4(a2)
    addiu   a2, a2, 8
    addiu   t4, t4, -1
    bnez    t4, .which
    j       .three

.faces:
    lw      a2, next
    lw      a3, list
    lw      at, 36(sp)              ; as if its table began later
    addiu   at, at, 1               ; what is mixed comes one before the others
    sll     at, at, 2
    addu    a3, a3, at
    lw      t8, last
    li      t9, $00FFFFFF
; The next faces that are alike.
mesh_group:
    lw      t0, 0(a0)
    lw      a1, 4(a0)
    beqz    t0, mesh_full
    addiu   a0, a0, 8
    beqz    gp, .same
    lw      t0, -4(t0)              ; the loop for the same faces with lamps
.same:
    jr      t0
mesh_full:
    sw      a2, next
    lw      ra, 32(sp)
    lw      s7, 28(sp)
    lw      s6, 24(sp)
    lw      s5, 20(sp)
    lw      s4, 16(sp)
    lw      s0, 0(sp)
    lw      s1, 4(sp)
    lw      s2, 8(sp)
    lw      s3, 12(sp)
    lw      s8, 40(sp)
    lw      gp, 44(sp)
    addiu   sp, sp, 48
    j       allow_blanks

; Turns a way that the camera sees, t1 to t3, into one that the mesh sees: t5 to t7.
turn_back:
    la      t0, turn
    li      t4, 3
.column:
    lw      v0, 0(t0)
    lw      v1, 12(t0)
    lw      at, 24(t0)
    mult    v0, t1
    mflo    v0
    mult    v1, t2
    mflo    v1
    mult    at, t3
    mflo    at
    addu    v0, v0, v1
    addu    v0, v0, at
    move    t5, t6
    move    t6, t7
    sra     t7, v0, 12
    addiu   t0, t0, 4
    addiu   t4, t4, -1
    bnez    t4, .column
    jr      ra

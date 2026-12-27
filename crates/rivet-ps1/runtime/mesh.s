; Meshes, with the second processor (psx-spx geometrytransformationenginegte.md). `mesh.rs`
; writes them into the program and `faces.rs` the loops that draw their faces.

section data
; The colours of light and shade: red, green and blue of each, with 4096 for the most.
shine:  dw 0, 0, 0
        dw 4096, 4096, 4096
section bss
light:  ds 12           ; where it comes from, as the camera sees it
turn:   ds 36           ; of the mesh, row by row
near:   ds 4            ; the least depth that is drawn
range:  ds 4            ; how many depths from there on are
seen:   ds SEEN_BYTES   ; the points of the meshes that are too large for the fast memory
section text

start_meshes:
    lui     t1, $4000               ; the second processor on, interrupts off
    mtc0    t1, 12
    nop
    nop
    lui     t1, 160                 ; the middle of the picture
    ctc2    t1, 24
    lui     t1, 120
    ctc2    t1, 25
    ; There is one light, which takes the first row of the lights and the first column of
    ; their colours. The rest stays 0.
    ctc2    zero, 9
    ctc2    zero, 10
    ctc2    zero, 11
    ctc2    zero, 12
    ctc2    zero, 18
    ctc2    zero, 20
    li      a0, 256

; HalOp::Lens: a0 is the distance of the picture. What is at half of it is too near for the
; second processor, and what is at $FFFF may be farther.
hal_lens:
    ctc2    a0, 26
    srl     t1, a0, 1
    addiu   t1, t1, 1
    sw      t1, near
    li      t2, $FFFF
    subu    t2, t2, t1
    sw      t2, range
    jr      ra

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

; HalOp::Mesh: a0 is its number, a1 the colour that it is tinted with.
;
; The loops of the faces have the next face in a0, how many there are in a1, the end of
; the list in a2, its table in a3, and in t8 the last place where there is room. t9 is
; $00FFFFFF. s0 is where the points are, s1 whether all of them are near and far
; enough, and s2 and s3 are the least depth and the range.
hal_mesh:
    addiu   sp, sp, -16
    sw      s0, 0(sp)
    sw      s1, 4(sp)
    sw      s2, 8(sp)
    sw      s3, 12(sp)

    ; Where the light comes from, as the mesh sees it.
    la      t0, turn
    lw      t1, light
    lw      t2, light+4
    lw      t3, light+8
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
    andi    t5, t5, $FFFF
    sll     t6, t6, 16
    or      t5, t5, t6
    ctc2    t5, 8
    andi    t7, t7, $FFFF
    ctc2    t7, 9

    ; The colours of light and shade times the tint.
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

    ; The points, three at a time.
    sll     a0, a0, 2
    la      t0, meshes
    addu    t0, t0, a0
    lw      a0, 0(t0)
    lw      s2, near
    lw      s3, range
    lw      s0, 0(a0)
    lw      a1, 4(a0)
    addiu   a0, a0, 8
    li      s1, 1
    move    a2, s0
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
    swc2    12, 0(a2)
    swc2    13, 8(a2)
    swc2    14, 16(a2)
    sw      t1, 4(a2)
    sw      t2, 12(a2)
    sw      t3, 20(a2)
    subu    t1, t1, s2
    sltu    t1, t1, s3
    and     s1, s1, t1
    subu    t2, t2, s2
    sltu    t2, t2, s3
    and     s1, s1, t2
    subu    t3, t3, s2
    sltu    t3, t3, s3
    and     s1, s1, t3
    addiu   a2, a2, 24
    bnez    a1, .points

    lw      a2, next
    lw      a3, list
    lw      t8, last
    li      t9, $00FFFFFF
; The next faces that are alike.
mesh_group:
    lw      t0, 0(a0)
    lw      a1, 4(a0)
    beqz    t0, mesh_full
    addiu   a0, a0, 8
    jr      t0
mesh_full:
    sw      a2, next
    lw      s0, 0(sp)
    lw      s1, 4(sp)
    lw      s2, 8(sp)
    lw      s3, 12(sp)
    addiu   sp, sp, 16
    jr      ra

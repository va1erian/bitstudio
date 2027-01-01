; Faces about which something is odd: corners that are too near or too far beside the
; picture, in the fog, or so close that a texture bends (`near.s`). What is odd about a
; point is above its depth, in the upper half of the word (`hal_mesh`). `rivet-raster` does
; the same in `face.rs`, with the same numbers.

NEAR = 1                ; too near for the second processor, or behind the camera
FAR = 2                 ; too far for it
BESIDE = 4              ; too far beside the picture for the drawing chip
FOG = 8                 ; in the fog
AWAY = 16               ; behind it
CLOSE = $8000           ; so close that a texture may bend: the sign of the word

; The corners of the face, in the fast memory behind the points: the place on the screen,
; what is known about the depth, the colour, the place on the texture, and those in the
; mesh if they are needed. Once they are faded, the light of the fog is where the depth was.
CORNERS = FAST + POINT_BYTES

GLOW = 12               ; from `fog_color` to `fog_glow`

section data
fog_from:   dw $FFFF        ; the farthest that is clear
fog_to:     dw $10000       ; the nearest that is all fog
fog_slope:  dw 0            ; how much more there is with each step, with 16 bits behind
fog_color:  dw 64, 64, 64   ; the backdrop, with 4 bits behind the point
fog_glow:   dw 16, 16, 16   ; what white is tinted with to be as bright, likewise
section bss
clear:      ds 4            ; the backdrop, as the drawing chip wants it
; How the face is mixed with what is behind it: 0 if it is not, 1 by halves, 2 if it is added.
mix:        ds 4
mixed:      ds 4            ; the bit for that in a command, if it is
mode:       ds 4            ; what a face without a texture tells the chip of it
section text

; HalOp::Backdrop: a0 is a colour of 15 bits.
hal_backdrop:
    li      t0, 3
    la      t1, fog_color
    li      t2, 0
.part:
    andi    v0, a0, 31
    srl     a0, a0, 5
    sll     v1, v0, 27              ; as 8 bits, those before moving down
    srl     t2, t2, 8
    srl     v1, v1, 8
    or      t2, t2, v1
    sll     v1, v0, 3
    addiu   v1, v1, 4
    sll     v1, v1, 4
    sw      v1, 0(t1)
    sll     v1, v0, 5
    addu    v1, v1, v0
    addiu   v1, v1, 15
    srl     v1, v1, 3
    sll     v1, v1, 4
    sw      v1, GLOW(t1)
    addiu   t1, t1, 4
    addiu   t0, t0, -1
    bnez    t0, .part
    sw      t2, clear
    jr      ra

; HalOp::Fog: a0 is the farthest that is clear, a1 the nearest that is all fog.
hal_fog:
    sw      a0, fog_from
    addiu   t0, a0, 1
    sltu    at, a1, t0
    beqz    at, .ordered
    move    a1, t0
.ordered:
    sw      a1, fog_to
    subu    t0, a1, a0
    lui     t1, $1000               ; 4096 with 16 bits behind the point
    divu    t1, t0
    mflo    t1
    sw      t1, fog_slope
    ; Goes on.

; Finds out which depths are not odd: from `near` on, and as many as `range`.
set_range:
    lw      t0, fog_from
    li      t1, $FFFE
    sltu    at, t1, t0
    beqz    at, .last
    move    t0, t1
.last:
    lw      t1, near
    addiu   t0, t0, 1
    subu    t0, t0, t1
    bgez    t0, .some
    li      t0, 0
.some:
    sw      t0, range
    jr      ra

; Finds out what is odd about a point that is seen at v0 and whose depth is v1, and writes
; it above the depth, which becomes the least that can be seen if it is less. That is t0,
; and t5 and t6 are `fog_from` and `fog_to`. k0 is INSIDE and k1 OUTSIDE.
mark_point:
    xori    v0, v0, $8000
    addu    v0, v0, k0
    and     v0, v0, k1
    sltu    v0, zero, v0
    sll     v0, v0, 2               ; BESIDE
    slt     at, v1, t0
    or      v0, v0, at              ; NEAR
    slt     at, t5, v1
    sll     at, at, 3
    or      v0, v0, at              ; FOG
    slt     at, v1, t6
    xori    at, at, 1
    sll     at, at, 4
    or      v0, v0, at              ; AWAY
    addiu   at, v1, 1
    srl     at, at, 16
    sll     at, at, 1
    or      v0, v0, at              ; FAR
    slti    at, v1, CLOSE_DEPTH
    sll     at, at, 15
    or      v0, v0, at              ; CLOSE
    sll     v0, v0, 16
    slt     at, v1, t0
    beqz    at, .deep
    move    v1, t0
.deep:
    or      v1, v1, v0
    jr      ra

; Draws a face that is odd. t2 to t5 are where its points are seen. t1 is the number of
; corners, where the places on the texture are in the face (or 0) in the second byte, the
; step from one colour to the next in the third, and in the fourth what `mix` is.
;
; Keeps a0, a1, a3, t8, t9, s8 and s0 to s2.
odd_face:
    andi    s4, t1, 255
    andi    at, s4, 4
    lw      t6, 4(t2)
    lw      t7, 4(t3)
    lw      v0, 4(t4)
    bnez    at, .four
    move    t5, t4
.four:
    lw      v1, 4(t5)
    and     at, t6, t7              ; what is about all
    and     t0, v0, v1
    and     at, at, t0
    lui     t0, NEAR|AWAY
    and     at, at, t0
    bnez    at, .none
    or      s7, t6, t7              ; what is about any
    or      t0, v0, v1
    or      s7, s7, t0
    srl     s7, s7, 16
    andi    t0, s7, FAR
    bnez    t0, .none
    andi    t0, s7, NEAR|BESIDE     ; those are only known to look here when they are cut
    bnez    t0, .begin
    mfc2    t0, 24
    xor     t0, t0, s8
    bgtz    t0, .begin
.none:
    jr      ra
.begin:
    andi    t0, s7, NEAR            ; the places of such corners mean nothing
    bnez    t0, .seen
    move    s5, ra
    jal     look_beside
    move    ra, s5
    bnez    at, .none
.seen:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    srl     s5, t1, 8
    andi    s5, s5, 255
    srl     s6, t1, 16
    andi    s6, s6, 255
    srl     t1, t1, 24
    sw      t1, mix
    li      t0, 0
    beqz    t1, .covers
    lui     t0, $0200
    sll     t1, t1, 5
    li      at, DRAWING-32
    addu    t1, t1, at
    sw      t1, mode
.covers:
    sw      t0, mixed
    li      at, 0                   ; whether a texture bends on it
    beqz    s5, .known
    andi    t0, s7, CLOSE
    beqz    t0, .known
    andi    t6, t6, $FFFF
    andi    t7, t7, $FFFF
    andi    v0, v0, $FFFF
    andi    v1, v1, $FFFF
    andi    t0, s4, 4
    beqz    t0, .triangle
    jal     bent_four
    li      s4, 4
    j       .known
.triangle:
    jal     bent_three
    li      s4, 3
.known:
    sw      at, 4(sp)
    la      t7, whole
    li      s3, 1                   ; whether the places in the mesh are needed
    bnez    at, .colors
    li      t7, CORNERS
    andi    s3, s7, NEAR|BESIDE
.colors:
    lwc2    0, 8(a0)
    lwc2    1, 12(a0)
    addiu   t1, a0, 16
    addu    v0, a0, s5
    move    t0, s4
    beqz    gp, .corner
    ncs                             ; what lamps add to is the same in all corners
    mfc2    v1, 9
    mfc2    t6, 10
    mfc2    at, 11
    sll     t6, t6, 16
    or      v1, v1, t6
    la      t6, base
    sw      v1, 0(t6)
    sw      at, 4(t6)
    mtc2    zero, 8
.corner:
    lwc2    6, 0(t1)
    bnez    gp, .lamps
    lw      v1, 0(t2)
    lw      at, 4(t2)
    nccs
.lit:
    sw      v1, 0(t7)
    lhu     v1, 0(v0)
    sw      at, 4(t7)
    addu    t1, t1, s6
    sw      v1, 12(t7)
    addiu   v0, v0, 4
    beqz    s3, .next
    addu    at, t2, s2
    lw      v1, 0(at)
    lw      at, 4(at)
    sw      v1, 16(t7)
    sw      at, 20(t7)
.next:
    move    t2, t3
    move    t3, t4
    move    t4, t5
    swc2    22, 8(t7)
    addiu   t7, t7, CORNER_BYTES
    addiu   t0, t0, -1
    bnez    t0, .corner
    addu    s6, a0, s5              ; the places on the texture, for `draw_odd`

    lw      at, 4(sp)
    beqz    at, .draw
    jal     split_face
    j       .done
.draw:
    jal     draw_corners
.done:
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra
.lamps:
    lw      t6, base                ; its place is found in `at`, so it comes first
    addu    at, t2, gp
    lw      v1, 0(at)
    addu    v1, v1, t6
    mtc2    v1, 9
    srl     v1, v1, 16
    mtc2    v1, 10
    lw      t6, base+4
    addu    at, t2, gp
    lw      v1, 4(at)
    addu    v1, v1, t6
    mtc2    v1, 11
    lw      v1, 0(t2)
    lw      at, 4(t2)
    dcpl
    j       .lit

; Finds the place in the table for the s4 corners at t1 to t4, by their mean depth: s3.
; Changes t5 to t7 and at.
find_depth:
    lhu     t5, 4(t1)
    lhu     t6, 4(t2)
    lhu     t7, 4(t3)
    addu    t5, t5, t6
    andi    at, s4, 4
    beqz    at, .three
    lhu     t6, 4(t4)
    addu    t5, t5, t7
    addu    t5, t5, t6
    srl     t5, t5, 8
    j       .found
.three:
    addu    t5, t5, t7
    sll     at, t5, 2               ; 341 of 65536, as `faces.rs` has it
    addu    at, at, t5
    sll     at, at, 2
    addu    t5, t5, at
    sll     at, at, 4
    addu    t5, t5, at
    srl     t5, t5, 16
.found:
    sll     t5, t5, 2
    addu    s3, t5, a3
    lw      at, mix
    beqz    at, .covers
    addiu   s3, s3, -4              ; in front of all that is as deep
.covers:
    jr      ra

; Draws the s4 corners in CORNERS, of which s7 has what is odd about any. Changes s4.
draw_corners:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t1, CORNERS
    addiu   t2, t1, CORNER_BYTES
    addiu   t3, t2, CORNER_BYTES
    addiu   t4, t3, CORNER_BYTES
    jal     find_depth
    andi    t0, s7, NEAR|BESIDE
    bnez    t0, .cut
    jal     fade
    li      t1, CORNERS
    addiu   t2, t1, CORNER_BYTES
    addiu   t3, t2, CORNER_BYTES
    addiu   t4, t3, CORNER_BYTES
    andi    t0, s4, 4
    jal     draw_odd
    j       .done

    ; What is left of it is drawn as triangles around its first corner.
.cut:
    jal     cut_face
    addiu   s4, s4, -2
    blez    s4, .done
    addiu   s4, s4, 2
    jal     fade
    addiu   s4, s4, -2
    li      t1, CORNERS
    addiu   t2, t1, CORNER_BYTES
.fan:
    addiu   t3, t2, CORNER_BYTES
    lwc2    12, 0(t1)
    lwc2    13, 0(t2)
    lwc2    14, 0(t3)
    nclip
    lw      t0, around              ; s8 is something else in `near.s`
    mfc2    at, 24
    xor     at, at, t0
    blez    at, .away
    li      t0, 0
    jal     draw_odd
.away:
    move    t2, t3
    addiu   s4, s4, -1
    bnez    s4, .fan
.done:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Mixes the backdrop into the colours of the s4 corners. A texture is made darker by its
; colours, and then gets the light of the fog on top.
fade:
    andi    at, s7, FOG
    bnez    at, .fog
    jr      ra
.fog:
    la      t0, fog_color
    beqz    s5, .colors
    ctc2    zero, 21
    ctc2    zero, 22
    ctc2    zero, 23
    j       .own
.colors:
    ctc2    zero, 21                ; what is added has nothing to add when it is gone
    ctc2    zero, 22
    ctc2    zero, 23
    lw      v0, mix
    addiu   v0, v0, -2
    beqz    v0, .own
    lw      v0, 0(t0)
    lw      v1, 4(t0)
    lw      at, 8(t0)
    ctc2    v0, 21
    ctc2    v1, 22
    ctc2    at, 23
.own:
    lw      t2, fog_from
    lw      t3, fog_to
    lw      t4, fog_slope
    li      t1, CORNERS
    move    t5, s4
.corner:
    lhu     v0, 4(t1)
    lwc2    6, 8(t1)
    slt     at, v0, t3
    subu    v0, v0, t2
    beqz    at, .all
    bgtz    v0, .some
    li      v0, 0
    j       .much
.all:
    li      v0, 4096
    j       .much
.some:
    mult    v0, t4
    mflo    v0
    srl     v0, v0, 16
.much:
    mtc2    v0, 8
    sw      v0, 4(t1)
    addiu   t5, t5, -1
    dpcs
    swc2    22, 8(t1)
    addiu   t1, t1, CORNER_BYTES
    bnez    t5, .corner
    bnez    s5, .glow
    jr      ra
.glow:
    lw      t1, mix
    lw      v0, GLOW(t0)
    lw      v1, GLOW+4(t0)
    lw      t2, GLOW+8(t0)
    beqz    t1, .whole
    srl     v0, v0, 1               ; half of it to half of a texture
    srl     v1, v1, 1
    srl     t2, t2, 1
.whole:
    ctc2    v0, 21
    ctc2    v1, 22
    ctc2    t2, 23
    li      t1, CORNERS
    move    t5, s4
    mtc2    zero, 6
.light:
    lwc2    8, 4(t1)
    addiu   t5, t5, -1
    dpcs
    swc2    22, 4(t1)
    addiu   t1, t1, CORNER_BYTES
    bnez    t5, .light
    jr      ra

; Adds a triangle to the list, or four corners if t0 is not 0. t1 to t4 are the corners.
; The writers are made by `faces.rs`, and named after the command that they write. What is
; written first is drawn last.
draw_odd:
    sltu    at, t8, a2
    beqz    at, .room
    jr      ra
.room:
    move    t7, ra
    beqz    s5, .colors
    andi    at, s7, FOG
    beqz    at, .texture
    lw      at, mix
    addiu   at, at, -2
    beqz    at, .texture            ; the light is there already
    bnez    t0, .light
    jal     odd_36
    j       .texture
.light:
    jal     odd_3e
.texture:
    bnez    t0, .textures
    jal     odd_34
    jr      t7
.textures:
    jal     odd_3c
    jr      t7
.colors:
    lw      at, mix
    bnez    at, .mixed
    bnez    t0, .four
    jal     odd_30
    jr      t7
.four:
    jal     odd_38
    jr      t7
.mixed:
    bnez    t0, .quad
    jal     odd_32
    jr      t7
.quad:
    jal     odd_3a
    jr      t7

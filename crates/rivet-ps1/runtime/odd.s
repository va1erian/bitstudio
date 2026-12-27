; Faces about which something is odd: corners that are too near or too far beside the
; picture, or in the fog. What is odd about a point is above its depth, in the upper half
; of the word (`hal_mesh`). `rivet-raster` does the same in `face.rs`, with the same numbers.

NEAR = 1                ; too near for the second processor, or behind the camera
FAR = 2                 ; too far for it
BESIDE = 4              ; too far beside the picture for the drawing chip
FOG = 8                 ; in the fog
AWAY = 16               ; behind it

; The corners of the face, in the fast memory behind the points: the place on the screen,
; the depth, the colour, and the place on the texture. Once they are faded, the light of the
; fog is where the depth was.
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

; Finds out which depths are ordinary: from `near` on, and as many as `range`.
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

; Draws a face that is odd. at has what is about any of its corners, t0 what is about all
; of them. t2 to t5 are where its points are seen and t6, t7, v0 and v1 their depths. t1 is
; the number of corners, where the places on the texture are in the face (or 0) in the
; second byte, and the step from one colour to the next in the third.
;
; Keeps a0, a1, a3, t8, t9 and s0 to s2.
odd_face:
    andi    t0, t0, NEAR|AWAY
    bnez    t0, .none
    andi    t0, at, FAR
    bnez    t0, .none
    andi    t0, at, NEAR|BESIDE     ; those are only known to look here when they are cut
    bnez    t0, .begin
    mfc2    t0, 24
    bgtz    t0, .begin
.none:
    jr      ra
.begin:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    move    s7, at
    andi    s4, t1, 255
    srl     s5, t1, 8
    andi    s5, s5, 255
    srl     s6, t1, 16

    ; The place in the table, by the mean depth.
    andi    t6, t6, $FFFF
    andi    t7, t7, $FFFF
    addu    t6, t6, t7
    andi    v0, v0, $FFFF
    addu    t6, t6, v0
    andi    at, s4, 4
    beqz    at, .three
    andi    v1, v1, $FFFF
    addu    t6, t6, v1
    srl     t6, t6, 8
    j       .found
.three:
    sll     at, t6, 2
    addu    at, at, t6
    sll     t6, t6, 4
    addu    t6, t6, at
    srl     t6, t6, 12
.found:
    sll     t6, t6, 2
    addu    s3, t6, a3

    lwc2    0, 8(a0)
    lwc2    1, 12(a0)
    li      t7, CORNERS
    addiu   t1, a0, 16
    addu    v0, a0, s5
    move    t0, s4
.corner:
    lwc2    6, 0(t1)
    lw      v1, 0(t2)
    lw      at, 4(t2)
    nccs
    sw      v1, 0(t7)
    andi    at, at, $FFFF
    lhu     v1, 0(v0)
    sw      at, 4(t7)
    addu    t1, t1, s6
    sw      v1, 12(t7)
    addiu   v0, v0, 4
    move    t2, t3
    move    t3, t4
    move    t4, t5
    swc2    22, 8(t7)
    addiu   t7, t7, 16
    addiu   t0, t0, -1
    bnez    t0, .corner
    addu    s6, a0, s5              ; the places on the texture, for `draw_odd`

    andi    t0, s7, NEAR|BESIDE
    bnez    t0, .cut
    jal     fade
    li      t1, CORNERS
    addiu   t2, t1, 16
    addiu   t3, t1, 32
    addiu   t4, t1, 48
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
    addiu   t2, t1, 16
.fan:
    addiu   t3, t2, 16
    lwc2    12, 0(t1)
    lwc2    13, 0(t2)
    lwc2    14, 0(t3)
    nclip
    mfc2    at, 24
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
    lw      v0, 4(t1)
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
    addiu   t1, t1, 16
    bnez    t5, .corner
    bnez    s5, .glow
    jr      ra
.glow:
    lw      v0, GLOW(t0)
    lw      v1, GLOW+4(t0)
    lw      at, GLOW+8(t0)
    ctc2    v0, 21
    ctc2    v1, 22
    ctc2    at, 23
    li      t1, CORNERS
    move    t5, s4
    mtc2    zero, 6
.light:
    lwc2    8, 4(t1)
    addiu   t5, t5, -1
    dpcs
    swc2    22, 4(t1)
    addiu   t1, t1, 16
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
    bnez    t0, .four
    jal     odd_30
    jr      t7
.four:
    jal     odd_38
    jr      t7

; What a mesh is drawn with: how the camera sees it, the light that falls on it, and the fog.
; `microcode/corners.rsp` reads it.

MOST_LAMPS = 4
LAMP_ROOM = 12          ; the bytes of a lamp here
BRIGHTEST = $7FFF
GONE_AT = $10000        ; where everything is gone, in parts of a unit

section data
lens:   dw 256
near:   dw 129          ; what is nearer is not seen, in parts of a unit
side_length: dw 336     ; how much longer than 1 the ways from the edges of what is seen are
end_length: dw 316
light:  dw 0, 0, 0      ; where the light comes from,
light_color: dw 0, 0, 0 ; and 4096 for the most of each part of its colour
shade_color: dw $1000, $1000, $1000
fog_from: dw $FFFF
fog_to: dw GONE_AT
fog_fall: dw -$7FFFFFFF ; how much less clear things are with each step, 16.16
fog_mode: dw modes
lamp_count: dw 0
glows:  dw 0            ; whether there is a second light
section bss
lamps:  ds LAMP_ROOM*MOST_LAMPS ; halves: the place, the reach and the colour
glow:   ds 16           ; where the second light comes from, and its colour
; For the mesh that is drawn.
tints:  ds 12
section text

; HalOp::Lens: a0 is how far away the picture is, in pixels.
hal_lens:
    andi    a0, a0, $FFFF
    sw      a0, lens
    srl     t0, a0, 1
    addiu   t0, t0, 1
    ; The RSP cannot count how large something nearer is.
    sltiu   at, t0, 17
    beqz    at, .near
    li      t0, 17
.near:
    sw      t0, near
    ; A side with one half of the other is not longer than this.
    li      t1, SIDES
    move    t9, ra
    jal     longest
    sw      v0, side_length
    li      t1, ENDS
    jal     longest
    sw      v0, end_length
    jr      t9
longest:
    slt     at, a0, t1
    move    t2, t1
    move    t3, a0
    bnez    at, .larger
    move    t2, a0
    move    t3, t1
.larger:
    srl     t3, t3, 1
    addu    v0, t2, t3
    jr      ra

; HalOp::Light: a0 to a2 are where it comes from, a3 its colour, and 0(sp) that of the shade.
hal_light:
    move    t9, ra
    la      t0, light
    sll     a0, a0, 16
    sra     a0, a0, 16
    sll     a1, a1, 16
    sra     a1, a1, 16
    sll     a2, a2, 16
    sra     a2, a2, 16
    sw      a0, 0(t0)
    sw      a1, 4(t0)
    sw      a2, 8(t0)
    move    a0, a3
    la      a1, light_color
    jal     parts
    lw      a0, 0(sp)
    la      a1, shade_color
    jal     parts
    jr      t9

; The three parts of the colour a0, with 4096 for the most of each, to a1. Changes a0 and t0
; to t2.
parts:
    addiu   t2, a1, 12
.part:
    andi    t0, a0, 31
    srl     t1, t0, 4
    addu    t0, t0, t1
    sll     t0, t0, 7
    sw      t0, 0(a1)
    srl     a0, a0, 5
    addiu   a1, a1, 4
    bne     a1, t2, .part
    jr      ra

; HalOp::Fog: from a0 on things take the colour of the backdrop, and at a1 they are gone.
hal_fog:
    andi    a0, a0, $FFFF
    andi    a1, a1, $FFFF
    slt     at, a0, a1
    bnez    at, .right
    addiu   a1, a0, 1
.right:
    sw      a0, fog_from
    sw      a1, fog_to
    subu    t0, a1, a0
    li      t1, $7FFFFFFF           ; 32767 * 16 in 16.16 for the whole way, if that fits
    li      t2, 16
    sltu    at, t0, t2
    bnez    at, .steep
    li      t1, $7FFF0000
    divu    t1, t0
    mflo    t1
    sll     t1, t1, 4
.steep:
    subu    t1, zero, t1
    sw      t1, fog_fall
    la      t0, modes+FOG_MODES
    sw      t0, fog_mode
    jr      ra

; HalOp::Lamp: a0 to a2 are its place as the next mesh sees it, a3 how far it reaches, and
; 0(sp) its colour.
hal_lamp:
    lw      t0, lamp_count
    lw      t3, 0(sp)
    sltiu   at, t0, MOST_LAMPS
    beqz    at, .full
    sll     t1, t0, 2
    sll     t2, t0, 3
    addu    t1, t1, t2
    la      t2, lamps
    addu    t1, t1, t2
    sh      a0, 0(t1)
    sh      a1, 2(t1)
    sh      a2, 4(t1)
    sh      a3, 6(t1)
    sh      t3, 8(t1)
    addiu   t0, t0, 1
    sw      t0, lamp_count
.full:
    jr      ra

; HalOp::Glow: a0 to a2 are where it comes from, and a3 is its colour.
hal_glow:
    la      t0, glow
    sll     a0, a0, 16
    sra     a0, a0, 16
    sll     a1, a1, 16
    sra     a1, a1, 16
    sll     a2, a2, 16
    sra     a2, a2, 16
    sw      a0, 0(t0)
    sw      a1, 4(t0)
    sw      a2, 8(t0)
    sw      a3, 12(t0)
    li      t1, 1
    sw      t1, glows
    jr      ra

; Writes what the mesh is drawn with, and the order for it to `state`. v0 is where it is, or 0
; if there is no room.
write_state:
    addiu   sp, sp, -16
    sw      ra, 0(sp)
    sw      s0, 4(sp)
    lw      s0, last_state
    lw      t1, orders_end
    lw      t0, next_order
    addiu   t0, t0, STATE_ROOM
    sltu    v0, t0, t1
    beqz    v0, .done
    lw      t9, lamp_count
    sll     t0, t9, 4
    addiu   t0, t0, STATE_BYTES
    subu    s0, s0, t0
    subu    t1, t1, t0
    sw      s0, last_state
    sw      t1, orders_end
    lui     t1, ORDER_STATE
    or      t1, t1, t0
    sw      t1, state
    sw      s0, state+4
    ; The turn: two halves in each word.
    la      t8, turn
    lw      t0, 0(t8)
    lw      t1, 4(t8)
    lw      t2, 8(t8)
    lw      t3, 12(t8)
    lw      t4, 16(t8)
    lw      t5, 20(t8)
    sh      t0, 0(s0)
    sh      t1, 2(s0)
    sh      t2, 4(s0)
    sh      zero, 6(s0)
    sh      t3, 8(s0)
    sh      t4, 10(s0)
    sh      t5, 12(s0)
    sh      zero, 14(s0)
    lw      t0, 24(t8)
    lw      t1, 28(t8)
    lw      t2, 32(t8)
    sh      t0, 16(s0)
    sh      t1, 18(s0)
    sh      t2, 20(s0)
    sh      zero, 22(s0)
    ; The place, in 4096ths of a part of a unit.
    lw      t0, 36(t8)
    lw      t1, 40(t8)
    lw      t2, 44(t8)
    sll     t0, t0, 4
    sll     t1, t1, 4
    sll     t2, t2, 4
    sh      t0, 32(s0)
    sh      t1, 34(s0)
    sh      t2, 36(s0)
    srl     t0, t0, 16
    srl     t1, t1, 16
    srl     t2, t2, 16
    sh      t0, 24(s0)
    sh      t1, 26(s0)
    sh      t2, 28(s0)
    sh      zero, 30(s0)
    lw      t0, lens
    lw      t1, behind
    lw      t2, near
    sll     t0, t0, 3
    sh      t0, 38(s0)
    sll     t1, t1, 14              ; a 16th of the way: depths of pixels are exact
    sw      t1, 40(s0)
    sll     t2, t2, 12
    sw      t2, 44(s0)
    ; The light, as the mesh sees where it comes from.
    lw      a0, tint
    la      a1, tints
    jal     parts
    la      a0, light
    addiu   a1, s0, 48
    jal     turn_back
    la      a0, light_color
    addiu   a1, s0, 56
    li      a2, 9                   ; an eighth of the numbers of the RSP is 1
    jal     tinted
    la      a0, shade_color
    addiu   a1, s0, 80
    li      a2, 12
    jal     tinted
    lw      t0, glows
    bnez    t0, .glow
    sw      zero, 64(s0)
    sw      zero, 68(s0)
    sw      zero, 72(s0)
    sw      zero, 76(s0)
.fog:
    sh      zero, 86(s0)
    lw      t0, fog_to
    lw      t1, fog_fall
    sll     t0, t0, 12
    sw      t0, 88(s0)
    sw      t1, 92(s0)
    lw      t0, mirrored
    lw      t9, lamp_count
    sw      t0, 100(s0)
    sw      t9, 96(s0)
    beqz    t9, .written
    jal     write_lamps
.written:
    move    v0, s0
.done:
    lw      ra, 0(sp)
    lw      s0, 4(sp)
    addiu   sp, sp, 16
    jr      ra

    ; Half of the second light falls everywhere, and half where a corner looks to it.
.glow:
    la      a0, glow
    addiu   a1, s0, 64
    jal     turn_back
    lw      a0, glow+12
    la      a1, glow_color
    jal     parts
    la      a0, glow_color
    addiu   a1, s0, 72
    li      a2, 10
    jal     tinted
    la      a0, glow_color
    la      a1, half_glow
    li      a2, 13
    jal     tinted
    lhu     t0, half_glow
    lhu     t1, half_glow+2
    lhu     t2, half_glow+4
    lhu     t3, 80(s0)
    lhu     t4, 82(s0)
    lhu     t5, 84(s0)
    addu    t0, t0, t3
    addu    t1, t1, t4
    addu    t2, t2, t5
    sh      t0, 80(s0)
    sh      t1, 82(s0)
    sh      t2, 84(s0)
    j       .fog
section bss
glow_color: ds 12
half_glow: ds 8
section text

; Where the way at a0, which the camera sees, goes for the mesh: three halves to a1, a little
; longer, as ways have 127 for 1 on the RSP. Changes v0, v1 and t0 to t8.
turn_back:
    la      t8, turn
    lw      t0, 0(a0)
    lw      t1, 4(a0)
    lw      t2, 8(a0)
    li      t7, 3
.column:
    lw      t3, 0(t8)
    lw      t4, 12(t8)
    lw      t5, 24(t8)
    mult    t0, t3
    mflo    t3
    mult    t1, t4
    mflo    t4
    mult    t2, t5
    mflo    t5
    addu    t3, t3, t4
    addu    t3, t3, t5
    sra     t3, t3, 12
    sra     t4, t3, 7
    addu    t3, t3, t4
    sh      t3, 0(a1)
    addiu   t8, t8, 4
    addiu   a1, a1, 2
    addiu   t7, t7, -1
    bnez    t7, .column
    sh      zero, 0(a1)
    jr      ra

; The three words at a0 times `tints`, a2 bits lower, as halves to a1. Changes at, t0 to t4 and
; t7.
tinted:
    la      t0, tints
    li      t7, 3
    li      t4, BRIGHTEST
.part:
    lw      t1, 0(a0)
    lw      t2, 0(t0)
    mult    t1, t2
    mflo    t1
    srlv    t1, t1, a2
    slt     at, t4, t1
    beqz    at, .fits
    move    t1, t4
.fits:
    sh      t1, 0(a1)
    addiu   a0, a0, 4
    addiu   t0, t0, 4
    addiu   a1, a1, 2
    addiu   t7, t7, -1
    bnez    t7, .part
    jr      ra

; Writes the t9 lamps behind the rest at s0.
write_lamps:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    la      t6, lamps
    addiu   t5, s0, STATE_BYTES
.lamp:
    lh      t0, 0(t6)
    lh      t1, 2(t6)
    lh      t2, 4(t6)
    lhu     t3, 6(t6)
    sll     t0, t0, 1               ; in halves of the parts of a unit
    sll     t1, t1, 1
    sll     t2, t2, 1
    sh      t0, 0(t5)
    sh      t1, 2(t5)
    sh      t2, 4(t5)
    ; 1 through how far it reaches, so that this far away is 1 in 15 bits after the point.
    sltiu   at, t3, 128
    beqz    at, .far
    li      t3, 128
.far:
    li      t0, $40000000
    divu    t0, t3
    mflo    t0
    sh      t0, 14(t5)
    srl     t0, t0, 16
    sh      t0, 6(t5)
    lhu     a0, 8(t6)
    la      a1, glow_color
    jal     parts
    la      a0, glow_color
    addiu   a1, t5, 8
    li      a2, 12
    jal     tinted
    addiu   t6, t6, LAMP_ROOM
    addiu   t5, t5, LAMP_BYTES
    addiu   t9, t9, -1
    bnez    t9, .lamp
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

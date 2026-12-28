; What shines on one mesh alone: lamps, whose light falls on its corners, and a second light
; like the first. `rivet-raster` has the same numbers, and `lamp.rs` says how three lamps are
; worked on at once.

MOST_LAMPS = 4

; The numbers of three lamps, in the fast memory where the corners of odd faces are later.
; They are as the second processor wants its matrices: two in each word.
FALLS = CORNERS
ALONG = 0               ; three halves for each lamp, to multiply a point with
COLORS = 20             ; red of the three, then green, then blue
BEGIN = 40              ; a word for each, how much light is in the middle of the mesh
SQUARE = 52             ; and one to multiply the square of a point with

section data
lamp_count: dw 0
glows:      dw 0        ; whether there is a second light
section bss
lamps:  ds 12*MOST_LAMPS ; halves: the place, the reach and the colour
glow:   ds 16           ; where the second light comes from, and its colour
; How much light is at each point: red with green above it, and blue. What is before belongs
; to no point.
lit:    ds LIT_BYTES+8
base:   ds 8            ; the light on an odd face without lamps, likewise
section text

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
    sw      a0, 0(t0)
    sw      a1, 4(t0)
    sw      a2, 8(t0)
    sw      a3, 12(t0)
    li      t1, 1
    sw      t1, glows
    jr      ra

; Works out how much light of the lamps is at each point of mesh a0, tinted with a1. gp is
; then how much farther on it is than the point as it is seen. Changes the lights.
shine_lamps:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    sll     t0, a0, 2
    la      t1, meshes
    addu    t0, t0, t1
    lw      k0, 0(t0)
    li      s7, FALLS
    la      gp, lit+8
    lw      k1, 8(k0)               ; what the squares of the points lack
    li      s6, 0                   ; the first lamp of three
.three:
    li      s5, 0
.lamp:
    jal     lamp_falls
    addiu   s5, s5, 1
    sltiu   at, s5, 3
    bnez    at, .lamp
    ; The matrices.
    lw      t0, ALONG(s7)
    lw      t1, ALONG+4(s7)
    lw      t2, ALONG+8(s7)
    lw      t3, ALONG+12(s7)
    lw      t4, ALONG+16(s7)
    ctc2    t0, 8
    ctc2    t1, 9
    ctc2    t2, 10
    ctc2    t3, 11
    ctc2    t4, 12
    lw      t0, COLORS(s7)
    lw      t1, COLORS+4(s7)
    lw      t2, COLORS+8(s7)
    lw      t3, COLORS+12(s7)
    lw      t4, COLORS+16(s7)
    ctc2    t0, 16
    ctc2    t1, 17
    ctc2    t2, 18
    ctc2    t3, 19
    ctc2    t4, 20
    lw      t0, BEGIN(s7)
    lw      t1, BEGIN+4(s7)
    lw      t2, BEGIN+8(s7)
    ctc2    t0, 13
    ctc2    t1, 14
    ctc2    t2, 15
    lw      t7, SQUARE(s7)
    lw      t8, SQUARE+4(s7)
    lw      t9, SQUARE+8(s7)
    lw      s1, 4(k0)
    addiu   s0, k0, 16
    move    s3, gp
    sll     t0, s1, 1               ; there are so many threes of points
    addu    s1, s1, t0
    lw      t1, 0(s0)
    lw      t0, 4(s0)
    bnez    s6, .more

; Each turn writes what the one before found. It loads the next point while the second
; processor works, as both take about as long.
.first:
    mtc2    t1, 0
    mtc2    t0, 1
    sra     t0, t0, 16
    mtc2    t0, 8
    sra     v0, v0, 6
    sra     v1, v1, 6
    lights
    sll     v1, v1, 16
    or      v0, v0, v1
    sw      v0, -8(s3)
    sra     v1, at, 6
    sw      v1, -4(s3)
    addiu   s1, s1, -1
    mfc2    v0, 25                  ; waits until it is done
    addiu   s0, s0, 8
    mtc2    t7, 9
    mtc2    t8, 10
    mtc2    t9, 11
    addiu   s3, s3, 8
    nop
    gpl
    lw      t1, 0(s0)
    colors
    lw      t0, 4(s0)
    mfc2    v0, 25
    mfc2    v1, 26
    mfc2    at, 27
    bnez    s1, .first
    sra     v0, v0, 6
    sra     v1, v1, 6
    sll     v1, v1, 16
    or      v0, v0, v1
    sw      v0, -8(s3)
    sra     v1, at, 6
    sw      v1, -4(s3)
    j       .next

; The same for the other lamps, whose light is added.
.more:
    mtc2    t1, 0
    mtc2    t0, 1
    sra     t0, t0, 16
    mtc2    t0, 8
    addiu   s1, s1, -1
    addiu   s0, s0, 8
    lights
    lw      t2, 0(s3)
    mfc2    v0, 25
    addiu   s3, s3, 8
    mtc2    t7, 9
    mtc2    t8, 10
    mtc2    t9, 11
    nop
    nop
    gpl
    lw      t3, -4(s3)
    colors
    lw      t1, 0(s0)
    lw      t0, 4(s0)
    mfc2    v0, 25
    mfc2    v1, 26
    mfc2    at, 27
    sra     v0, v0, 6
    sra     v1, v1, 6
    sll     v1, v1, 16
    addu    v0, v0, v1
    addu    t2, t2, v0
    sra     at, at, 6
    addu    t3, t3, at
    sw      t2, -8(s3)
    sw      t3, -4(s3)
    bnez    s1, .more

.next:
    addiu   s6, s6, 3
    lw      t0, lamp_count
    sltu    at, s6, t0
    bnez    at, .three
    sw      zero, lamp_count
    lw      t0, 0(k0)
    subu    gp, gp, t0
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Writes the numbers of lamp s6+s5 to the place of s5 at s7. a1 is the tint and k1 how many
; bits the squares of the points lack. One that is not there has no colour.
lamp_falls:
    sll     v1, s5, 1
    addu    v1, v1, s7              ; where its colours go
    addu    t0, s6, s5
    lw      t1, lamp_count
    sltu    at, t0, t1
    bnez    at, .there
    sh      zero, COLORS(v1)
    sh      zero, COLORS+6(v1)
    sh      zero, COLORS+12(v1)
    jr      ra
.there:
    sll     t1, t0, 2
    sll     t0, t0, 3
    addu    t0, t0, t1
    la      s4, lamps
    addu    s4, s4, t0
    lh      t0, 0(s4)
    lh      t1, 2(s4)
    lh      t2, 4(s4)
    lhu     t3, 6(s4)
    lui     t4, $8000
    mult    t3, t3
    mflo    t3
    divu    t4, t3
    sra     at, t0, 31              ; all three without their signs
    xor     v0, t0, at
    subu    v0, v0, at
    sra     at, t1, 31
    xor     t5, t1, at
    subu    t5, t5, at
    or      v0, v0, t5
    sra     at, t2, 31
    xor     t5, t2, at
    subu    t5, t5, at
    or      v0, v0, t5
    mflo    t3
    mult    v0, t3
    sll     t8, t3, 14
    li      t4, 8
    mflo    v0
    ; As few bits as possible are lost, so that all numbers fit in 16.
.fit:
    srlv    t5, v0, t4
    addiu   t6, t4, 17
    subu    t6, t6, k1
    srlv    t6, t8, t6
    or      t5, t5, t6
    srl     t5, t5, 15
    beqz    t5, .fits
    addiu   t4, t4, 1
    j       .fit
.fits:
    subu    t6, zero, t6
    sll     t5, s5, 2
    addu    t5, t5, s7
    sw      t6, SQUARE(t5)
    sll     t9, s5, 2
    addu    t9, t9, v1              ; where its three halves go
    mult    t0, t3
    mflo    t6
    srav    t6, t6, t4
    sh      t6, ALONG(t9)
    mult    t0, t6
    mflo    t7
    mult    t1, t3
    mflo    t6
    srav    t6, t6, t4
    sh      t6, ALONG+2(t9)
    mult    t1, t6
    mflo    at
    addu    t7, t7, at
    mult    t2, t3
    mflo    t6
    srav    t6, t6, t4
    sh      t6, ALONG+4(t9)
    mult    t2, t6
    mflo    at
    addu    t7, t7, at
    sra     t7, t7, 11
    li      at, 20
    subu    at, at, t4
    li      t6, 1
    sllv    t6, t6, at
    subu    t6, t6, t7
    sw      t6, BEGIN(t5)
    lhu     t0, 8(s4)
    move    t1, a1
    addiu   t4, t4, -6
    li      t2, 3
.part:
    andi    t5, t0, 31
    srl     t6, t5, 4
    addu    t5, t5, t6
    sll     t5, t5, 7
    andi    t6, t1, 31
    srl     t7, t6, 4
    addu    t6, t6, t7
    sll     t6, t6, 7
    mult    t5, t6
    srl     t0, t0, 5
    srl     t1, t1, 5
    addiu   t2, t2, -1
    mflo    t5
    srl     t5, t5, 12
    sllv    t5, t5, t4
    srl     t5, t5, 8
    srl     at, t5, 15              ; at most $7FFF
    subu    t5, t5, at
    sh      t5, COLORS(v1)
    addiu   v1, v1, 6
    bnez    t2, .part
    jr      ra

; Adds the second light to the first, tinted with a3: half of it from where it comes, and
; half to what is in the shade.
shine_glow:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    la      t0, glow
    lw      t1, 0(t0)
    lw      t2, 4(t0)
    lw      t3, 8(t0)
    sw      zero, glows
    jal     turn_back
    cfc2    t0, 9
    sll     t5, t5, 16
    or      t0, t0, t5
    ctc2    t0, 9
    andi    t6, t6, $FFFF
    sll     t7, t7, 16
    or      t6, t6, t7
    ctc2    t6, 10
    lw      t0, glow+12
    li      t1, 3
.part:
    andi    t5, t0, 31
    srl     t6, t5, 4
    addu    t5, t5, t6
    sll     t5, t5, 7
    andi    t6, a3, 31
    srl     t7, t6, 4
    addu    t6, t6, t7
    sll     t6, t6, 7
    mult    t5, t6
    srl     t0, t0, 5
    srl     a3, a3, 5
    move    t2, t3
    move    t3, t4
    mflo    t4
    srl     t4, t4, 13
    addiu   t1, t1, -1
    bnez    t1, .part
    cfc2    v0, 13
    cfc2    v1, 14
    cfc2    at, 15
    addu    v0, v0, t2
    addu    v1, v1, t3
    addu    at, at, t4
    ctc2    v0, 13
    ctc2    v1, 14
    ctc2    at, 15
    cfc2    v0, 16
    sll     t2, t2, 16
    or      v0, v0, t2
    ctc2    v0, 16
    ctc2    t3, 18
    cfc2    v0, 19
    sll     t4, t4, 16
    or      v0, v0, t4
    ctc2    v0, 19
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

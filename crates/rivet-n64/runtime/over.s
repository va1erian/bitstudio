; Letters and flat pictures over everything: a list for the drawing chip, which it reads after
; what the RSP has made of the meshes. `flat.rs` has the commands that are always the same.

LETTER_BYTES = 40       ; the commands of one,
PICTURE_ROOM = 4096     ; and the most of a picture
WIDTH = 320
HEIGHT = 240
PIECE = 64              ; the rows of a picture that are loaded at once, and its columns if
                        ; two pixels are in a byte
NARROW_PIECE = 32       ; and if not
ADDED = 2               ; how a picture is mixed (`Mix::number`),
SOME_PICTURE = 128      ; in `over_picture`, beside the texture, the mix and the tint
DIMMING = 3             ; and how the first step of what is added is (`flat.rs`)
AS_IT_IS = $04000400    ; a pixel of a texture for each on the screen

section bss
over_next: ds 4         ; where the next command goes,
over_last: ds 4         ; and where there is no more room for the largest picture
over_letters: ds 4      ; whether the last thing was a letter,
over_picture: ds 4      ; or what the last picture was drawn with, if it was one
section text

begin_over:
    lw      t0, frame
    li      t1, ORDERS_BYTES
    addu    t0, t0, t1
    sw      t0, over_next
    li      t1, OVER_BYTES-PICTURE_ROOM
    addu    t0, t0, t1
    sw      t0, over_last
    sw      zero, over_letters
    sw      zero, over_picture
    jr      ra

; The chip tells when all is drawn.
end_over:
    lw      t0, over_next
    lui     t1, $2900
    sw      t1, 0(t0)
    sw      zero, 4(t0)
    addiu   t0, t0, 8
    sw      t0, over_next
    jr      ra

; Copies the words from t1 to t2 to t0, and leaves t0 behind them. Changes t1 and t3.
copy:
    lw      t3, 0(t1)
    sw      t3, 0(t0)
    addiu   t1, t1, 4
    addiu   t0, t0, 4
    bne     t1, t2, copy
    jr      ra

; HalOp::Letter: a0 is the code, a1 and a2 are the place of its upper left corner.
hal_letter:
    andi    a0, a0, $FF
    sll     a1, a1, 16
    sra     a1, a1, 16
    sll     a2, a2, 16
    sra     a2, a2, 16
    addiu   a0, a0, -32
    sltiu   at, a0, 96
    beqz    at, .none
    addiu   t2, a1, 7               ; places go from -7 to the last pixel
    sltiu   at, t2, WIDTH+7
    beqz    at, .none
    addiu   t2, a2, 7
    sltiu   at, t2, HEIGHT+7
    beqz    at, .none
    lw      t0, over_next
    lw      t2, over_last
    sltu    at, t0, t2
    beqz    at, .none
    lw      t1, over_letters
    bnez    t1, .known
    li      t1, 1
    sw      t1, over_letters
    sw      zero, over_picture
    move    t9, ra
    la      t1, letter_head
    la      t2, letter_head_end
    jal     copy
    move    ra, t9
.known:
    ; Its rows are below those of the letters before it.
    lui     t1, $2800
    sw      t1, 0(t0)
    sw      zero, 4(t0)
    lui     t1, $2600
    sw      t1, 8(t0)
    sw      zero, 12(t0)
    sll     t1, a0, 5
    lui     t2, $3400
    or      t2, t2, t1
    sw      t2, 16(t0)
    lui     t2, $0700               ; the tile that loads
    ori     t2, t2, $C000           ; four bytes
    addiu   t1, t1, 7<<2
    or      t2, t2, t1
    sw      t2, 20(t0)
    li      a3, 0                   ; the first column and row of it that are seen
    li      v1, 0
    addiu   t3, a1, 8
    addiu   t4, a2, 8
    bgez    a1, .left
    subu    a3, zero, a1
    li      a1, 0
.left:
    bgez    a2, .top
    subu    v1, zero, a2
    li      a2, 0
.top:
    addiu   t0, t0, 24
    move    t9, ra
    jal     rectangle
    sw      t0, over_next
    jr      t9
.none:
    jr      ra

; A rectangle with a texture from a1, a2 up to t3, t4, whose first pixel is a3, v1 in what was
; loaded, to t0. Moves that on. Changes t1 and t2.
rectangle:
    lui     t1, $2400
    sll     t2, t3, 14
    or      t1, t1, t2
    sll     t2, t4, 2
    or      t1, t1, t2
    sw      t1, 0(t0)
    sll     t1, a1, 14
    sll     t2, a2, 2
    or      t1, t1, t2
    sw      t1, 4(t0)
    sll     t1, a3, 21
    sll     t2, v1, 5
    or      t1, t1, t2
    sw      t1, 8(t0)
    li      t1, AS_IT_IS
    sw      t1, 12(t0)
    addiu   t0, t0, 16
    jr      ra

; HalOp::Picture: a0 is the number of a texture, a1 and a2 are the corner of a part of it and
; a3 its width. On the stack are its height, the place of its corner on the screen, the colour
; that it is tinted with, and how it is mixed (`Mix::number`).
hal_picture:
    addiu   sp, sp, -40
    sw      s0, 0(sp)
    sw      s1, 4(sp)
    sw      s2, 8(sp)
    sw      s3, 12(sp)
    sw      s4, 16(sp)
    sw      s5, 20(sp)
    sw      s6, 24(sp)
    sw      s7, 28(sp)
    sw      ra, 32(sp)
    ; What of it is on the screen: s0 to s3 are its corner and the ends on the texture, and
    ; s4 and s5 its corner on the screen.
    andi    s0, a1, $FF
    andi    s1, a2, $FF
    andi    a3, a3, $FFFF
    addu    s2, s0, a3
    lhu     t0, 42(sp)
    addu    s3, s1, t0
    lh      s4, 46(sp)
    lh      s5, 50(sp)
    bgez    s4, .left
    subu    s0, s0, s4
    li      s4, 0
.left:
    bgez    s5, .top
    subu    s1, s1, s5
    li      s5, 0
.top:
    li      t0, WIDTH
    subu    t0, t0, s4
    addu    t0, t0, s0
    slt     at, t0, s2
    beqz    at, .right
    move    s2, t0
.right:
    li      t0, HEIGHT
    subu    t0, t0, s5
    addu    t0, t0, s1
    slt     at, t0, s3
    beqz    at, .bottom
    move    s3, t0
.bottom:
    slt     at, s0, s2
    beqz    at, .none
    slt     at, s1, s3
    beqz    at, .none
    lw      t0, over_next
    lw      t2, over_last
    sltu    at, t0, t2
    beqz    at, .none
    andi    a0, a0, $FFFF
    sll     a0, a0, 4
    la      t1, pictures
    addu    a0, a0, t1
    lw      t1, 8(a0)
    beqz    t1, .none               ; it is not in this stage
    sw      zero, over_letters
    lw      s6, 12(a0)              ; whether two pixels are in a byte
    ; How it is mixed. What is added comes twice, and first only takes light away.
    lw      s7, 56(sp)
    andi    s7, s7, $FF
    li      t1, ADDED
    bne     s7, t1, .step
    li      s7, DIMMING
.step:
    ; One like the last needs no more than its pieces.
    lw      t1, 52(sp)
    sll     t1, t1, 16
    or      t1, t1, s7
    ori     t1, t1, SOME_PICTURE
    la      t2, pictures
    subu    t2, a0, t2
    sll     t2, t2, 4
    or      t1, t1, t2
    lw      t2, over_picture
    beq     t1, t2, .set
    sw      t1, over_picture
    li      t2, PICTURE_HEAD
    mult    s7, t2
    mflo    t1
    la      t3, picture_heads
    addu    t1, t1, t3
    addu    t2, t2, t1
    jal     copy
    ; The tint, and how bright it is.
    lw      t1, 52(sp)
    li      t2, 0
    li      t3, 3
    li      t4, 0
.part:
    sll     t2, t2, 8
    andi    v0, t1, 31
    sll     v1, v0, 3
    srl     v0, v0, 2
    or      v0, v0, v1
    slt     at, t4, v0
    beqz    at, .darker
    move    t4, v0
.darker:
    or      t2, t2, v0
    srl     t1, t1, 5
    addiu   t3, t3, -1
    bnez    t3, .part
    sll     t2, t2, 8
    or      t2, t2, t4
    lui     t1, $3A00
    sw      t1, 0(t0)
    sw      t2, 4(t0)
    addiu   t0, t0, 8
    ; The commands for its palette and its size, with the addresses of both.
    la      t1, picture_eight
    li      t4, 512
    beqz    s6, .sized
    la      t1, picture_four
    li      t4, 32
.sized:
    addiu   t2, t1, PICTURE_LOAD
    move    v0, t0
    jal     copy
    lw      t1, 4(a0)
    li      t2, DIMMING
    bne     s7, t2, .colors
    addu    t1, t1, t4              ; how bright the colours are comes behind them
.colors:
    sw      t1, PALETTE_WORD(v0)
    lw      t1, 0(a0)
    sw      t1, PIXELS_WORD(v0)
    lw      t1, PIXELS_WORD-4(v0)
    lw      t2, 8(a0)
    addiu   t2, t2, -1
    or      t1, t1, t2
    sw      t1, PIXELS_WORD-4(v0)
.set:
    ; One piece after the other: t5 to t8 are its corner and its ends on the texture.
    move    t6, s1
.row:
    addiu   t8, t6, PIECE
    slt     at, s3, t8
    beqz    at, .rows
    move    t8, s3
.rows:
    move    t5, s0
.piece:
    move    t1, t5
    addiu   t7, t5, NARROW_PIECE
    beqz    s6, .columns
    li      t2, -2                  ; it begins with a whole byte
    and     t1, t1, t2
    addiu   t7, t1, PIECE
.columns:
    slt     at, s2, t7
    beqz    at, .loads
    move    t7, s2
.loads:
    subu    a3, t5, t1
    addiu   t2, t7, -1
    beqz    s6, .bytes
    srl     t1, t1, 1
    srl     t2, t2, 1
.bytes:
    lui     t3, $2800
    sw      t3, 0(t0)
    sw      zero, 4(t0)
    lui     t3, $2600
    sw      t3, 8(t0)
    sw      zero, 12(t0)
    lui     t3, $3400
    sll     t1, t1, 14
    or      t3, t3, t1
    sll     t1, t6, 2
    or      t3, t3, t1
    sw      t3, 16(t0)
    lui     t3, $0700
    sll     t2, t2, 14
    or      t3, t3, t2
    addiu   t1, t8, -1
    sll     t1, t1, 2
    or      t3, t3, t1
    sw      t3, 20(t0)
    addiu   t0, t0, 24
    subu    a1, t5, s0
    addu    a1, a1, s4
    subu    a2, t6, s1
    addu    a2, a2, s5
    subu    t3, t7, t5
    addu    t3, t3, a1
    subu    t4, t8, t6
    addu    t4, t4, a2
    li      v1, 0
    jal     rectangle
    move    t5, t7
    slt     at, t5, s2
    bnez    at, .piece
    move    t6, t8
    slt     at, t6, s3
    bnez    at, .row
    li      t1, DIMMING
    bne     s7, t1, .drawn
    li      s7, ADDED
    j       .step
.drawn:
    sw      t0, over_next
.none:
    lw      s0, 0(sp)
    lw      s1, 4(sp)
    lw      s2, 8(sp)
    lw      s3, 12(sp)
    lw      s4, 16(sp)
    lw      s5, 20(sp)
    lw      s6, 24(sp)
    lw      s7, 28(sp)
    lw      ra, 32(sp)
    addiu   sp, sp, 40
    jr      ra

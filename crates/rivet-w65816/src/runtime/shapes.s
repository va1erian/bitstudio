; Shapes on the canvas (see canvas.s). First come their sides, and then a colour.
;
; `canvas.rs` generates the tables and the two chains. For each column, and one
; more, `canvas_tile` has the offset of its tile, and `canvas_from` and
; `canvas_before` which pixels of that tile are not or are before the column.

; (x0, y0, x1, y1)
rt_canvas_edge:
    ldx #CANVAS_ENDS
    lda.b HAL1
    cmp.b HAL3
    jeq @flat
    bcc @down
    ldy.b HAL3          ; it goes up: exchange its ends
    sta.b HAL3
    sty.b HAL1
    lda.b HAL0
    ldy.b HAL2
    sta.b HAL2
    sty.b HAL0
    ldx #CANVAS_BEGINS
@down:
    stx.b T0
    ; Between its ends a side does not go over the edges if those do not.
    lda #CANVAS_PIXELS
    cmp.b HAL0
    bcc @outside
    cmp.b HAL2
    bcs @inside
@outside:
    sta.w CANVAS_CUT
@inside:
    lda.b HAL1
    cmp.w CANVAS_TOP
    bcs @top
    sta.w CANVAS_TOP
@top:
    asl
    adc.b T0            ; the carry is clear: a row is below 256
    tax                 ; the first row's word
    lda.b HAL3
    cmp.w CANVAS_BOTTOM
    bcc @bottom
    sta.w CANVAS_BOTTOM
@bottom:
    asl
    adc.b T0
    sta.b T0            ; the word behind the last row's
    lda.b HAL3
    sec
    sbc.b HAL1
    tay                 ; rows
    lda.b HAL2
    sec
    sbc.b HAL0
    sta.b T1            ; across
    bpl @positive
    eor #$FFFF
    inc
@positive:
    ; The slope in 1/65536, by long division with digits of 8 bits: whole
    ; pixels in T2, the rest in T3.
    jsr.w divide_by_rows
    sta.b T2
    lda.b T4
    xba
    jsr.w divide_by_rows
    xba
    sta.b T3
    lda.b T4
    xba
    jsr.w divide_by_rows
    ora.b T3
    sta.b T3
    lda.b T1
    bpl @signed
    lda #0
    sec
    sbc.b T3
    sta.b T3
    lda #0
    sbc.b T2
    sta.b T2
@signed:
    phb
    pea #FAR_BANKS
    plb
    plb                 ; data bank $7F for the sides
    ; Half a pixel, to round, and half a row, for the middle of the first one.
    lda.b T2
    cmp #$8000
    ror
    sta.b T5
    lda.b T3
    ror
    clc
    adc #$8000
    tay                 ; the rest stays in Y
    lda.b T5
    adc.b HAL0
    clc
@row:
    sta.w $0000,x
    tya
    adc.b T3            ; the carry is clear: CPX found a lower X
    tay
    lda.w $0000,x
    adc.b T2
    inx
    inx
    cpx.b T0
    bne @row
    plb
@flat:
    rtl

; A / Y, with Y below 256: the quotient in A, the remainder in T4. The result is
; there 16 cycles after the divisor (fullsnes, "SNES Maths Multiply/Divide").
divide_by_rows:
; if sa1
    phx
    tyx
    jsr.w div16         ; leaves Y alone
    stx.b T4
    plx
    rts
; end if
; if no sa1
    sta.l $004204
    sep #$20
    .a8
    tya
    sta.l $004206
    rep #$20
    .a16
    nop
    nop
    nop
    nop
    nop
    nop
    lda.l $004216
    sta.b T4
    lda.l $004214
    rts
; end if

; Moves the sides of the shape to the edges of the canvas where they go over.
cut_canvas_shape:
    stz.w CANVAS_CUT
    ldx #CANVAS_BEGINS
    jsr.w cut_sides
    ldx #CANVAS_ENDS
cut_sides:
    stx.b T0
    lda.w CANVAS_BOTTOM
    asl
    clc
    adc.b T0
    sta.b T1            ; the word behind the last row's
    lda.w CANVAS_TOP
    asl
    adc.b T0
    tax
    phb
    pea #FAR_BANKS
    plb
    plb                 ; data bank $7F for the sides
@row:
    cpx.b T1
    bcs @done
    lda.w $0000,x
    bpl @left
    stz.w $0000,x
    bra @right
@left:
    cmp #CANVAS_PIXELS
    bcc @right
    lda #CANVAS_PIXELS
    sta.w $0000,x
@right:
    inx
    inx
    bra @row
@done:
    plb
    rts

; A pixel has two bits in each of two words. Shapes go over the canvas once for
; the first two planes, and once for the others, but not without need: two planes
; that are empty since the canvas was cleared stay as they are where they get 0.
PATTERN = T0            ; what a word of whole pixels becomes, or changes by
SHAPE_END = T6          ; twice the row behind the last
SHAPE_ROW = HAL3        ; what colours a row
PLANE = HAL4            ; the offset of the planes in a tile
END = T1                ; twice the column behind the last
OFFSET = T2             ; of the first tile in its row
FIRST = T3              ; the pixels of the shape in the first tile,
LAST = HAL1             ; and in the last one
AT = T4                 ; the address of the first tile's row
SPAN = T5               ; bytes to the last tile
CHAIN = HAL2            ; where the tiles between are coloured

; (bits): changes these bits of every pixel in the shape.
rt_flip_canvas:
    ldx #flip_row & $FFFF
    bra canvas_shape

; (colour)
rt_fill_canvas:
    ldx #fill_row & $FFFF
    lda.w CANVAS_USED   ; $0100 and $0200: planes that also need a 0
    ora.b HAL0
    sta.b HAL0
canvas_shape:
    stx.b SHAPE_ROW
    lda.w CANVAS_CUT
    beq @inside
    jsr.w cut_canvas_shape
@inside:
    lda.w CANVAS_BOTTOM
    asl
    sta.b SHAPE_END
    lda.b HAL0
    and #$0103
    beq @others
    stz.b PLANE
    ldx #$0100
    jsr.w shape_planes
@others:
    lda.b HAL0
    and #$020C
    beq @done
    lsr
    lsr
    ldx #16
    stx.b PLANE
    ldx #$0200
    jsr.w shape_planes
@done:
    lda #CANVAS_LINES
    sta.w CANVAS_TOP
    stz.w CANVAS_BOTTOM
    rtl

; Goes over two planes, which X stands for in CANVAS_USED, with the bits in A.
shape_planes:
    and #$0003
    beq @zero
    pha
    txa
    tsb.w CANVAS_USED
    pla
@zero:
    asl
    tax
    lda.l canvas_planes,x
    sta.b PATTERN
    lda.w CANVAS_TOP
    asl
    tay
    phb
    pea #FAR_BANKS
    plb
    plb                 ; data bank $7F for the canvas
    cpy.b SHAPE_END
    bcs shape_done
shape_row:
    lda.w CANVAS_ENDS,y
    asl
    sta.b END
    lda.w CANVAS_BEGINS,y
    asl
    cmp.b END
    bcs next_row
    tax
    lda.l canvas_from,x
    sta.b FIRST
    lda.l canvas_tile,x
    sta.b OFFSET
    tyx
    adc.l canvas_rows,x ; the carry is clear: it begins before it ends
    adc.b PLANE
    sta.b AT
    ldx.b END
    lda.l canvas_before,x
    sta.b LAST
    lda.l canvas_tile,x
    sec
    sbc.b OFFSET
    jmp (SHAPE_ROW)     ; zero: it ends in the tile it begins in

; What is written is ((old ^ colour) & mask) ^ old.
fill_row:
    beq @narrow
    sta.b SPAN
    lsr
    lsr
    lsr
    lsr
    tax
    lda.l fill_chain,x
    sta.b CHAIN
    ldx.b AT
    lda.w $0000,x
    eor.b PATTERN
    and.b FIRST
    eor.w $0000,x
    sta.w $0000,x
    lda.b PATTERN
    jmp (CHAIN)
@narrow:
    ldx.b AT
    lda.b FIRST
    and.b LAST
    bra fill_word
fill_last:              ; the chain ends here
    lda.b AT
    clc
    adc.b SPAN
    tax
    lda.b LAST          ; nothing, if it ends with the tile before
fill_word:
    sta.b LAST
    lda.w $0000,x
    eor.b PATTERN
    and.b LAST
    eor.w $0000,x
    sta.w $0000,x
next_row:
    iny
    iny
    cpy.b SHAPE_END
    bcc shape_row
shape_done:
    plb
    rts

flip_row:
    beq @narrow
    sta.b SPAN
    lsr
    lsr
    lsr
    lsr
    tax
    lda.l flip_chain,x
    sta.b CHAIN
    ldx.b AT
    lda.b PATTERN
    and.b FIRST
    eor.w $0000,x
    sta.w $0000,x
    jmp (CHAIN)
@narrow:
    ldx.b AT
    lda.b FIRST
    and.b LAST
    bra flip_word
flip_last:
    lda.b AT
    clc
    adc.b SPAN
    tax
    lda.b LAST
flip_word:
    and.b PATTERN
    eor.w $0000,x
    sta.w $0000,x
    iny
    iny
    cpy.b SHAPE_END
    jcc shape_row
    plb
    rts

canvas_planes:
    .word $0000, $00FF, $FF00, $FFFF

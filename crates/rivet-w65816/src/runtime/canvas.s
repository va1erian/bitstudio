; The bitmap programs draw into. It is in bank $7F, at CANVAS_RAM, as the tiles
; that will show it, row by row; behind it are the sides of the shape being
; given: for each row where it begins, and then where it ends.
;
; `canvas.rs` generates the constants, `canvas_rows` and the two chains.

; What a blank sends at most: 3584 bytes, or 22 lines (see letters.s). Sprites
; and colours take 5 of the 37 lines before it.
CANVAS_PER_BLANK = 112

; Work RAM is written through its port (fullsnes, "SNES Memory Work RAM Access").
rt_clear_canvas:
    phb
    pea #$0000
    plb
    plb
    lda #CANVAS_RAM
    sta $2181
    lda #$8008          ; fixed source, one register, to $2180
    sta $4300
    lda #zero_byte & $FFFF
    sta $4302
    lda #CANVAS_BYTES
    sta $4305
    sep #$20
    .a8
    lda #$01            ; bank $7F
    sta $2183
    lda #^zero_byte
    sta $4304
    lda #$01
    sta $420B
    rep #$20
    .a16
    plb
    rtl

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
    lda.b HAL1
    cmp.b CANVAS_TOP
    bcs @top
    sta.b CANVAS_TOP
@top:
    asl
    adc.b T0            ; the carry is clear: a row is below 256
    tax                 ; the first row's word
    lda.b HAL3
    cmp.b CANVAS_BOTTOM
    bcc @bottom
    sta.b CANVAS_BOTTOM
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
    pea #$7F7F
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

; (colour). A word holds a row of two planes. T0 is what the first two become,
; T1 the others.
FILL_NEXT = HAL1        ; more scratch: there is only one argument
rt_fill_canvas:
    phb
    pea #$7F7F
    plb
    plb                 ; data bank $7F for the canvas
    lda.b HAL0
    and #$0003
    asl
    tax
    lda.l canvas_planes,x
    sta.b T0
    lda.b HAL0
    and #$000C
    lsr
    tax
    lda.l canvas_planes,x
    sta.b T1
    lda.b CANVAS_BOTTOM
    asl
    sta.b T6
    lda.b CANVAS_TOP
    asl
    cmp.b T6
    jcs fill_done
    tay
fill_row:
    ; From T2 up to before T3, but not over the edges of the canvas.
    lda.w CANVAS_ENDS,y
    jmi fill_next
    cmp #CANVAS_PIXELS
    bcc @ends
    lda #CANVAS_PIXELS
@ends:
    sta.b T3
    lda.w CANVAS_BEGINS,y
    bpl @begins
    lda #0
@begins:
    cmp.b T3
    jcs fill_next
    sta.b T2
    tyx
    and #$FFF8          ; 8 pixels are a tile of 32 bytes
    sta.b FILL_NEXT
    asl
    asl
    clc
    adc.l canvas_rows,x
    sta.b T5            ; the first tile's row
    lda.b T2
    and #$0007
    asl
    tax
    lda.l keep_before,x
    sta.b T4
    lda.b T2
    eor.b T3
    cmp #8
    bcs @wide
    lda.b T3            ; it ends in the tile it begins in
    and #$0007
    asl
    tax
    lda.l keep_from,x
    ora.b T4
    sta.b T4
    ldx.b T5
    bra fill_end
@wide:
    ldx.b T5
    lda.w $0000,x
    eor.b T0
    and.b T4
    eor.b T0
    sta.w $0000,x
    lda.w $0010,x
    eor.b T1
    and.b T4
    eor.b T1
    sta.w $0010,x
    ; Twice the tiles from the first to the last.
    lda.b T3
    and #$FFF8
    sec
    sbc.b FILL_NEXT
    lsr
    lsr
    cmp #2
    beq fill_last
    tax
    lda.l chain_low-2,x
    sta.b T4
    lda.l chain_high-2,x
    sta.b FILL_NEXT
    ldx.b T5
    lda.b T0
    jmp (T4)
canvas_middle:          ; the first chain ends here
    lda.b T1
    jmp (FILL_NEXT)
canvas_end:             ; and the second one here
fill_last:
    lda.b T3
    and #$0007
    beq fill_next
    asl
    tax
    lda.l keep_from,x
    sta.b T4
    lda.b T3
    and #$FFF8
    asl
    asl
    tyx
    clc
    adc.l canvas_rows,x
    tax
fill_end:               ; colours a tile's row at X, except the pixels in T4
    lda.w $0000,x
    eor.b T0
    and.b T4
    eor.b T0
    sta.w $0000,x
    lda.w $0010,x
    eor.b T1
    and.b T4
    eor.b T1
    sta.w $0010,x
fill_next:
    iny
    iny
    cpy.b T6
    jne fill_row
fill_done:
    lda #CANVAS_LINES
    sta.b CANVAS_TOP
    stz.b CANVAS_BOTTOM
    plb
    rtl

canvas_planes:
    .word $0000, $00FF, $FF00, $FFFF
keep_before:            ; the pixels before the first one
    .word $0000, $8080, $C0C0, $E0E0, $F0F0, $F8F8, $FCFC, $FEFE
keep_from:              ; and those from the end on
    .word $FFFF, $7F7F, $3F3F, $1F1F, $0F0F, $0707, $0303, $0101

; (layer, x, y)
rt_show_canvas:
    lda.b HAL0
    sta.w CANVAS_LAYER
    lda.b HAL1
    sta.w CANVAS_X
    lda.b HAL2
    sta.w CANVAS_Y
    lda #CANVAS_TILES
    sta.w CANVAS_WAITS
    rtl

rt_canvas_left:
    lda.w CANVAS_WAITS
    rtl

; Sends the next tiles of the canvas to the set that is not on the screen,
; unless that one is still on it (see place_canvas) or letters go up in this
; blank. The data bank is 0.
upload_canvas:
    lda.l $7E0000+CANVAS_WAITS
    beq @none
    tax
    lda.l $7E0000+CANVAS_ROWS
    ora.l $7E0000+CANVAS_ROWS+2
    ora.l $7E0000+LETTERS_TO
    bne @none
    lda #CANVAS_TILES   ; how many are there already
    stx.b T0
    sec
    sbc.b T0
    sta.b T1
    txa
    cmp #CANVAS_PER_BLANK
    bcc @count
    lda #CANVAS_PER_BLANK
@count:
    sta.b T2
    txa
    sec
    sbc.b T2
    sta.l $7E0000+CANVAS_WAITS
    bne @more
    lda #1
    sta.l $7E0000+CANVAS_THERE
@more:
    lda.b T2
    jsr.w times_32
    sta $4305
    lda #$1801          ; two registers, to $2118
    sta $4300
    lda.b T1
    jsr.w times_32
    pha
    clc
    adc #CANVAS_RAM
    sta $4302
    pla
    lsr
    clc
    adc.l $7E0000+CANVAS_SET
    adc #CANVAS_FIRST*16
    sta $2116
    sep #$20
    .a8
    lda #$80
    sta $2115
    lda #$7F
    sta $4304
    lda #$01
    sta $420B
    rep #$20
    .a16
@none:
    rts

; Once all tiles are there, puts them in the cells of the playfield, whose rows
; go up in the next blank, or in several. Until the last of them has, the screen
; shows tiles of the other set, which must not change. The data bank is $7E.
place_canvas:
    ldx.w CANVAS_SHOWN
    lda.b DIRTY,x
    and.w CANVAS_ROWS
    sta.w CANVAS_ROWS
    lda.b DIRTY+2,x
    and.w CANVAS_ROWS+2
    sta.w CANVAS_ROWS+2
    lda.w CANVAS_THERE
    bne @there
    rts
@there:
    stz.w CANVAS_THERE
    lda.w CANVAS_LAYER
    sta.b HAL0
    asl
    asl
    sta.w CANVAS_SHOWN
    lda.w CANVAS_X
    sta.b HAL1
    lda.w CANVAS_Y
    sta.b HAL2
    lda.w CANVAS_SET    ; 16 words a tile
    lsr
    lsr
    lsr
    lsr
    clc
    adc #CANVAS_CELL
    sta.b T1            ; the next cell
    lda.w CANVAS_SET
    eor #CANVAS_TILES*16
    sta.w CANVAS_SET
    lda #CANVAS_LINES/8
    sta.b T2            ; rows left
@row:
    jsr.w cell_offset
    lda.b T1
    clc
    adc #CANVAS_PIXELS/8
    sta.b T3            ; the first cell of the next row
    lda.b T1
@cell:
    sta.w MAP,x
    inx
    inx
    tay
    txa
    and #$003F
    bne @same_screen
    txa                 ; on in the other screen of the map
    sec
    sbc #$0040
    eor #$0800
    tax
@same_screen:
    tya
    inc
    cmp.b T3
    bne @cell
    sta.b T1
    jsr.w mark_row      ; X = twice the row
    lda.l dirty_low,x
    ora.w CANVAS_ROWS
    sta.w CANVAS_ROWS
    lda.l dirty_high,x
    ora.w CANVAS_ROWS+2
    sta.w CANVAS_ROWS+2
    inc.b HAL2
    dec.b T2
    bne @row
    rts

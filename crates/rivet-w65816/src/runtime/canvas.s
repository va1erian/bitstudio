; The bitmap programs draw into. It is in bank $7F, at CANVAS_RAM, as the tiles
; that will show it, row by row; behind it are the sides of the shape being
; given: for each row where it begins, and then where it ends.
;
; `canvas.rs` generates the constants.

; A blank sends CANVAS_PER_BLANK tiles at most: 3584 bytes, or 22 lines (see
; letters.s). Sprites and colours take 5 of the 37 lines before it, and changed
; cells follow.

; Work RAM is written through its port (fullsnes, "SNES Memory Work RAM Access").
rt_clear_canvas:
    stz.w CANVAS_USED
; if sa1
    phb
    pea #FAR_BANKS
    plb
    plb
    ldx #CANVAS_BYTES-32
@tile:
    stz.w CANVAS_RAM+0,x
    stz.w CANVAS_RAM+2,x
    stz.w CANVAS_RAM+4,x
    stz.w CANVAS_RAM+6,x
    stz.w CANVAS_RAM+8,x
    stz.w CANVAS_RAM+10,x
    stz.w CANVAS_RAM+12,x
    stz.w CANVAS_RAM+14,x
    stz.w CANVAS_RAM+16,x
    stz.w CANVAS_RAM+18,x
    stz.w CANVAS_RAM+20,x
    stz.w CANVAS_RAM+22,x
    stz.w CANVAS_RAM+24,x
    stz.w CANVAS_RAM+26,x
    stz.w CANVAS_RAM+28,x
    stz.w CANVAS_RAM+30,x
    txa
    sec
    sbc #32
    tax
    bcs @tile
    plb
    rtl
; end if
; if no sa1
    stz.w CANVAS_FREE   ; this holds up the interrupt for longer than a blank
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
; end if

; (layer, x, y)
rt_show_canvas:
    ; A picture that is complete but in no cell yet makes way for this one, or the
    ; sets would change places in the middle of it. First nothing more may come.
    stz.w CANVAS_WAITS
    stz.w CANVAS_THERE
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
    bne @left
    lda.w CANVAS_THERE
    beq @left
    ; The last tiles went up during this frame, which can still show them.
    jsr.w place_canvas
    lda #0
@left:
    rtl

; Called by the interrupt in a frame that is late: the canvas goes on. The program
; is in the middle of its work, so all but A must stay.
send_canvas_meanwhile:
    phx
    phy
    phb
    pei (T0)
    pei (T1)
    pei (T2)
    pea #$0000
    plb
    plb
    jsr.w upload_canvas
    pla
    sta.b T2
    pla
    sta.b T1
    pla
    sta.b T0
    plb
    ply
    plx
    rts

; Sends the next tiles of the canvas to the set that is not on the screen,
; unless that one is still on it (see place_canvas) or letters go up in this
; blank. The data bank is 0.
upload_canvas:
    lda.l WORK+CANVAS_WAITS
    beq @none
    tax
    lda.l WORK+CANVAS_ROWS
    ora.l WORK+CANVAS_ROWS+2
    ora.l WORK+LETTERS_TO
    bne @none
    lda #CANVAS_TILES   ; how many are there already
    stx.b T0
    sec
    sbc.b T0
    sta.b T1
; if streams
    lda.l WORK+STREAM_LEAVES
    beq @none           ; frames of sprites took all of it
    sta.b T2
    txa
    cmp.b T2
    bcc @count
    lda.b T2
; end if
; if no streams
    txa
    cmp #CANVAS_PER_BLANK
    bcc @count
    lda #CANVAS_PER_BLANK
; end if
@count:
    sta.b T2
    txa
    sec
    sbc.b T2
    sta.l WORK+CANVAS_WAITS
    bne @more
    lda #1
    sta.l WORK+CANVAS_THERE
@more:
    lda.b T2
    jsr.w times_32
    sta $4375
    lda #$1801          ; two registers, to $2118
    sta $4370
    lda.b T1
    jsr.w times_32
    pha
    clc
    adc #CANVAS_RAM
    sta $4372
    pla
    lsr
    clc
    adc.l WORK+CANVAS_SET
    adc #CANVAS_FIRST*16
    sta $2116
    sep #$20
    .a8
    lda #$80
    sta $2115
    lda #^FAR
    sta $4374
    lda #$80            ; channel 7: a frame may be using channel 0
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
    lda.w CELLS_END     ; a list may have older values for the cells below
    beq @no_list
    jsr.w drop_list
@no_list:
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
; if letter layer
    lda.b HAL0
    beq @no_letters
    lda #CANVAS_PIXELS/8
    ldy #0              ; to the right
    jsr.w uncover_line
@no_letters:
; end if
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

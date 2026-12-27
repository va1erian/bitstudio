; if letter layer
; The layer of the letters: BG3, which programs know nothing of. Only in programs whose
; letters go to the front layer and have at most three colours.
;
; In mode 1 with bit 3 of $2105, the cells of BG3 that are over sprites are over
; everything (fullsnes, "SNES PPU Video Modes" and "BG Priority"), as the front layer's
; letters are. So a letter put in a cell of the front layer goes into the same cell of
; this one, and the front layer's becomes blank. Never do both have something there. BG3
; scrolls as the front layer does.
;
; Its tiles have two planes. A cell with a letter is a tile number and the bit for over
; sprites; bit 12 tells it from all others, which have the palettes 4 to 7, but for those
; with tile 0, which is blank everywhere.
;
; At LETTER_MAP in bank $7F is a copy of its map, in the order of MAP. What changed goes
; up in whole rows, those that wait longest first: ROW_QUEUE is a ring of rows, twice the
; number of each, and ROW_LISTED has a word for each row that is in it.
FRONT_LETTERS = $7F0000+LETTER_MAP-$1000 ; by the offsets of the front layer in MAP
ROW_LISTED = $7F0000+LETTER_MAP+$1000
ROW_QUEUE = ROW_LISTED+64
QUEUE_FIRST = ROW_QUEUE+128 ; offsets in the ring: the first row,
QUEUE_END = QUEUE_FIRST+2   ; and behind the last
QUEUE_LATE = QUEUE_FIRST+4  ; nonzero if the blank before had no time for all of it

; Cell HAL3 comes to offset X, row Y/2, of the front layer: puts it in the layer of the
; letters if it is one, and leaves HAL3 as what the front layer has there.
split_cell:
    lda.b HAL3
    bit #$13FF          ; tile 0 is blank, also over sprites
    beq @other
    bit #$1000
    bne @other
    cmp.l FRONT_LETTERS,x
    beq @known
    pha
    lda.l FRONT_LETTERS,x
    bne @replaced
    inc.w LETTER_CELLS
    stz.w LETTERS_NONE
@replaced:
    pla
    sta.l FRONT_LETTERS,x
    jsr.w list_row
@known:
    stz.b HAL3
    rts
@other:
    lda.l FRONT_LETTERS,x
    bne uncover_cell
    rts

; Takes the letter at offset X, row Y/2, away.
uncover_cell:
    lda #0
    sta.l FRONT_LETTERS,x
    dec.w LETTER_CELLS
    bne list_row
    lda #$1000
    sta.w LETTERS_NONE
; Puts row Y/2 into the queue. X and Y stay.
list_row:
    phx
    tyx
    lda.l ROW_LISTED,x
    bne @listed
    inc
    sta.l ROW_LISTED,x
    lda.l QUEUE_END
    tax
    tya
    sta.l ROW_QUEUE,x
    txa
    inc
    inc
    and #$007E
    sta.l QUEUE_END
@listed:
    plx
    rts

; Takes the letters out of A cells of the front layer from offset X on, in row HAL2:
; down if bit 1 of Y is set, else to the right. X and Y stay.
uncover_line:
    sta.b T4
    lda.w LETTER_CELLS
    bne @some
    rts
@some:
    phx
    phy
    tya
    and #$0002
    sta.b T5
    lda.b HAL2
    and #$001F
    asl
    tay
@cell:
    lda.l FRONT_LETTERS,x
    beq @next
    jsr.w uncover_cell
@next:
    lda.b T5
    bne @down
    inx
    inx
    txa
    and #$003F
    bne @on
    txa                 ; on in the other screen of the map
    sec
    sbc #$0040
    eor #$0800
    tax
    bra @on
@down:
    txa
    clc
    adc #$0040
    tax
    iny
    iny
    cpy #64
    bne @on
    txa                 ; on at the top
    sec
    sbc #$0800
    tax
    ldy #0
@on:
    dec.b T4
    bne @cell
    ply
    plx
    rts

; In the blank, A 8 bits wide, data bank 0: the backdrop and the colours of letters.
upload_letter_colours:
    .a8
    stz $2121
    lda.l $7E0000+CGSHADOW
    sta $2122
    lda.l $7E0000+CGSHADOW+1
    sta $2122
    lda.l $7E0000+CGSHADOW+LETTER_COLOUR_1
    sta $2122
    lda.l $7E0000+CGSHADOW+LETTER_COLOUR_1+1
    sta $2122
    lda.l $7E0000+CGSHADOW+LETTER_COLOUR_2
    sta $2122
    lda.l $7E0000+CGSHADOW+LETTER_COLOUR_2+1
    sta $2122
    lda.l $7E0000+CGSHADOW+LETTER_COLOUR_3
    sta $2122
    lda.l $7E0000+CGSHADOW+LETTER_COLOUR_3+1
    sta $2122
    rts
    .a16

; The rows of all layers: those of the letters first, so that a text and its window come
; and go together. But if the blank before was too short for them, the others go first in
; this one, so that neither can hold up the other for ever.
upload_all_rows:
    lda.l QUEUE_LATE
    bne @others_first
    jsr.w upload_letter_rows
    jmp upload_rows
@others_first:
    jsr.w upload_rows
    jsr.w upload_letter_rows
    lda #0
    sta.l QUEUE_LATE
    rts

; The rows of the queue, for as long as the blank lasts: as in `upload_rows`, a row is
; started up to a certain line. This is one line less, as it takes a little longer.
upload_letter_rows:
    lda.l QUEUE_FIRST
    cmp.l QUEUE_END
    bne @some
    rts
@some:
    sta.b T0
    sep #$20
    .a8
    lda #$80
    sta $2115
    rep #$20
    .a16
    lda #$1801          ; two registers, to $2118
    sta $4300
; if lines
    lda.l $7E0000+HDMA_ON
    tay                 ; STY $420B starts channel 0 and keeps HDMA on
; end if
; if no lines
    ldy #$0001          ; STY $420B starts channel 0 and leaves HDMA off
; end if
@row:
    sep #$20
    .a8
    lda $213F           ; reset the counter's byte toggle
    lda $2137           ; latch it
    lda $213D           ; the line, low byte
    sec
    sbc #225
    cmp #34             ; lines 225 to 258
    bcs @tested
    lda $4212           ; lines 0 to 2 look like 256 to 258: not in the blank
    eor #$80
    asl
@tested:
    lda #$7F
    sta $4304
    rep #$20
    .a16
    bcs @late
    ldx.b T0
    lda.l ROW_QUEUE,x
    tax
    lda #0
    sta.l ROW_LISTED,x
    lda.l row_shadow,x  ; $2800 and on, as if it were the back layer
    clc
    adc #(LETTER_MAP-$2800) & $FFFF
    sta $4302
    lda.l row_vram,x    ; $4800 and on
    eor #$1000
    sta $2116
    lda #64
    sta $4305
    sty $420B
    lda.l row_shadow,x
    clc
    adc #(LETTER_MAP-$2000) & $FFFF ; the second screen
    sta $4302
    lda.l row_vram,x
    eor #$1400
    sta $2116
    lda #64
    sta $4305
    sty $420B
    lda.b T0
    inc
    inc
    and #$007E
    sta.b T0
    cmp.l QUEUE_END
    bne @row
    sta.l QUEUE_FIRST
    rts
@late:                  ; this row and the ones after stay in the queue
    lda.b T0
    sta.l QUEUE_FIRST
    lda #1
    sta.l QUEUE_LATE
    rts
; end if

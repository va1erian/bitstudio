; Letters of their own width. They are drawn into a copy of their tiles in bank
; $7F, at LETTER_RAM, which the vertical blank sends to video memory.
LETTER_RAM = $0000

; A blank sends LETTERS_PER_BLANK tiles at most: 3072 bytes, or 19 lines at 8 master
; cycles a byte and 1364 a line (fullsnes, "DMA Transfers" and "PPU Timings").
; Sprites and colours take 5 of the 37 lines before it, cells what remains.

; (tile, letter, x). A word holds a row of two planes, so its bytes are shifted
; side by side, and a mask removes what went from one into the other.
rt_draw_letter:
    lda.b HAL0
    cmp.w LETTERS_FROM
    bcs @after
    sta.w LETTERS_FROM
@after:
    cmp.w LETTERS_TO
    bcc @before
    inc
    sta.w LETTERS_TO
@before:
    lda.b HAL0
    jsr.w letter_offset
    tay
    lda.b HAL1
    jsr.w letter_offset
    tax
    phb
    pea #$7F7F
    plb
    plb                 ; data bank $7F for the copy
    tya
    clc
    adc #16
    sta.b T0            ; where the first two planes end
    lda.l letter_pictures
    sta.b T1            ; their paper, all the space consists of
    lda.b HAL2
    bmi @cut
    jsr.w draw_right
    lda #LETTER_BYTES
    cmp #32
    bne @done
    tya
    clc
    adc #16
    sta.b T0
    jsr.w draw_right
@done:
    plb
    rtl
@cut:                   ; the letter began in the tile before
    jsr.w draw_left
    lda #LETTER_BYTES
    cmp #32
    bne @done
    tya
    clc
    adc #16
    sta.b T0
    lda.l letter_pictures+16
    sta.b T1
    jsr.w draw_left
    plb
    rtl

; Where number A is among the tiles of letters, or their pictures.
letter_offset:
; if letter layer
    bra times_16        ; they have two planes
; end if
times_32:
    asl
times_16:
    asl
    asl
    asl
    asl
    rts

; Two planes from X on, moved right by HAL2 pixels, over those at Y up to T0.
; What is left of them stays.
draw_right:
    phx
    lda.b HAL2
    asl
    tax
    lda.l right_entry,x
    sta.b T2
    lda.l right_mask,x
    sta.b T3
    eor #$FFFF
    sta.b T4
    plx
right_row:
    lda.l letter_pictures,x
    jmp (T2)
right_7:
    lsr
right_6:
    lsr
right_5:
    lsr
right_4:
    lsr
right_3:
    lsr
right_2:
    lsr
right_1:
    lsr
right_0:
    and.b T3
    sta.b T5
    lda.w LETTER_RAM,y
    and.b T4
    ora.b T5
    sta.w LETTER_RAM,y
    inx
    inx
    iny
    iny
    cpy.b T0
    bne right_row
    rts

; Two planes from X on, moved left by -HAL2 pixels, to Y up to T0, with the
; paper T1 right of them.
draw_left:
    phx
    lda.b HAL2
    eor #$FFFF
    inc
    asl
    tax
    lda.l left_entry,x
    sta.b T2
    lda.l left_mask,x
    sta.b T3
    eor #$FFFF
    and.b T1
    sta.b T4
    plx
left_row:
    lda.l letter_pictures,x
    jmp (T2)
left_7:
    asl
left_6:
    asl
left_5:
    asl
left_4:
    asl
left_3:
    asl
left_2:
    asl
left_1:
    asl
    and.b T3
    ora.b T4
    sta.w LETTER_RAM,y
    inx
    inx
    iny
    iny
    cpy.b T0
    bne left_row
    rts

right_entry:
    .word right_0 & $FFFF, right_1 & $FFFF, right_2 & $FFFF, right_3 & $FFFF
    .word right_4 & $FFFF, right_5 & $FFFF, right_6 & $FFFF, right_7 & $FFFF
right_mask:
    .word $FFFF, $7F7F, $3F3F, $1F1F, $0F0F, $0707, $0303, $0101
left_entry:             ; from 1 on
    .word 0, left_1 & $FFFF, left_2 & $FFFF, left_3 & $FFFF
    .word left_4 & $FFFF, left_5 & $FFFF, left_6 & $FFFF, left_7 & $FFFF
left_mask:
    .word 0, $FEFE, $FCFC, $F8F8, $F0F0, $E0E0, $C0C0, $8080

; Sends the tiles drawn into since the last blank, as one run. Cells must not
; show a tile before it is there: if some remain, LETTERS_LATE keeps the rows
; back. Three blanks are enough for all tiles, so rows go up in every third one
; whatever remains, and no program can stop them for good.
; The second of the three sends the end of the run and not its beginning: a tile
; that is drawn into all the time holds one of the two back, and never both.
; The data bank is 0.
upload_letters:
    lda.l $7E0000+LETTERS_FROM
    sta.b T0
    lda.l $7E0000+LETTERS_TO
    sec
    sbc.b T0
    beq @none
    bcs @some
@none:
    rts
@some:
    cmp #LETTERS_PER_BLANK+1
    bcc @last
    lda.l $7E0000+LETTERS_LATE
    inc
    cmp #3
    bne @wait
    lda #0
@wait:
    sta.l $7E0000+LETTERS_LATE
    cmp #2
    beq @end
    lda.b T0
    clc
    adc #LETTERS_PER_BLANK
    sta.l $7E0000+LETTERS_FROM
    bra @full
@end:
    lda.l $7E0000+LETTERS_TO
    sec
    sbc #LETTERS_PER_BLANK
    sta.l $7E0000+LETTERS_TO
    sta.b T0
@full:
    lda #LETTERS_PER_BLANK
    bra @send
@last:
    tax
    lda #$FFFF
    sta.l $7E0000+LETTERS_FROM
    lda #0
    sta.l $7E0000+LETTERS_TO
    sta.l $7E0000+LETTERS_LATE
    txa
@send:
    jsr.w letter_offset
    sta $4305
    lda #$1801          ; two registers, to $2118
    sta $4300
    lda.b T0
    jsr.w letter_offset
    pha
    clc
    adc #LETTER_RAM
    sta $4302
    pla
    lsr
    clc
    adc #LETTER_VRAM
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
    rts

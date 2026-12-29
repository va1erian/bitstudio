; if spans
; A part of the picture that is seen while the rest is not (docs/architecture.md,
; "Spotlight"). Only in programs that have it.
;
; Window 2 is what is seen: outside of it, layers and sprites are off. Window 1 is what is
; bright. The colour window is what is in just one of them, and there colours are halved
; (jgenesis `snes-core/src/ppu/registers.rs`: `write_w1234sel`, `write_wobjsel`,
; `WindowMaskLogic`, and `snes-core/src/ppu.rs`, `render_scanline`: `in_color_window`).
;
; HDMA channel 6 sends the edges of both windows for each line, and 7 which layers the second
; one hides: on some lines not the front one. A canvas is sent on channel 7, so a program
; cannot have both. As in lines.s the channels run from line 0 on, the one before the picture.
;
; At SPAN_RAM in bank $7F are two of these: 224 times the left and right pixel of window 1
; and the same of window 2, and 224 words with masks. One is shown while the other is written.
SPAN_MASKS = 896        ; where in them the masks are
SPAN_BYTES = 1344       ; how long they are
; What $2123 and $2124 get: the back layer, and in the other two the front layer and that
; of its letters, are hidden outside of window 2.
MASK_ALL = $0CCC
MASK_BACK = $00C0
; A span with its end before its beginning, which has no pixels.
NO_SPAN = $00FF

spans_init:
    sep #$20
    .a8
    lda #$44            ; indirect: four bytes to four registers from $2126 on
    sta.l $004360
    lda #$26
    sta.l $004361
    lda #^span_lists
    sta.l $004364
    lda #$7F
    sta.l $004367
    lda #$41            ; indirect: two bytes to $2123 and $2124
    sta.l $004370
    lda #$23
    sta.l $004371
    lda #^span_lists
    sta.l $004374
    lda #$7F
    sta.l $004377
    lda #$AC            ; sprites outside of window 2, and colours inside of either,
    sta.l $002125
    lda #$08            ; but not of both
    sta.l $00212B
    rep #$20
    .a16
    rts

; (on)
rt_spotlight:
    lda.b HAL0
    and #$00FF
    sta.w SPANS_ON
    rtl

; (window, y, count, from, x, left, right)
rt_spans:
    lda.b HAL2
    jeq @nothing
    sta.w SPANS_WRITTEN
    phb
    pea #$7F7F
    plb
    plb                 ; data bank $7F for the tables
    lda.b HAL0
    and #$00FF
    cmp #1
    beq @bright
    jsr.w fill_masks
    lda #2
    bra @window
@bright:
    lda #0
@window:
    clc
    adc.l $7E0000+SPANS_AT
    adc #SPAN_RAM
    sta.b T0
    lda.b HAL1
    asl
    asl
    adc.b T0
    tay                 ; the first span
    lda.b HAL6
    beq @none
    dec
    sta.b T2            ; the last pixel there can be
    lda.b HAL5
    cmp.b HAL6
    bcs @none
    lda.b HAL3
    beq @same
    asl
    tax                 ; the first width
    lda.b HAL4
    cmp #256
    jcs wide_spans
    jsr.w free_spans
    jmp near_spans
@none:
    lda #NO_SPAN
    bra @fill
@same:
    sep #$20
    .a8
    lda.b T2
    xba
    lda.b HAL5
    rep #$20
    .a16
@fill:
    tyx
    sta.b T0
    lda.b HAL2
    lsr
    lsr
    lsr
    tay
    lda.b HAL2
    and #$0007
    sta.b T1
    lda.b T0
    cpy #$0000
    beq @rest
@eight:
    sta.w 0,x
    sta.w 4,x
    sta.w 8,x
    sta.w 12,x
    sta.w 16,x
    sta.w 20,x
    sta.w 24,x
    sta.w 28,x
    txa
    clc
    adc #32
    tax
    lda.b T0
    dey
    bne @eight
@rest:
    ldy.b T1
    beq @filled
@one:
    sta.w 0,x
    inx
    inx
    inx
    inx
    dey
    bne @one
@filled:
    plb
@nothing:
    rtl

; Which layers window 2 hides on these lines. The data bank is $7F.
fill_masks:
    lda.b HAL1
    asl
    clc
    adc.l $7E0000+SPANS_AT
    adc #(SPAN_RAM+SPAN_MASKS) & $FFFF
    tax
    lda.b HAL0
    and #$0002
    beq @all
    lda #MASK_BACK
    bra @mask
@all:
    lda #MASK_ALL
@mask:
    sta.b T0
    lda.b HAL2
    and #$0007
    tay
    beq @eights
    lda.b T0
@one:
    sta.w 0,x
    inx
    inx
    dey
    bne @one
@eights:
    lda.b HAL2
    lsr
    lsr
    lsr
    tay
    beq @filled
@eight:
    lda.b T0
    sta.w 0,x
    sta.w 2,x
    sta.w 4,x
    sta.w 6,x
    sta.w 8,x
    sta.w 10,x
    sta.w 12,x
    sta.w 14,x
    txa
    clc
    adc #16
    tax
    dey
    bne @eight
@filled:
    rts

; Most spans go as far as the picture does. Then the carry tells all that near_spans has to
; compare, and each sum leaves it as the next one needs it. This does as many of the lines as
; there are fours of them, and leaves X, Y and their number as they are for the rest.
free_spans:
    lda.b HAL5
    jne @leave
    lda.b HAL6
    cmp #256
    jne @leave
    lda.b HAL4
    cmp #2
    jcc @leave
    cmp #255
    jeq @leave
    dec
    dec
    sta.b T0            ; with the carry, less 1: the last pixel is the one before
    inc
    inc
    inc
    sta.b T1            ; without it, 1 more
    lda.b HAL2
    lsr
    lsr
    jeq @leave
    sta.b T3
    asl
    asl
    eor.b HAL2
    sta.b HAL2
    sep #$21
    .a8
@four:
    lda.b T0
    adc.l line_values+0,x
    bcc @right0
    lda #255
    clc
@right0:
    sta.w 1,y
    lda.b T1
    sbc.l line_values+0,x
    bcs @left0
    lda #0
    sec
@left0:
    sta.w 0,y
    lda.b T0
    adc.l line_values+2,x
    bcc @right1
    lda #255
    clc
@right1:
    sta.w 5,y
    lda.b T1
    sbc.l line_values+2,x
    bcs @left1
    lda #0
    sec
@left1:
    sta.w 4,y
    lda.b T0
    adc.l line_values+4,x
    bcc @right2
    lda #255
    clc
@right2:
    sta.w 9,y
    lda.b T1
    sbc.l line_values+4,x
    bcs @left2
    lda #0
    sec
@left2:
    sta.w 8,y
    lda.b T0
    adc.l line_values+6,x
    bcc @right3
    lda #255
    clc
@right3:
    sta.w 13,y
    lda.b T1
    sbc.l line_values+6,x
    bcs @left3
    lda #0
    sec
@left3:
    sta.w 12,y
    rep #$20
    .a16
    tya
    clc
    adc #16
    tay
    txa
    adc #8
    tax
    sep #$21
    .a8
    dec.b T3
    jne @four
    rep #$20
    .a16
@leave:
    rts

; Spans around a pixel of the screen, from width X on: everything fits in bytes, and a carry
; tells what is beside the picture. Y is where they go, and their number at most 224.
near_spans:
    lda.b HAL2
    beq @done
    sep #$20
    .a8
@line:
    lda.b HAL4
    sec
    sbc.l line_values,x
    bcc @first
    cmp.b HAL5
    bcs @left
@first:
    lda.b HAL5
@left:
    sta.w 0,y
    lda.b HAL4
    clc
    adc.l line_values,x
    bcs @last
    dec
    cmp.b T2
    bcc @right
@last:
    lda.b T2
@right:
    sta.w 1,y
    inx
    inx
    iny
    iny
    iny
    iny
    dec.b HAL2
    bne @line
    rep #$20
    .a16
@done:
    plb
    rtl

; The same around a pixel beside the screen. With $4000 more, none of the numbers is negative.
wide_spans:
    lda.b HAL4
    clc
    adc #$4000
    sta.b HAL4
    lda.b HAL5
    clc
    adc #$4000
    sta.b HAL5
    lda.b HAL6
    clc
    adc #$4000
    sta.b HAL6
@line:
    lda.b HAL4
    sec
    sbc.l line_values,x
    cmp.b HAL5
    bcs @left
    lda.b HAL5
@left:
    sta.b T0
    lda.b HAL4
    clc
    adc.l line_values,x
    cmp.b HAL6
    bcc @right
    lda.b HAL6
@right:
    dec
    cmp.b T0
    bcs @some
    lda #NO_SPAN
    bra @store
@some:
    xba
    and #$FF00
    sta.b T1
    lda.b T0
    and #$00FF
    ora.b T1
@store:
    sta.w 0,y
    inx
    inx
    iny
    iny
    iny
    iny
    dec.b HAL2
    bne @line
    plb
    rtl

; In the blank, data bank 0: shows the tables written since the last one, if the windows
; hold. While light is added to everything, nothing is halved.
show_spans:
    lda.l $7E0000+SPANS_WRITTEN
    beq @same
    lda #0
    sta.l $7E0000+SPANS_WRITTEN
    lda.l $7E0000+SPANS_AT
    tax
    eor #SPAN_BYTES
    sta.l $7E0000+SPANS_AT
    lda #span_lists & $FFFF
    cpx #$0000
    beq @lists
    lda #(span_lists+SPAN_LIST_BYTES) & $FFFF
@lists:
    sta $4362
    clc
    adc #MASK_LIST
    sta $4372
@same:
    lda.l $7E0000+HDMA_ON
    and #$3FFF
    tax
    lda.l $7E0000+SPANS_ON
    beq @off
    txa
    ora #$C000
    tax
    lda.l $7E0000+GLOW
    bne @off
    ldy #$7F10          ; $2131: halved, in all layers, sprites and the backdrop,
    bra @colours        ; $2130: in the colour window
@off:
    ldy #$3F00          ; as boot.s has it
@colours:
    txa
    sta.l $7E0000+HDMA_ON
    sty $2130
    lda.l $7E0000+SPANS_ON
    beq @masks
    lda #$0017          ; BG1 to BG3 and sprites
@masks:
    sep #$20
    .a8
    sta $212E
    lda.l $7E0000+HDMA_ON+1
    sta $420C
    rep #$20
    .a16
    rts

; For each of the two: the edges and the masks, each in two parts, as one has at most 127
; lines.
SPAN_LIST_BYTES = 14
MASK_LIST = 7
span_lists:
    .byte $F0
    .word SPAN_RAM+0
    .byte $F0
    .word SPAN_RAM+448
    .byte 0
    .byte $F0
    .word SPAN_RAM+896
    .byte $F0
    .word SPAN_RAM+1120
    .byte 0
    .byte $F0
    .word SPAN_RAM+1344
    .byte $F0
    .word SPAN_RAM+1792
    .byte 0
    .byte $F0
    .word SPAN_RAM+2240
    .byte $F0
    .word SPAN_RAM+2464
    .byte 0
; end if

; if lines
; Lines of the picture with a value of their own (docs/architecture.md, "Lines").
; Only in programs that have values for lines.
;
; HDMA writes the registers between two lines by itself, also while a game is
; late (fullsnes, "SNES DMA and HDMA"). Channel 1 selects colour 0 again on every
; line, 2 sends the colour, and 3 and 4 the scroll of the back and front layer; 5 is
; there in a program with a layer for letters, and does the same as 4 for that.
; They run from line 0, the one before the picture, so the first value is for the
; first line shown. Channel 0 stays with the uploads.
;
; At LINE_RAM in bank $7F are two tables of 224 words for each of the three
; kinds of value: one is shown while the other is written.
LINES_WRITTEN = $231C   ; HDMA channels to present, as bits of the high byte
HDMA_ON = $231E         ; what upload_rows stores at $420B: channel 0 for DMA,
                        ; and in the high byte, for $420C, the HDMA channels
LINE_TABLE = $2320      ; per kind of value: twice the number of the table that
                        ; is not shown

; Channels 1 to LINE_CHANNELS for good; only where their lists are changes.
lines_init:
    ldx #$0000
@channel:
    lda.l line_channels,x
    sta.l $004310,x
    lda.l line_channels+2,x
    sta.l $004312,x
    lda.l line_channels+4,x
    sta.l $004314,x
    lda.l line_channels+6,x
    sta.l $004316,x
    txa
    clc
    adc #16
    tax
    cmp #LINE_CHANNELS*16
    bne @channel
    lda #$0001
    sta.w HDMA_ON
    lda #0
    sta.w LINE_TABLE
    lda #4
    sta.w LINE_TABLE+2
    lda #8
    sta.w LINE_TABLE+4
    rts

; (channel, y, count, from, add)
rt_lines:
    lda.b HAL2
    jeq @nothing
    lda.b HAL0
    asl
    tax
    lda.l line_enable,x
    tsb.w LINES_WRITTEN
    lda.w LINE_TABLE,x
    tax
    lda.b HAL1
    asl
    clc
    adc.l line_tables,x
    tay
    lda.b HAL3
    beq @fill           ; from the zeros
    asl
    tax
    lda.b HAL4
    bne @raise
    txa
    clc
    adc #line_values & $FFFF
    tax
    lda.b HAL2
    asl
    dec
    phb
    mvn ^line_values,$7F
    plb
    rtl
; Lines of one value.
@fill:
    tyx
    lda.b HAL2
    lsr
    lsr
    lsr
    sta.b T0
    lda.b HAL2
    and #$0007
    tay
    beq @fill_eights
@fill_one:
    lda.b HAL4
    sta.l $7F0000,x
    inx
    inx
    dey
    bne @fill_one
@fill_eights:
    ldy.b T0
    beq @filled
@fill_eight:
    lda.b HAL4
    sta.l $7F0000,x
    sta.l $7F0002,x
    sta.l $7F0004,x
    sta.l $7F0006,x
    sta.l $7F0008,x
    sta.l $7F000A,x
    sta.l $7F000C,x
    sta.l $7F000E,x
    txa
    clc
    adc #16
    tax
    dey
    bne @fill_eight
@filled:
    rtl
@raise:
    phb
    pea #$7F7F
    plb
    plb                 ; data bank $7F for the table
    lda.b HAL2
    lsr
    lsr
    lsr
    sta.b T0            ; how often eight lines
    lda.b HAL2
    and #$0007
    beq @eights
    sta.b T1
@one:
    lda.l line_values,x
    clc
    adc.b HAL4
    sta.w 0,y
    inx
    inx
    iny
    iny
    dec.b T1
    bne @one
@eights:
    lda.b T0
    jeq @done
@eight:
    lda.l line_values+0,x
    clc
    adc.b HAL4
    sta.w 0,y
    lda.l line_values+2,x
    clc
    adc.b HAL4
    sta.w 2,y
    lda.l line_values+4,x
    clc
    adc.b HAL4
    sta.w 4,y
    lda.l line_values+6,x
    clc
    adc.b HAL4
    sta.w 6,y
    lda.l line_values+8,x
    clc
    adc.b HAL4
    sta.w 8,y
    lda.l line_values+10,x
    clc
    adc.b HAL4
    sta.w 10,y
    lda.l line_values+12,x
    clc
    adc.b HAL4
    sta.w 12,y
    lda.l line_values+14,x
    clc
    adc.b HAL4
    sta.w 14,y
    txa
    clc
    adc #16
    tax
    tya
    adc #16
    tay
    dec.b T0
    jne @eight
@done:
    plb
@nothing:
    rtl

; In the blank, data bank 0: shows the tables written since the last one. A
; channel starts on its list anew in each frame.
show_lines:
    ldx #4
@kind:
    lda.l $7E0000+LINES_WRITTEN
    and.l line_enable,x
    beq @next
    txa
    asl
    asl
    asl
    tay                 ; the registers of a channel are 16 apart
    lda.l $7E0000+LINE_TABLE,x
    phx
    tax
    lda.l line_lists,x
    sta $4322,y
; if letter layer
    cpy #$0020
    bne @no_letters
    sta $4352           ; the letters go with the front layer
@no_letters:
; end if
    plx
    lda.l $7E0000+LINE_TABLE,x
    eor #$0002
    sta.l $7E0000+LINE_TABLE,x
@next:
    dex
    dex
    bpl @kind
    lda.l $7E0000+LINES_WRITTEN
    ora.l $7E0000+HDMA_ON
    sta.l $7E0000+HDMA_ON
    lda #0
    sta.l $7E0000+LINES_WRITTEN
    sep #$20
    .a8
    lda.l $7E0000+HDMA_ON+1
    sta $420C
    rep #$20
    .a16
    rts

line_enable:            ; HDMA channels of each kind, in the high byte
; if no letter layer
    .word $0600, $0800, $1000
; end if
; if letter layer
    .word $0600, $0800, $3000
; end if

; The registers $43x0 to $43x7 of the channels from 1 on (fullsnes, "SNES DMA and HDMA
; Channel 0..7 Registers"): indirect tables; one byte, or two to one register;
; the register; the list; the bank of the values.
line_channels:
    .byte $40, $21, zero_list & $FF, zero_list >> 8 & $FF, ^zero_list, 0, 0, ^line_zeros
    .res 8
    .byte $42, $22, 0, 0, ^zero_list, 0, 0, $7F
    .res 8
    .byte $42, $0F, 0, 0, ^zero_list, 0, 0, $7F
    .res 8
    .byte $42, $0D, 0, 0, ^zero_list, 0, 0, $7F
    .res 8
; if letter layer
    .byte $42, $11, 0, 0, ^zero_list, 0, 0, $7F
    .res 8
; end if

; A list has its lines in two halves, as a count has 7 bits; bit 7 asks for a
; value on every line.
zero_list:
    .byte $F0
    .word line_zeros & $FFFF
    .byte $F0
    .word line_zeros & $FFFF
    .byte 0
line_zeros:
    .res 112

line_tables:
    .word LINE_RAM, LINE_RAM+448, LINE_RAM+896, LINE_RAM+1344, LINE_RAM+1792, LINE_RAM+2240
line_lists:
    .word line_list_0 & $FFFF, line_list_1 & $FFFF, line_list_2 & $FFFF, line_list_3 & $FFFF, line_list_4 & $FFFF, line_list_5 & $FFFF
line_list_0:
    .byte $F0
    .word LINE_RAM+0
    .byte $F0
    .word LINE_RAM+224
    .byte 0
line_list_1:
    .byte $F0
    .word LINE_RAM+448
    .byte $F0
    .word LINE_RAM+672
    .byte 0
line_list_2:
    .byte $F0
    .word LINE_RAM+896
    .byte $F0
    .word LINE_RAM+1120
    .byte 0
line_list_3:
    .byte $F0
    .word LINE_RAM+1344
    .byte $F0
    .word LINE_RAM+1568
    .byte 0
line_list_4:
    .byte $F0
    .word LINE_RAM+1792
    .byte $F0
    .word LINE_RAM+2016
    .byte 0
line_list_5:
    .byte $F0
    .word LINE_RAM+2240
    .byte $F0
    .word LINE_RAM+2464
    .byte 0
; end if

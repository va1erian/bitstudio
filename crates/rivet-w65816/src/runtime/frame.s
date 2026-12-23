; EndFrame: present what was written, at the next vertical blank.
ROW_BUDGET = 20         ; map rows of 128 bytes uploaded in one blank

rt_end_frame:
    ; Hide the sprites the last frame used and this one does not.
    ldx.b OAM_NEXT
    lda #$E000
    bra @hide_test
@hide:
    sta.w OAM,x
    inx
    inx
    inx
    inx
@hide_test:
    cpx.b OAM_SHOWN
    bcc @hide
    lda.b OAM_NEXT
    sta.b OAM_SHOWN

    lda.b FRAME
@wait:
    cmp.b FRAME
    beq @wait
    lda.b FRAME
    sta.b T6            ; the blank this frame is shown in

    phb
    pea #$0000
    plb
    plb                 ; data bank 0 for the registers
    stz $2102
    lda #$0400          ; one register, to $2104
    sta $4300
    lda #OAM
    sta $4302
    lda #$007E
    sta $4304
    lda #544
    sta $4305
    sep #$20
    .a8
    lda #$01
    sta $420B
    rep #$20
    .a16
    lda.b CG_DIRTY
    beq @colours_done
    jsr.w upload_palette
@colours_done:
    jsr.w upload_scroll
    sep #$20
    .a8
    lda.b BRIGHT
    sta $2100
    rep #$20
    .a16
    jsr.w upload_rows
    jsr.w read_pads
    plb

    stz.b OAM_NEXT
    ldx #30
@clear_high:
    stz.w OAM_HIGH,x
    dex
    dex
    bpl @clear_high

    jsr.w sound_flush
    lda.b T6
    sec
    sbc.b LAST_FRAME
    tax
    lda.b T6
    sta.b LAST_FRAME
    txa
    rtl

; Colours 0-63 as background palettes 0-3 and as sprite palettes 0-3.
upload_palette:
    stz.b CG_DIRTY
    lda #$2200          ; one register, to $2122
    sta $4300
    lda #CGSHADOW
    sta $4302
    sep #$20
    .a8
    lda #$7E
    sta $4304
    lda #$00
    jsr.w palette_half
    lda #$80
    jsr.w palette_half
    rep #$20
    .a16
    rts
    .a8
palette_half:           ; A = first colour
    sta $2121
    ldx #CGSHADOW
    stx $4302
    ldx #128
    stx $4305
    lda #$01
    sta $420B
    rts
    .a16

; BG1 shows layer 1, BG2 layer 0. Each register takes two writes.
upload_scroll:
    sep #$20
    .a8
    lda.b SCROLL+4
    sta $210D
    lda.b SCROLL+5
    sta $210D
    lda.b SCROLL+6
    sta $210E
    lda.b SCROLL+7
    sta $210E
    lda.b SCROLL
    sta $210F
    lda.b SCROLL+1
    sta $210F
    lda.b SCROLL+2
    sta $2110
    lda.b SCROLL+3
    sta $2110
    rep #$20
    .a16
    rts

; Changed rows, the front layer first, at most ROW_BUDGET of them. A row of 64
; cells is 32 words in each of the two screens of the map.
upload_rows:
    sep #$20
    .a8
    lda #$80
    sta $2115
    lda #$7E
    sta $4304
    rep #$20
    .a16
    lda #$1801          ; two registers, to $2118
    sta $4300
    lda #ROW_BUDGET
    sta.b T0
    ldx #4              ; DIRTY offset: layer 1, then layer 0
    jsr.w layer_rows
    ldx #0
layer_rows:
    stz.b T1            ; row number * 2
@word:
    lda.b DIRTY,x
    beq @next_word
    ldy #16
    sta.b T2
@bit:
    lsr.b T2
    bcc @skip
    lda.b T0
    beq @done
    dec.b T0
    jsr.w upload_row
@skip:
    inc.b T1
    inc.b T1
    lda.b T2
    beq @word_done      ; no more bits set in this word
    dey
    bne @bit
@word_done:
    lda.b T1            ; round up to the next group of 16 rows
    dec
    ora #$001F
    inc
    sta.b T1
    bra @advance
@next_word:
    lda.b T1
    clc
    adc #32
    sta.b T1
@advance:
    inx
    inx
    txa
    and #$0003
    bne @word
@done:
    rts

; Sends row T1/2 of the layer of DIRTY word X and clears its bit.
upload_row:
    phx
    txa
    and #$0004
    sta.b T3            ; 0 for layer 0, 4 for layer 1
    lda.b T1
    and #$001E
    tax
    lda.l row_bits,x
    eor #$FFFF
    plx
    phx
    and.b DIRTY,x
    sta.b DIRTY,x
    ; Offset of the row in the shadow map and, halved, in video memory.
    lda.b T1
    asl
    asl
    asl
    asl
    asl
    sta.b T4            ; row * 64 bytes
    lsr
    sta.b T5            ; row * 32 words
    lda.b T3
    beq @back
    lda.b T4
    clc
    adc #MAP + $1000
    sta.b T4
    lda.b T5
    clc
    adc #$4000
    sta.b T5
    bra @send
@back:
    lda.b T4
    clc
    adc #MAP
    sta.b T4
    lda.b T5
    clc
    adc #$4800
    sta.b T5
@send:
    jsr.w send_half
    lda.b T4
    clc
    adc #$0800          ; the second screen
    sta.b T4
    lda.b T5
    clc
    adc #$0400
    sta.b T5
    jsr.w send_half
    plx
    rts
send_half:
    lda.b T5
    sta $2116
    lda.b T4
    sta $4302
    lda #64
    sta $4305
    sep #$20
    .a8
    lda #$01
    sta $420B
    rep #$20
    .a16
    rts

; Reads both pads into the portable bit order. The automatic read has started
; (the sprite upload alone outlasts its delay) but may not have finished.
read_pads:
    sep #$20
    .a8
@busy:
    lda $4212
    and #$01
    bne @busy
    rep #$20
    .a16
    lda $4218
    jsr.w portable_pad
    sta.b PADS
    lda $421A
    jsr.w portable_pad
    sta.b PADS+2
    rts

; A = B Y Select Start Up Down Left Right A X L R 0 0 0 0 (fullsnes, $4218).
portable_pad:
    sta.b T0
    xba
    and #$000F
    asl
    tax
    lda.l direction_bits,x
    sta.b T1
    lda.b T0
    bpl @no_a           ; SNES B is the portable A
    lda #16
    tsb.b T1
@no_a:
    lda.b T0
    bit #$0080          ; SNES A is the portable B
    beq @no_b
    lda #32
    tsb.b T1
@no_b:
    lda.b T0
    bit #$4040          ; Y or X is the portable C
    beq @no_c
    lda #64
    tsb.b T1
@no_c:
    lda.b T0
    bit #$1000
    beq @no_start
    lda #128
    tsb.b T1
@no_start:
    lda.b T1
    rts

; Pad bits up 1, down 2, left 4, right 8 from the nibble up, down, left, right.
direction_bits:
    .word 0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15
row_bits:
    .word $0001, $0002, $0004, $0008, $0010, $0020, $0040, $0080
    .word $0100, $0200, $0400, $0800, $1000, $2000, $4000, $8000

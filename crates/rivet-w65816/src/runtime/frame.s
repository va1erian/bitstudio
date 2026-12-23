; EndFrame: present what was written, at the next vertical blank.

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

; Changed rows, the front layer first, for as long as the blank lasts: a row
; is started only up to line 258 of the 261, so a write is never lost. A row of
; 64 cells is 32 words in each of the two screens of the map. The time is
; short, so the addresses come from tables and X walks them.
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
    ldy #$0001          ; STY $420B starts channel 0 and leaves HDMA off
    ldx #4              ; DIRTY offset: layer 1, then layer 0
    jsr.w layer_rows
    ldx #0
layer_rows:
@word:
    lda.b DIRTY,x
    jeq @advance
    sta.b T2            ; rows still to look at
    stx.b T3
    txa
    asl
    asl
    asl
    asl
    tax                 ; layer * 64 + row * 2
@bit:
    lsr.b T2
    bcc @next
    sep #$20
    .a8
    lda $213F           ; reset the counter's byte toggle
    lda $2137           ; latch it
    lda $213D           ; the line, low byte
    sec
    sbc #225
    cmp #34             ; lines 225 to 258
    rep #$20
    .a16
    jcs @late
    lda.l row_shadow,x
    sta $4302
    lda.l row_vram,x
    sta $2116
    lda #64
    sta $4305
    sty $420B
    lda.l row_shadow,x
    clc
    adc #$0800          ; the second screen
    sta $4302
    lda.l row_vram,x
    ora #$0400
    sta $2116
    lda #64
    sta $4305
    sty $420B
@next:
    inx
    inx
    lda.b T2
    jne @bit
    ldx.b T3
    stz.b DIRTY,x
@advance:
    inx
    inx
    txa
    and #$0003
    jne @word
    rts
@late:                  ; this row and the ones after it stay marked
    txa
    and #$001F
    tax
    lda.l keep_bits,x
    ldx.b T3
    and.b DIRTY,x
    sta.b DIRTY,x
    rts

keep_bits:
    .word $FFFF, $FFFE, $FFFC, $FFF8, $FFF0, $FFE0, $FFC0, $FF80
    .word $FF00, $FE00, $FC00, $F800, $F000, $E000, $C000, $8000

row_shadow:
    .word $2800, $2840, $2880, $28C0, $2900, $2940, $2980, $29C0, $2A00, $2A40, $2A80, $2AC0, $2B00, $2B40, $2B80, $2BC0
    .word $2C00, $2C40, $2C80, $2CC0, $2D00, $2D40, $2D80, $2DC0, $2E00, $2E40, $2E80, $2EC0, $2F00, $2F40, $2F80, $2FC0
    .word $3800, $3840, $3880, $38C0, $3900, $3940, $3980, $39C0, $3A00, $3A40, $3A80, $3AC0, $3B00, $3B40, $3B80, $3BC0
    .word $3C00, $3C40, $3C80, $3CC0, $3D00, $3D40, $3D80, $3DC0, $3E00, $3E40, $3E80, $3EC0, $3F00, $3F40, $3F80, $3FC0
row_vram:
    .word $4800, $4820, $4840, $4860, $4880, $48A0, $48C0, $48E0, $4900, $4920, $4940, $4960, $4980, $49A0, $49C0, $49E0
    .word $4A00, $4A20, $4A40, $4A60, $4A80, $4AA0, $4AC0, $4AE0, $4B00, $4B20, $4B40, $4B60, $4B80, $4BA0, $4BC0, $4BE0
    .word $4000, $4020, $4040, $4060, $4080, $40A0, $40C0, $40E0, $4100, $4120, $4140, $4160, $4180, $41A0, $41C0, $41E0
    .word $4200, $4220, $4240, $4260, $4280, $42A0, $42C0, $42E0, $4300, $4320, $4340, $4360, $4380, $43A0, $43C0, $43E0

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

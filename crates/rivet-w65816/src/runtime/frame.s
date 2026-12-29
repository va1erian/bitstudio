; EndFrame: present what was written, at the next vertical blank.

rt_end_frame:
    stz.w CANVAS_FREE   ; this blank belongs to the frame
    jsr.w drop_full_list
; if pictures
    jsr.w hide_back
; end if
; if streams
    jsr.w send_frames_ahead
; end if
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

    lda #1
    sta.w PADS_MINE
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
; if pictures
    lda.l $7E0000+PICTURE
    beq @playfields
    jsr.w show_picture
    bra @light
@playfields:
; end if
    lda.b CG_DIRTY
    beq @colours_done
    jsr.w upload_palette
@colours_done:
    jsr.w upload_scroll
; if lines
    jsr.w show_lines
; end if
; if spans
    jsr.w show_spans
; end if
@light:
    sep #$20
    .a8
    lda.b BRIGHT
    sta $2100
    lda.l $7E0000+GLOW
    ora #$E0            ; red, green and blue
    sta $2132
    rep #$20
    .a16
; if streams
    lda.l $7E0000+STREAM_BUDGET
    jsr.w send_frames
; end if
; if pictures
    lda.l $7E0000+PICTURE
    cmp #ALL_ROWS
    beq @rows_done      ; all of video memory is the picture's
; end if
    jsr.w upload_canvas
    jsr.w upload_letters
    lda.l $7E0000+LETTERS_LATE
    bne @rows_done
    jsr.w upload_cells
; if no letter layer
    jsr.w upload_rows
; end if
; if letter layer
    jsr.w upload_all_rows
; end if
@rows_done:
    jsr.w read_pads
    plb
    jsr.w take_pads
    jsr.w empty_sent_list
    jsr.w place_canvas
; if streams
    jsr.w streams_next_frame
; end if

    stz.b OAM_NEXT
    ldx #30
@clear_high:
    stz.w OAM_HIGH,x
    dex
    dex
    bpl @clear_high

    ldx.b T6
    txa
    sec
    sbc.b LAST_FRAME    ; the blanks that passed
    stx.b LAST_FRAME
    ldx #1
    stx.w CANVAS_FREE   ; from here on, the interrupt may use the scratch words
    rtl

; The colours of cells as background palettes 0-6, or 1-7 beside a layer for letters,
; which has the first; and those of sprites as sprite palettes 4-7, the only ones that
; light can be added to (see boot.s). Only those that changed: a blank with the most of
; everything has no time for both and a row (`BLANK_BYTES` in canvas.rs).
upload_palette:
    lda #$2200          ; one register, to $2122
    sta $4300
    sep #$20
    .a8
    lda #$7E
    sta $4304
    lsr.b CG_DIRTY
    bcc @sprites
; if no letter layer
    lda #$00
; end if
; if letter layer
    jsr.w upload_letter_colours
    lda #$10
; end if
    ldx #CGSHADOW
    ldy #CELL_COLOURS
    jsr.w palette_part
@sprites:
    lsr.b CG_DIRTY
    bcc @done
    lda #$C0
    ldx #CGSHADOW+CELL_COLOURS
    ldy #ALL_COLOURS-CELL_COLOURS
    jsr.w palette_part
@done:
    rep #$20
    .a16
    rts
    .a8
palette_part:           ; Y bytes from X on, from colour A on
    sta $2121
    stx $4302
    sty $4305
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
; if letter layer
    lda.b SCROLL+4      ; the letters go with the front layer
    sta $2111
    lda.b SCROLL+5
    sta $2111
    lda.b SCROLL+6
    sta $2112
    lda.b SCROLL+7
    sta $2112
; end if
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

; Marked rows, for as long as the blank lasts: a row is started only in
; vertical blank and up to line 259 of the 261, as it takes 1.3 lines (measured),
; so a write is never lost. The 64 rows of both layers are walked round and round
; from where the last upload stopped, so none waits for ever. A row of 64 cells is
; 32 words in each of the two screens of the map. The time is short, so the
; addresses come from tables and X (twice layer * 32 + row) walks them.
upload_rows:
    lda.b DIRTY
    ora.b DIRTY+2
    ora.b DIRTY+4
    ora.b DIRTY+6
    bne @some
    rts
@some:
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
; if hdma
    lda.l $7E0000+HDMA_ON
    tay                 ; STY $420B starts channel 0 and keeps HDMA on
; end if
; if no hdma
    ldy #$0001          ; STY $420B starts channel 0 and leaves HDMA off
; end if
    lda.l $7E0000+ROW_NEXT
    sta.b T0
    and #$001E
    tax
    lda.l keep_bits,x
    sta.b T4            ; the first word: only from the starting row on
    lda.b T0
    and #$0060
    lsr
    lsr
    lsr
    lsr
    sta.b T3            ; offset of the DIRTY word
    lda #5
    sta.b T5            ; the first word comes round once more
@word:
    ldx.b T3
    lda.b DIRTY,x
    and.b T4
    jeq @finished
    sta.b T2            ; rows still to look at
    txa
    asl
    asl
    asl
    asl
    tax
    dex
    dex
    lda.b T2
@skip:                  ; to the next row, by the shortest way: a bit is set
    inx
    inx
    lsr
    bcc @skip
    sta.b T2
    sep #$20
    .a8
    lda $213F           ; reset the counter's byte toggle
    lda $2137           ; latch it
    lda $213D           ; the line, low byte
    sec
    sbc #225
    cmp #35             ; lines 225 to 259
    bcs @tested
    lda $4212           ; lines 0 to 3 look like 256 to 259: not in the blank
    eor #$80
    asl
@tested:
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
    lda.b T2
    jne @skip
@finished:
    ldx.b T3
    lda.b T4
    eor #$FFFF
    and.b DIRTY,x
    sta.b DIRTY,x
    lda.b T3
    inc
    inc
    and #$0006
    sta.b T3
    lda #$FFFF
    sta.b T4
    dec.b T5
    beq @out
    lda.b T5
    cmp #1
    jne @word
    lda.b T0            ; the rows before the starting one
    and #$001E
    tax
    lda.l keep_bits,x
    eor #$FFFF
    sta.b T4
    jmp @word
@out:
    rts
@late:                  ; resume here; this row and the ones after stay marked
    txa
    sta.l $7E0000+ROW_NEXT
    and #$001E
    tax
    lda.b T4
    eor #$FFFF
    ora.l keep_bits,x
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

; At the end of a turn: what rt_pad gives in the next one, the buttons held now or
; down since the last turn, however shortly. The high byte has those that the last turn
; already had and that went down again, which the program could not tell otherwise.
; No interrupt changes PRESSES in a blank that began while PADS_MINE was set.
take_pads:
    ldx #0
    jsr.w @one
    ldx #2
    jsr.w @one
    stz.w PADS_MINE
    rts
@one:
    lda.w TURN,x
    and.w PRESSES,x     ; down again; PRESSES has no high byte
    xba
    ora.w PRESSES,x
    ora.b PADS,x
    sta.w TURN,x
    stz.w PRESSES,x
    rts

; In an interrupt of a turn that goes on, so that a short press is not missed. The
; scratch words may be the program's.
; Mostly nothing has changed, and little time is taken from the program then.
collect_pads:
    lda.l $004218
    cmp.l $7E0000+PADS_RAW
    bne @changed
    lda.l $00421A
    cmp.l $7E0000+PADS_RAW+2
    bne @changed
    rts
@changed:
    phx
    phb
    lda.b T0
    pha
    lda.b T1
    pha
    pea #$0000
    plb
    plb
    jsr.w read_pads
    pla
    sta.b T1
    pla
    sta.b T0
    plb
    plx
    rts

; Reads both pads into the portable bit order. Also adds what has gone down since the
; last look to PRESSES. The data bank is 0. The automatic read has started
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
    ldx #0
    jsr.w @one
    lda $421A
    ldx #2
@one:
    cmp.l $7E0000+PADS_RAW,x
    beq @same
    sta.l $7E0000+PADS_RAW,x
    phx
    jsr.w portable_pad
    plx
    jsr.w note_pad
@same:
    rts

; The buttons A of the pad at offset X of PADS.
note_pad:
    lda.b PADS,x
    eor #$FFFF
    and.b T1            ; still the same as A
    ora.l $7E0000+PRESSES,x
    sta.l $7E0000+PRESSES,x
    lda.b T1
    sta.b PADS,x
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

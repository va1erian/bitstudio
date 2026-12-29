; The pads: read once a turn, and in the interrupts of a turn that goes on.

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
    cmp.l WORK+PADS_RAW
    bne @changed
    lda.l $00421A
    cmp.l WORK+PADS_RAW+2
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
    cmp.l WORK+PADS_RAW,x
    beq @same
    sta.l WORK+PADS_RAW,x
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
    ora.l WORK+PRESSES,x
    sta.l WORK+PRESSES,x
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

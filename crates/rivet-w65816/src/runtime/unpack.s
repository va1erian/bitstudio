; if packed
; Pictures that are packed in the cartridge (docs/architecture.md, "Stages").
; rivet-mir/src/pack.rs says how.
PACK_FROM = HAL1        ; 0, and the bank of the piece in the next word
PACK_BANK = HAL2
PACK_LEFT = HAL3        ; bytes that the load still needs
PACK_END = HAL4         ; where the piece ends in PACK_RAM
PACK_PART = HAL5        ; the byte with both numbers of a part
PACK_COUNT = HAL6
PACK_TO = T3

; Unpacks the piece at Y into PACK_RAM, with data bank $7F. Y: what is behind it; A: its
; bytes when unpacked.
unpack_piece:
    lda [PACK_FROM],y
    iny
    and #$00FF
    xba
    lsr
    lsr
    lsr                 ; 32 bytes for each tile, and the carry is clear
    adc #PACK_RAM
    sta.b PACK_END
    ldx #PACK_RAM
@part:
    lda [PACK_FROM],y
    iny
    and #$00FF
    sta.b PACK_PART
    lsr
    lsr
    lsr
    lsr
    beq @copied
    cmp #15
    bne @copies
    jsr.w add_more
@copies:
    stx.b PACK_COUNT
    clc
    adc.b PACK_COUNT
    sta.b PACK_COUNT
    ; Two bytes at a time, and so perhaps one too many: PACK_RAM has room for that.
@copy:
    lda [PACK_FROM],y
    sta.w $0000,x
    iny
    iny
    inx
    inx
    cpx.b PACK_COUNT
    bcc @copy
    beq @copied
    dex
    dey
@copied:
    cpx.b PACK_END
    bcs @done
    stx.b PACK_TO
    lda [PACK_FROM],y   ; how far up, less 1
    iny
    and #$00FF
    cmp #$0080
    bcc @near
    and #$007F
    xba
    sta.b PACK_COUNT
    lda [PACK_FROM],y
    iny
    and #$00FF
    ora.b PACK_COUNT
@near:
    eor #$FFFF
    clc
    adc.b PACK_TO
    tax
    lda.b PACK_PART
    and #$000F
    cmp #15
    bne @repeats
    jsr.w add_more
@repeats:
    inc
    inc                 ; at least 3, and MVN wants one less
    phy
    ldy.b PACK_TO
    mvn ^FAR,^FAR
    tyx
    ply
    bra @part
@done:
    lda.b PACK_END
    sec
    sbc #PACK_RAM
    rts

; Adds the bytes that follow to A, up to one below 255.
add_more:
    sta.b PACK_COUNT
    lda [PACK_FROM],y
    iny
    and #$00FF
    cmp #$00FF
    bne @last
    clc
    adc.b PACK_COUNT
    bra add_more
@last:
    clc
    adc.b PACK_COUNT
    rts
; end if

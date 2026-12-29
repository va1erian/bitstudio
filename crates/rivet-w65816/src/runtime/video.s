; Scroll, colours, brightness, stages and pads.

rt_scroll:
    lda.b HAL0
    and #$0001
    asl
    asl
    tax
    lda.b HAL1
    sta.b SCROLL,x
    lda.b HAL2
    dec                 ; line 1 is the first one shown
    sta.b SCROLL+2,x
    rtl

rt_set_color:
    lda.b HAL0
    and #$00FF
    asl
    cmp #ALL_COLOURS
    bcs @none
    tax
    lda.b HAL1
    sta.w CGSHADOW,x
    lda #$0001
    cpx #CELL_COLOURS
    bcc @of_cells
    inc
@of_cells:
    tsb.b CG_DIRTY
@none:
    rtl

rt_fade:
    lda.b HAL0
    and #$00FF
    cmp #16
    bcs @brighter
    stz.w GLOW
    tax
    bne @store
    lda #$0080          ; level 0 is forced blank
@store:
    sta.b BRIGHT
    rtl
; What is above full brightness is light that the picture gets on top: 31 parts for 15 levels.
@brighter:
    cmp #31
    bcc @level
    lda #30
@level:
    sec
    sbc #15             ; 1 to 15
    sta.b T0
    lsr
    lsr
    lsr
    clc
    adc.b T0
    adc.b T0
    sta.w GLOW
    lda #15
    bra @store

; The picture goes off at the next blank and stays off until the end of the
; frame, so video memory can be written all the time.
rt_stage:
    stz.w CANVAS_FREE   ; loading may take longer than a blank
; if streams
    jsr.w send_all_frames
; end if
    lda.b FRAME
@wait:
    cmp.b FRAME
    beq @wait
    sep #$20
    .a8
    lda #$8F
    sta.l $002100
; if hdma
    lda #$00
    sta.l $00420C       ; no HDMA during long DMA; EndFrame turns it on again
; end if
    rep #$20
    .a16
; Loads stage HAL0 while the picture is off. stage_data has the address and the
; bank of each stage's record: the colours, the number of loads, and for each load
; the source's address and bank, the video memory address and the bytes. If graphics are
; packed, the loads of packed ones come first, with a number of their own: their source
; is the first of the pieces, and the bytes are those unpacked. In a program with pictures
; that fill the screen, the address and the bank of the stage's, or zeros, follow the colours.
load_stage:
; if streams
    jsr.w streams_load_stage
; end if
    lda.b HAL0
    asl
    asl
    tax
    lda.l stage_data,x
    sta.b T1
    lda.l stage_data+2,x
    sta.b T2            ; only the low byte is used
    ldy #$0000
@colour:
    lda [T1],y
    sta.w CGSHADOW,y
    iny
    iny
    cpy #ALL_COLOURS
    bne @colour
; if pictures
    lda [T1],y
    sta.b T3
    iny
    iny
    lda [T1],y
    sta.b T4            ; only the low byte is used
    iny
    iny
    phy
    jsr.w set_picture
    ply
; end if
    lda #$0003
    sta.b CG_DIRTY
    ; Letters drawn for the last stage must not go up over the tiles of this one.
    lda #$FFFF
    sta.w LETTERS_FROM
    stz.w LETTERS_TO
    stz.w LETTERS_LATE
    lda [T1],y
    sta.b T0            ; loads left
    iny
    iny
    phb
    pea #$0000
    plb
    plb                 ; data bank 0 for the registers
    sep #$20
    .a8
    lda #$80
    sta $2115
    rep #$20
    .a16
    lda #$1801          ; two registers, to $2118
    sta $4300
; if packed
    pea #FAR_BANKS
    plb
    plb                 ; data bank $7F for `unpack_piece`
    stz.b PACK_FROM
@packed:
    lda.b T0
    beq @unpacked
    lda [T1],y
    tax
    iny
    iny
    lda [T1],y
    sta.b PACK_BANK     ; only the low byte is used
    iny
    iny
    lda [T1],y
    sta.l $002116
    iny
    iny
    lda [T1],y
    sta.b PACK_LEFT
    iny
    iny
    phy
    txy
@piece:
    jsr.w unpack_piece
    pha
    lda #PACK_RAM
    sta.l $004302
    lda #^FAR
    sta.l $004304       ; the high byte is overwritten below
    pla
    sta.l $004305
    eor #$FFFF
    sec
    adc.b PACK_LEFT
    sta.b PACK_LEFT
    sep #$20
    .a8
    lda #$01
    sta.l $00420B
    rep #$20
    .a16
    lda.b PACK_LEFT
    bne @piece
    ply
    dec.b T0
    bra @packed
@unpacked:
    pea #$0000
    plb
    plb
    lda [T1],y
    sta.b T0
    iny
    iny
; end if
@load:
    lda.b T0
    beq @loaded
    lda [T1],y
    sta $4302
    iny
    iny
    lda [T1],y
    sta $4304           ; the high byte is overwritten below
    iny
    iny
    lda [T1],y
    sta $2116
    iny
    iny
    lda [T1],y
    sta $4305
    iny
    iny
    sep #$20
    .a8
    lda #$01
    sta $420B
    rep #$20
    .a16
    dec.b T0
    bra @load
@loaded:
    plb
    rtl

rt_pad:
    lda.b HAL0
    cmp #2
    bcs @none
    asl
    tax
    lda.l WORK+TURN,x
    rtl
@none:
    lda #0
    rtl

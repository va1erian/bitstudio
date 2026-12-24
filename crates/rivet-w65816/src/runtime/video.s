; Playfields, sprites, colours and pads: they only change work RAM.

; A = byte offset of cell (HAL1, HAL2) of layer HAL0 in the shadow maps. A row
; is 64 bytes; the second screen starts $800 bytes up.
cell_offset:
    lda.b HAL2
    and #$001F
    xba
    lsr
    lsr
    sta.b T0            ; row * 64
    lda.b HAL1
    and #$003F
    asl
    cmp #$0040
    bcc @first
    adc #$07BF          ; the carry makes it $800 - $40
@first:
    ora.b T0
    ldx.b HAL0
    beq @back
    ora #$1000
@back:
    tax
    rts

rt_set_cell:
    jsr.w cell_offset
    lda.b HAL3
    cmp.w MAP,x
    beq @same           ; nothing to upload
    sta.w MAP,x
    jsr.w mark_row
@same:
    rtl

; Row HAL2 of layer HAL0 has changed.
mark_row:
    lda.b HAL2
    and #$001F
    asl
    tax
    ldy.b HAL0
    bne @front
    lda.l dirty_low,x
    tsb.b DIRTY
    lda.l dirty_high,x
    tsb.b DIRTY+2
    rts
@front:
    lda.l dirty_low,x
    tsb.b DIRTY+4
    lda.l dirty_high,x
    tsb.b DIRTY+6
    rts

; The 32-bit mask of each row, as two words.
dirty_low:
    .word $0001, $0002, $0004, $0008, $0010, $0020, $0040, $0080
    .word $0100, $0200, $0400, $0800, $1000, $2000, $4000, $8000
    .word 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
dirty_high:
    .word 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .word $0001, $0002, $0004, $0008, $0010, $0020, $0040, $0080
    .word $0100, $0200, $0400, $0800, $1000, $2000, $4000, $8000

rt_get_cell:
    jsr.w cell_offset
    lda.w MAP,x
    rtl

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
    and #$003F
    asl
    tax
    lda.b HAL1
    sta.w CGSHADOW,x
    lda #$0001
    sta.b CG_DIRTY
    rtl

rt_fade:
    lda.b HAL0
    and #$000F
    bne @store
    lda #$0080          ; level 0 is forced blank
@store:
    sta.b BRIGHT
    rtl

; The picture goes off at the next blank and stays off until the end of the
; frame, so video memory can be written all the time.
rt_stage:
    stz.w CANVAS_FREE   ; loading may take longer than a blank
    lda.b FRAME
@wait:
    cmp.b FRAME
    beq @wait
    sep #$20
    .a8
    lda #$8F
    sta.l $002100
; if lines
    lda #$00
    sta.l $00420C       ; no HDMA during long DMA; EndFrame turns it on again
; end if
    rep #$20
    .a16
; Loads stage HAL0 while the picture is off. stage_data begins with the offset
; of each stage's record: 64 colours, the number of loads, and for each load
; the source's address and bank, the video memory address and the bytes.
load_stage:
    lda.b HAL0
    asl
    tax
    lda.l stage_data,x
    tax
    ldy #$0000
@colour:
    lda.l stage_data,x
    sta.w CGSHADOW,y
    inx
    inx
    iny
    iny
    cpy #128
    bne @colour
    lda #$0001
    sta.b CG_DIRTY
    ; Letters drawn for the last stage must not go up over the tiles of this one.
    lda #$FFFF
    sta.w LETTERS_FROM
    stz.w LETTERS_TO
    stz.w LETTERS_LATE
    lda.l stage_data,x
    sta.b T0            ; loads left
    inx
    inx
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
@load:
    lda.b T0
    beq @loaded
    lda.l stage_data,x
    sta $4302
    lda.l stage_data+2,x
    sta $4304           ; the high byte is overwritten next
    lda.l stage_data+6,x
    sta $4305
    lda.l stage_data+4,x
    sta $2116
    sep #$20
    .a8
    lda #$01
    sta $420B
    rep #$20
    .a16
    txa
    clc
    adc #8
    tax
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
    lda.b PADS,x
    rtl
@none:
    lda #0
    rtl

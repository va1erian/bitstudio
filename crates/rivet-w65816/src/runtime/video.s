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
    rtl
@front:
    lda.l dirty_low,x
    tsb.b DIRTY+4
    lda.l dirty_high,x
    tsb.b DIRTY+6
@same:
    rtl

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

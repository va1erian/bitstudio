; Playfields, sprites, colours and pads: they only change work RAM.

; A = byte offset of cell (HAL1, HAL2) of layer HAL0 in the shadow maps.
cell_offset:
    lda.b HAL1
    and #$0020          ; the second screen starts at word $400
    asl
    asl
    asl
    asl
    asl
    sta.b T0
    lda.b HAL2
    and #$001F
    asl
    asl
    asl
    asl
    asl
    ora.b T0
    sta.b T0
    lda.b HAL1
    and #$001F
    ora.b T0
    asl
    ldx.b HAL0
    beq @back
    ora #$1000
@back:
    rts

rt_set_cell:
    jsr.w cell_offset
    tax
    lda.b HAL3
    sta.w MAP,x
    ; Mark the row: bit row&15 of word layer*2 + row/16.
    lda.b HAL2
    and #$000F
    asl
    tax
    lda.l row_bits,x
    sta.b T0
    lda.b HAL2
    and #$0010
    lsr
    lsr
    lsr
    ldx.b HAL0
    beq @back
    ora #$0004
@back:
    tax
    lda.b T0
    ora.b DIRTY,x
    sta.b DIRTY,x
    rtl

rt_get_cell:
    jsr.w cell_offset
    tax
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

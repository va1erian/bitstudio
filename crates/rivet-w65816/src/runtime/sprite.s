; Sprite: appends the pieces of a frame to the sprite list.
;
; sprite_data holds, for image i, a 12-byte header at i*12: width, height,
; attributes, piece count, offset of the frame table, frame count. The frame
; table has one offset per frame; a piece is dx, dy, size in pixels, tile.
rt_sprite:
    lda.b HAL0
    cmp #SPRITE_COUNT
    bcc @known
    rtl
@known:
    asl
    asl
    sta.b T0
    asl
    clc
    adc.b T0            ; image * 12
    tax
    lda.b HAL1
    cmp.l sprite_data+10,x
    bcc @frame_known
    rtl
@frame_known:
    asl
    clc
    adc.l sprite_data+8,x
    tay
    lda.l sprite_data+6,x
    sta.b T3            ; pieces left
    lda.l sprite_data,x
    sta.b T4            ; width
    lda.l sprite_data+2,x
    sta.b T5            ; height
    lda.l sprite_data+4,x
    sta.b T6            ; palette and priority
    lda.b HAL4
    and #$0001
    beq @no_h
    lda #$4000
    tsb.b T6
@no_h:
    lda.b HAL4
    and #$0002
    beq @no_v
    lda #$8000
    tsb.b T6
@no_v:
    tyx
    lda.l sprite_data,x
    tax                 ; X = the first piece
@piece:
    lda.b T3
    jeq @done
    dec.b T3
    ldy.b OAM_NEXT
    cpy #512
    jcs @done
    lda.l sprite_data+4,x
    sta.b T0            ; size in pixels
    lda.b HAL4
    lsr
    bcc @plain_x
    lda.b T4
    sec
    sbc.l sprite_data,x
    sec
    sbc.b T0
    bra @add_x
@plain_x:
    lda.l sprite_data,x
@add_x:
    clc
    adc.b HAL2
    sta.b T1            ; screen x
    ; Visible when -size < x < 256.
    cmp #256
    bcc @x_shows
    clc
    adc.b T0
    dec
    cmp.b T0
    jcs @next           ; wholly left or right
@x_shows:
    lda.b HAL4
    and #$0002
    beq @plain_y
    lda.b T5
    sec
    sbc.l sprite_data+2,x
    sec
    sbc.b T0
    bra @add_y
@plain_y:
    lda.l sprite_data+2,x
@add_y:
    clc
    adc.b HAL3
    sta.b T2            ; screen y
    cmp #224
    bcc @y_shows
    clc
    adc.b T0
    dec
    cmp.b T0
    jcs @next           ; wholly above or below
@y_shows:
    sep #$20
    .a8
    lda.b T1
    sta.w OAM,y
    lda.b T2
    sta.w OAM+1,y
    rep #$20
    .a16
    lda.l sprite_data+6,x
    ora.b T6
    sta.w OAM+2,y
    ; The high table: x bit 8 and the size bit, two bits per sprite.
    phx
    lda.b T1
    and #$0100
    xba
    sta.b T1
    lda.b T0
    cmp #16
    bne @small
    lda #$0002
    tsb.b T1
@small:
    tya
    and #$000C
    clc
    adc.b T1
    asl
    tax
    lda.l high_bits,x
    sta.b T1
    tya
    lsr
    lsr
    lsr
    lsr
    tax
    lda.w OAM_HIGH,x
    ora.b T1
    sta.w OAM_HIGH,x
    plx
    iny
    iny
    iny
    iny
    sty.b OAM_NEXT
@next:
    txa
    clc
    adc #8
    tax
    jra @piece
@done:
    rtl

high_bits:
    .word $0000, $0001, $0002, $0003, $0000, $0004, $0008, $000C
    .word $0000, $0010, $0020, $0030, $0000, $0040, $0080, $00C0

; Sprite: appends the pieces of a frame to the sprite list.
;
; sprite_data holds, for image i, a 12-byte header at i*12: width, height,
; attributes, piece count, offset of the frame table, frame count. The frame
; table has one offset per frame; a piece is dx, dy, size in pixels, tile.
rt_sprite:
    lda.b HAL0
    cmp #SPRITE_COUNT
    bcs @ignore
    asl
    asl
    sta.b T0
    asl
    adc.b T0            ; image * 12; the carry is clear
    tax
    lda.b HAL1
    cmp.l sprite_data+10,x
    bcc @known_frame
@ignore:
    rtl
@known_frame:
    lda.l sprite_data+6,x
    beq @ignore         ; nothing to draw
    sta.b T3            ; pieces left
    lda.l sprite_data+4,x
    sta.b T6            ; palette and priority
    lda.b HAL4
    and #$0003
    sta.b HAL4
    beq @table
    ; Flipping needs the image's size, and mirrors its pieces.
    lda.l sprite_data,x
    sta.b T4
    lda.l sprite_data+2,x
    sta.b T5
    lda.b HAL4
    lsr
    bcc @no_h
    lda #$4000
    tsb.b T6
@no_h:
    lda.b HAL4
    and #$0002
    beq @table
    lda #$8000
    tsb.b T6
@table:
    lda.b HAL1
    asl
    clc
    adc.l sprite_data+8,x
    tax
    lda.l sprite_data,x
    tax                 ; X = the first piece
    ldy.b OAM_NEXT
@piece:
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
    clc
    bra @add_x
@plain_x:
    lda.l sprite_data,x
    clc
@add_x:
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
    clc
    bra @add_y
@plain_y:
    lda.l sprite_data+2,x
    clc
@add_y:
    adc.b HAL3
    cmp #224
    bcc @y_shows
    sta.b T2
    clc
    adc.b T0
    dec
    cmp.b T0
    jcs @next           ; wholly above or below
    lda.b T2
@y_shows:
    xba
    and #$FF00
    sta.b T2
    lda.b T1
    and #$00FF
    ora.b T2
    sta.w OAM,y         ; x and y
    lda.l sprite_data+6,x
    ora.b T6
    sta.w OAM+2,y
    ; The high table is already zero: set it only for x bit 8 or a large piece.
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
    lda.b T1
    beq @written
    phx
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
@written:
    iny
    iny
    iny
    iny
@next:
    dec.b T3
    beq @done
    txa
    clc
    adc #8
    tax
    jmp @piece
@done:
    sty.b OAM_NEXT
    rtl

high_bits:
    .word $0000, $0001, $0002, $0003, $0000, $0004, $0008, $000C
    .word $0000, $0010, $0020, $0030, $0000, $0040, $0080, $00C0

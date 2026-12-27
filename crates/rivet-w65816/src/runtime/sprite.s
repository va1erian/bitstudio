; Sprite: appends the pieces of a frame to the sprite list.
;
; sprite_data holds, for image i, a header at i*16: width, height, piece count,
; offset of the frame table, frame count, stream record or 0 (streams.s). The frame table has one offset per
; frame; a piece is dx, dy, size in pixels, tile with attributes.
;
; Many sprites in a row often show the same picture, so the last one that is a
; single piece is remembered, and drawing it again skips the tables.
rt_sprite:
    lda.b HAL0
    cmp.w LAST_IMAGE
    bne @look_up
    ldy.b HAL1
    cpy.w LAST_FRAME_OF
    bne @look_up
    ldy.b HAL4
    bne @look_up
    ldy.w LAST_SIZE
    bne @single
@look_up:
    cmp #SPRITE_COUNT
    jcs @ignore
    asl
    asl
    asl
    asl
    tax
    lda.b HAL1
    cmp.l sprite_data+8,x
    jcs @ignore
; if streams
    lda.l sprite_data+10,x
    sta.w STREAM_OF
    beq @all_there
    jsr.w stream_room
    jcs @ignore
@all_there:
; end if
    lda.l sprite_data+4,x
    jeq @ignore         ; nothing to draw
    sta.b T3            ; pieces left
    dec
    ora.b HAL4
    jne @general
    lda.b HAL1
    asl
    adc.l sprite_data+6,x ; the carry is clear
    tax
    lda.l sprite_data,x
    tax                 ; X = the piece
    lda.l sprite_data+6,x
    sta.w LAST_TILE
    lda.l sprite_data+4,x
    sta.w LAST_SIZE
    lda.b HAL1
    sta.w LAST_FRAME_OF
    lda.b HAL0
    sta.w LAST_IMAGE
; if streams
    lda.w STREAM_OF
    beq @single
    lda #$FFFF          ; not remembered: the next frame may have another room
    sta.w LAST_IMAGE
; end if
@single:
    ; The common case, one piece that is not flipped and whose corner is on the
    ; screen, has its own short path. Its dx and dy are 0.
    lda.b HAL2
    cmp #256
    bcs @edge
    lda.b HAL3
    cmp #224
    bcs @edge
    ldy.b OAM_NEXT
    cpy #512
    bcs @ignore
    xba
    ora.b HAL2
    sta.w OAM,y         ; x and y
    lda.w LAST_TILE
    sta.w OAM+2,y
    lda.w LAST_SIZE
    cmp #16
    bne @is_small
    tya
    and #$000C
    lsr
    tax
    lda.l large_bits,x
    sta.b T1
    tya
    lsr
    lsr
    lsr
    lsr
    tax
    lda.b T1
    ora.w OAM_HIGH,x
    sta.w OAM_HIGH,x
@is_small:
    tya
    clc
    adc #4
    sta.b OAM_NEXT
@ignore:
    rtl
@edge:
    lda.b HAL0
    asl
    asl
    asl
    asl
    tax                 ; X = the header again
    lda #1
    sta.b T3
@general:
    stz.b T6            ; flip bits
    lda.b HAL4
    and #$0003
    sta.b HAL4
    beq @upright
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
    bra @table
@upright:
    ; Wholly on the screen, and with room in the list for all of it?
    lda #256
    sec
    sbc.l sprite_data,x
    cmp.b HAL2
    bcc @table
    lda #224
    sec
    sbc.l sprite_data+2,x
    cmp.b HAL3
    bcc @table
    lda.b T3
    asl
    asl
    adc.b OAM_NEXT      ; the carry is clear
    cmp #513
    jcc whole_sprite
@table:
    lda.b HAL1
    asl
    clc
    adc.l sprite_data+6,x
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

; The rest of rt_sprite for the header at X, if no piece of it can be over an
; edge and none is flipped: they need no tests, which take most of the time.
whole_sprite:
    lda.b HAL1
    asl
    clc
    adc.l sprite_data+6,x
    tax
    lda.l sprite_data,x
    tax                 ; X = the first piece
    lda.b HAL3
    xba
    ora.b HAL2
    sta.b T2            ; x and y of the corner
    ldy.b OAM_NEXT
@piece:
    lda.l sprite_data+2,x
    xba
    ora.l sprite_data,x
    clc
    adc.b T2
    sta.w OAM,y
    lda.l sprite_data+6,x
    sta.w OAM+2,y
    lda.l sprite_data+4,x
    cmp #16
    bne @small
    phx
    tya
    and #$000C
    lsr
    tax
    lda.l large_bits,x
    sta.b T1
    tya
    lsr
    lsr
    lsr
    lsr
    tax
    lda.b T1
    ora.w OAM_HIGH,x
    sta.w OAM_HIGH,x
    plx
@small:
    iny
    iny
    iny
    iny
    dec.b T3
    beq @done
    txa
    clc
    adc #8
    tax
    bra @piece
@done:
    sty.b OAM_NEXT
    rtl

high_bits:
    .word $0000, $0001, $0002, $0003, $0000, $0004, $0008, $000C
    .word $0000, $0010, $0020, $0030, $0000, $0040, $0080, $00C0
; The size bit of each of the four sprites in a byte of the high table.
large_bits:
    .word $0002, $0008, $0020, $0080

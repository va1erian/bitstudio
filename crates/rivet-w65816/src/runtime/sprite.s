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
    jne @single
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
    jne @general
    lda.b HAL1
    asl
    clc
    adc.l sprite_data+6,x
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
    lda.b HAL4
    and #$0003
    beq @single
    xba                 ; the flips are bits 14 and 15
    asl
    asl
    asl
    asl
    asl
    asl
    ora.w LAST_TILE
    sta.w LAST_TILE
    lda #$FFFF          ; not remembered with its flips
    sta.w LAST_IMAGE
@single:
    ; The common case, one piece whose corner is on the screen, has its own short path.
    ; Its dx and dy are 0, and it is as large as the image, so a flip does not move it.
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
    tyx
    lda.l large_places+2,x
    sta.b T1
    lda.l large_places,x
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
    cmp #$0001
    bne @flipped
    ; Whoever looks the other way is common, too.
    jsr.w is_whole
    jcc mirrored_sprite
@flipped:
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
    jsr.w is_whole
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

; Whether the image with the header at X and T3 pieces is wholly on the screen, and the
; list has room for all of it: the carry is clear then.
is_whole:
    lda #256
    sec
    sbc.l sprite_data,x
    cmp.b HAL2
    bcc @no
    lda #224
    sec
    sbc.l sprite_data+2,x
    cmp.b HAL3
    bcc @no
    lda.b T3
    asl
    asl
    adc.b OAM_NEXT      ; the carry is clear
    cmp #513
    rts
@no:
    sec
    rts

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
    tyx
    lda.l large_places+2,x
    sta.b T1
    lda.l large_places,x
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

; The same for one that is mirrored from left to right.
mirrored_sprite:
    lda.b HAL2
    clc
    adc.l sprite_data,x
    sta.b T4            ; the right edge, from which pieces count
    lda.b HAL1
    asl
    clc
    adc.l sprite_data+6,x
    tax
    lda.l sprite_data,x
    tax                 ; X = the first piece
    ldy.b OAM_NEXT
@piece:
    lda.b T4
    sec
    sbc.l sprite_data,x
    sec
    sbc.l sprite_data+4,x
    sta.b T1
    lda.l sprite_data+2,x
    clc
    adc.b HAL3
    xba
    ora.b T1
    sta.w OAM,y         ; x and y
    lda.l sprite_data+6,x
    ora #$4000
    sta.w OAM+2,y
    lda.l sprite_data+4,x
    cmp #16
    bne @small
    phx
    tyx
    lda.l large_places+2,x
    sta.b T1
    lda.l large_places,x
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

; if over
; The same, in front of cells with priority: at priority 3 a sprite is over all cells of
; mode 1 but those of BG3 that are over everything (fullsnes, "BG Priority"; `PriorityResolver`
; in jgenesis snes-core/src/ppu.rs). Which of two sprites is on top is up to the list alone.
rt_sprite_over:
    lda.b OAM_NEXT
    pha
    jsl rt_sprite
    plx
@entry:
    cpx.b OAM_NEXT
    beq @done
    lda.w OAM+2,x
    ora #$3000
    sta.w OAM+2,x
    inx
    inx
    inx
    inx
    bra @entry
@done:
    rtl
; end if

high_bits:
    .word $0000, $0001, $0002, $0003, $0000, $0004, $0008, $000C
    .word $0000, $0010, $0020, $0030, $0000, $0040, $0080, $00C0
; For each place in the list, whose offset is the index here: its byte in the high table, and
; the bit there that makes it large.
large_places:
    .word 0, $0002, 0, $0008, 0, $0020, 0, $0080
    .word 1, $0002, 1, $0008, 1, $0020, 1, $0080
    .word 2, $0002, 2, $0008, 2, $0020, 2, $0080
    .word 3, $0002, 3, $0008, 3, $0020, 3, $0080
    .word 4, $0002, 4, $0008, 4, $0020, 4, $0080
    .word 5, $0002, 5, $0008, 5, $0020, 5, $0080
    .word 6, $0002, 6, $0008, 6, $0020, 6, $0080
    .word 7, $0002, 7, $0008, 7, $0020, 7, $0080
    .word 8, $0002, 8, $0008, 8, $0020, 8, $0080
    .word 9, $0002, 9, $0008, 9, $0020, 9, $0080
    .word 10, $0002, 10, $0008, 10, $0020, 10, $0080
    .word 11, $0002, 11, $0008, 11, $0020, 11, $0080
    .word 12, $0002, 12, $0008, 12, $0020, 12, $0080
    .word 13, $0002, 13, $0008, 13, $0020, 13, $0080
    .word 14, $0002, 14, $0008, 14, $0020, 14, $0080
    .word 15, $0002, 15, $0008, 15, $0020, 15, $0080
    .word 16, $0002, 16, $0008, 16, $0020, 16, $0080
    .word 17, $0002, 17, $0008, 17, $0020, 17, $0080
    .word 18, $0002, 18, $0008, 18, $0020, 18, $0080
    .word 19, $0002, 19, $0008, 19, $0020, 19, $0080
    .word 20, $0002, 20, $0008, 20, $0020, 20, $0080
    .word 21, $0002, 21, $0008, 21, $0020, 21, $0080
    .word 22, $0002, 22, $0008, 22, $0020, 22, $0080
    .word 23, $0002, 23, $0008, 23, $0020, 23, $0080
    .word 24, $0002, 24, $0008, 24, $0020, 24, $0080
    .word 25, $0002, 25, $0008, 25, $0020, 25, $0080
    .word 26, $0002, 26, $0008, 26, $0020, 26, $0080
    .word 27, $0002, 27, $0008, 27, $0020, 27, $0080
    .word 28, $0002, 28, $0008, 28, $0020, 28, $0080
    .word 29, $0002, 29, $0008, 29, $0020, 29, $0080
    .word 30, $0002, 30, $0008, 30, $0020, 30, $0080
    .word 31, $0002, 31, $0008, 31, $0020, 31, $0080

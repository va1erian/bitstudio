; The bitmap programs draw into. It is in work RAM, at `canvas_ram`, as the tiles
; that will show it, row by row. `canvas_begins` and `canvas_ends` have a word for
; each of its lines: the sides of the shape being given.

; What a blank sends at most: 5120 bytes, or 25 of its 38 lines, at 205 bytes a
; line (Genesis Software Manual, "DMA Transfer Capacity"). Sprites take 3 more,
; and rows of cells the time that remains.
CANVAS_PER_BLANK equ 160

hal_clear_canvas:
    movem.l d2-d7/a2,-(sp)
    moveq #0,d1
    moveq #0,d2
    moveq #0,d3
    moveq #0,d4
    moveq #0,d5
    moveq #0,d6
    moveq #0,d7
    movea.l d1,a2
    lea (canvas_ram+canvas_tiles*32).l,a0
    move.w #canvas_tiles-1,d0
.tile:
    movem.l d1-d7/a2,-(a0)
    dbra d0,.tile
    movem.l (sp)+,d2-d7/a2
    rts

; (x0, y0, x1, y1)
hal_canvas_edge:
    movem.l d3-d5,-(sp)
    lea (canvas_ends).l,a0
    movem.w (rt_args).w,d0-d3
    cmp.w d1,d3
    beq .flat
    bgt .down
    exg d0,d2                           ; it goes up: exchange its ends
    exg d1,d3
    lea (canvas_begins).l,a0
.down:
    cmp.w (rt_canvas_top).w,d1
    bge .top
    move.w d1,(rt_canvas_top).w
.top:
    cmp.w (rt_canvas_bottom).w,d3
    ble .bottom
    move.w d3,(rt_canvas_bottom).w
.bottom:
    sub.w d1,d3                         ; rows
    add.w d1,d1
    adda.w d1,a0
    ; The slope in 1/65536, by long division with digits of 16 bits: whole
    ; pixels in d2, the rest in d4.
    sub.w d0,d2
    smi d5
    bpl .positive
    neg.w d2
.positive:
    moveq #0,d4
    move.w d2,d4
    divu.w d3,d4
    move.w d4,d2
    clr.w d4
    divu.w d3,d4
    tst.b d5
    beq .signed
    neg.w d4
    negx.w d2
.signed:
    ; Half a pixel, to round, and half a row, for the middle of the first one.
    move.w d2,d5
    asr.w #1,d5
    move.w d4,d1
    roxr.w #1,d1
    addi.w #$8000,d1
    addx.w d5,d0
    subq.w #1,d3
.row:
    move.w d0,(a0)+
    add.w d4,d1
    addx.w d2,d0
    dbra d3,.row
.flat:
    movem.l (sp)+,d3-d5
    rts

; (colour). A row of a tile is a long, 4 bits a pixel.
hal_fill_canvas:
    movem.l d3-d7/a2-a5,-(sp)
    move.w (rt_args).w,d0
    lsl.w #2,d0
    lea canvas_colours(pc),a0
    move.l (a0,d0.w),d7
    lea keep_before(pc),a5
    move.w (rt_canvas_top).w,d5
    move.w (rt_canvas_bottom).w,d6
    sub.w d5,d6
    ble .filled
    subq.w #1,d6
    move.w d5,d0
    add.w d0,d0
    lea (canvas_begins).l,a2
    adda.w d0,a2
    lea (canvas_ends).l,a3
    adda.w d0,a3
    ; a4 is the first tile's row.
    lea (canvas_ram).l,a4
    move.w d5,d0
    lsr.w #3,d0
    mulu.w #canvas_width*32,d0
    adda.l d0,a4
    andi.w #7,d5
    move.w d5,d0
    lsl.w #2,d0
    adda.w d0,a4
    subq.w #8,d5
    neg.w d5                            ; rows to the next tiles
.row:
    ; From d1 up to before d2, but not over the edges of the canvas.
    move.w (a2)+,d1
    bpl .begins
    moveq #0,d1
.begins:
    move.w (a3)+,d2
    cmpi.w #canvas_width*8,d2
    ble .ends
    move.w #canvas_width*8,d2
.ends:
    cmp.w d1,d2
    ble .next
    ; 8 pixels are a tile of 32 bytes: four times a column is the offset of
    ; its tile, and in the low bits that of a mask.
    lsl.w #2,d1
    move.w d1,d0
    andi.w #7<<2,d0
    move.l (a5,d0.w),d3                 ; the pixels that stay
    sub.w d0,d1
    lea (a4,d1.w),a0
    lsl.w #2,d2
    move.w d2,d4
    andi.w #7<<2,d2
    sub.w d2,d4
    sub.w d1,d4
    lsr.w #5,d4                         ; tiles to the last one
    bne .wide
    move.l (a5,d2.w),d0                 ; it ends in the tile it begins in
    not.l d0
    or.l d0,d3
    move.l (a0),d0
    eor.l d7,d0
    and.l d3,d0
    eor.l d7,d0
    move.l d0,(a0)
    bra .next
.wide:
    move.l (a0),d0
    eor.l d7,d0
    and.l d3,d0
    eor.l d7,d0
    move.l d0,(a0)
    lea 32(a0),a0
    subq.w #2,d4
    bmi .last
.tile:
    move.l d7,(a0)
    lea 32(a0),a0
    dbra d4,.tile
.last:
    move.l (a5,d2.w),d3                 ; what is coloured is what is before
    beq .next
    move.l (a0),d0
    eor.l d7,d0
    not.l d3
    and.l d3,d0
    eor.l d7,d0
    move.l d0,(a0)
.next:
    addq.l #4,a4
    subq.w #1,d5
    bne .same_tiles
    moveq #8,d5
    lea canvas_width*32-32(a4),a4
.same_tiles:
    dbra d6,.row
.filled:
    move.w #canvas_height*8,(rt_canvas_top).w
    clr.w (rt_canvas_bottom).w
    movem.l (sp)+,d3-d7/a2-a5
    rts

canvas_colours:
    dc.l $00000000,$11111111,$22222222,$33333333
    dc.l $44444444,$55555555,$66666666,$77777777
    dc.l $88888888,$99999999,$AAAAAAAA,$BBBBBBBB
    dc.l $CCCCCCCC,$DDDDDDDD,$EEEEEEEE,$FFFFFFFF
keep_before:                            ; the pixels before the first one
    dc.l $00000000,$F0000000,$FF000000,$FFF00000
    dc.l $FFFF0000,$FFFFF000,$FFFFFF00,$FFFFFFF0

; (layer, x, y)
hal_show_canvas:
    move.l (rt_args).w,(rt_canvas_layer).w
    move.w (rt_args+4).w,(rt_canvas_y).w
    move.w #canvas_tiles,(rt_canvas_waits).w
    rts

hal_canvas_left:
    move.w (rt_canvas_waits).w,d0
    rts

; Sends the next tiles of the canvas to the set that is not on the screen,
; unless letters or colours (d7.b) go up in this blank, and then the letters.
; Some must wait.
upload_canvas:
    move.w (rt_canvas_waits).w,d1
    tst.b d7
    bne .none
    tst.w (rt_letters_to).w
    bne .none
    move.w #canvas_tiles,d0             ; how many are there already
    sub.w d1,d0
    move.w #CANVAS_PER_BLANK,d2
    cmp.w d2,d1
    bcc .count
    move.w d1,d2
.count:
    sub.w d2,d1
    move.w d1,(rt_canvas_waits).w
    bne .more
    move.w #1,(rt_canvas_there).w
.more:
    moveq #0,d1
    move.w d0,d1
    lsl.w #5,d1
    add.l #canvas_ram&$00FFFFFF,d1
    lsl.w #4,d2                         ; words
    add.w (rt_canvas_set).w,d0
    addi.w #canvas_first,d0
    mulu #32,d0                         ; the address in video memory
    lsl.l #2,d0                         ; its bits 14 and 15 go to 0 and 1
    lsr.w #2,d0
    swap d0
    addi.l #CMD_VRAM,d0
    jsr dma
.none:
    jmp upload_letters

; Once all tiles are there, puts them in the cells of the playfield, whose rows
; go up in the next blank, or in several. Until the last of them has, the screen
; shows tiles of the other set, which must not change.
place_canvas:
    movea.w (rt_canvas_dirty).w,a2
    move.l (a2),d0
    and.l d0,(rt_canvas_rows).w
    tst.w (rt_canvas_there).w
    beq .none
    clr.w (rt_canvas_there).w
    lea (SHADOW_FRONT).l,a0
    lea (rt_dirty_front).w,a2
    tst.w (rt_canvas_layer).w
    bne .front
    lea (SHADOW_BACK).l,a0
    lea (rt_dirty_back).w,a2
.front:
    move.w (rt_canvas_set).w,d0
    eori.w #canvas_tiles,(rt_canvas_set).w
    addi.w #canvas_cell,d0
    move.w (rt_canvas_y).w,d1
    moveq #0,d5                         ; its rows
    moveq #canvas_height-1,d2
.row:
    andi.w #31,d1
    bset d1,d5
    move.w d1,d3
    lsl.w #7,d3
    lea (a0,d3.w),a1
    move.w (rt_canvas_x).w,d3
    add.w d3,d3
    moveq #canvas_width-1,d4
.cell:
    andi.w #127,d3
    move.w d0,(a1,d3.w)
    addq.w #1,d0
    addq.w #2,d3
    dbra d4,.cell
    addq.w #1,d1
    dbra d2,.row
    or.l d5,(a2)
    move.l d5,(rt_canvas_rows).w
    move.w a2,(rt_canvas_dirty).w
.none:
    rts

; Shapes on the canvas (see canvas.s). First come their sides, and then a colour.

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
    ; Between its ends a side does not go over the edges if those do not.
    cmpi.w #canvas_width*8,d0
    bhi .outside
    cmpi.w #canvas_width*8,d2
    bls .inside
.outside:
    move.w #1,(rt_canvas_cut).w
.inside:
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
    ; Four rows a turn. The first turn leaves out what there is too much, at 6
    ; bytes a row.
    subq.w #1,d3
    moveq #3,d5
    and.w d3,d5
    eori.w #3,d5
    lsr.w #2,d3
    add.w d5,d5
    movea.w d5,a1
    add.w d5,d5
    add.w a1,d5
    jmp .rows(pc,d5.w)
.rows:
    move.w d0,(a0)+
    add.w d4,d1
    addx.w d2,d0
    move.w d0,(a0)+
    add.w d4,d1
    addx.w d2,d0
    move.w d0,(a0)+
    add.w d4,d1
    addx.w d2,d0
    move.w d0,(a0)+
    add.w d4,d1
    addx.w d2,d0
    dbra d3,.rows
.flat:
    movem.l (sp)+,d3-d5
    rts

; Moves the sides of the shape to the edges of the canvas where they go over.
cut_canvas_shape:
    clr.w (rt_canvas_cut).w
    lea (canvas_begins).l,a0
    bsr .side
    lea (canvas_ends).l,a0
.side:
    move.w (rt_canvas_bottom).w,d1
    move.w (rt_canvas_top).w,d0
    sub.w d0,d1
    ble .done
    add.w d0,d0
    adda.w d0,a0
    subq.w #1,d1
.row:
    move.w (a0)+,d0
    bpl .left
    clr.w -2(a0)
.left:
    cmpi.w #canvas_width*8,d0
    ble .right
    move.w #canvas_width*8,-2(a0)
.right:
    dbra d1,.row
.done:
    rts

; (bits): changes these bits of every pixel in the shape.
hal_flip_canvas:
    movem.l d3-d7/a2-a6,-(sp)
    lea flip_row(pc),a6
    lea keep_from(pc),a5
    bra canvas_shape

; (colour). A row of a tile is a long, 4 bits a pixel.
hal_fill_canvas:
    movem.l d3-d7/a2-a6,-(sp)
    lea fill_row(pc),a6
    lea keep_before(pc),a5
canvas_shape:
    move.w (rt_args).w,d0
    lsl.w #2,d0
    lea canvas_colours(pc),a0
    move.l (a0,d0.w),d7
    tst.w (rt_canvas_cut).w
    beq .inside
    bsr cut_canvas_shape
.inside:
    move.w (rt_canvas_top).w,d5
    move.w (rt_canvas_bottom).w,d6
    sub.w d5,d6
    ble shape_done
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
shape_row:
    move.w (a2)+,d1                     ; from here up to before d2
    move.w (a3)+,d2
    cmp.w d1,d2
    ble next_row
    ; 8 pixels are a tile of 32 bytes: four times a column is the offset of
    ; its tile, and in the low bits that of a mask.
    add.w d1,d1
    add.w d1,d1
    add.w d2,d2
    add.w d2,d2
    moveq #7<<2,d0
    and.w d1,d0
    move.l (a5,d0.w),d3                 ; the mask of the first tile
    sub.w d0,d1
    lea (a4,d1.w),a0                    ; the first tile
    moveq #7<<2,d0                      ; which mask the last one has
    and.w d2,d0
    sub.w d0,d2
    lea (a4,d2.w),a1                    ; the last tile
    sub.w d1,d2                         ; 32 for each tile between them, plus 1
    jmp (a6)

; The tiles between the first and the last, for the widest canvas. `fill_row` jumps
; in where so many are left as there are.
fill_chain:
    move.l d7,32*31(a0)
    move.l d7,32*30(a0)
    move.l d7,32*29(a0)
    move.l d7,32*28(a0)
    move.l d7,32*27(a0)
    move.l d7,32*26(a0)
    move.l d7,32*25(a0)
    move.l d7,32*24(a0)
    move.l d7,32*23(a0)
    move.l d7,32*22(a0)
    move.l d7,32*21(a0)
    move.l d7,32*20(a0)
    move.l d7,32*19(a0)
    move.l d7,32*18(a0)
    move.l d7,32*17(a0)
    move.l d7,32*16(a0)
    move.l d7,32*15(a0)
    move.l d7,32*14(a0)
    move.l d7,32*13(a0)
    move.l d7,32*12(a0)
    move.l d7,32*11(a0)
    move.l d7,32*10(a0)
    move.l d7,32*9(a0)
    move.l d7,32*8(a0)
    move.l d7,32*7(a0)
    move.l d7,32*6(a0)
    move.l d7,32*5(a0)
    move.l d7,32*4(a0)
    move.l d7,32*3(a0)
    move.l d7,32*2(a0)
    move.l d7,32*1(a0)
fill_last:
    tst.w d0
    beq next_row                        ; it ends with the tile before
    move.l (a1),d1
    eor.l d7,d1
    and.l keep_from-keep_before(a5,d0.w),d1
    eor.l d7,d1
    move.l d1,(a1)
next_row:
    addq.l #4,a4
    subq.w #1,d5
    bne .same_tiles
    moveq #8,d5
    lea canvas_width*32-32(a4),a4
.same_tiles:
    dbra d6,shape_row
shape_done:
    move.w #canvas_height*8,(rt_canvas_top).w
    clr.w (rt_canvas_bottom).w
    movem.l (sp)+,d3-d7/a2-a6
    rts


; Pixels that stay have their bits set in the masks, and what is written is
; ((old ^ colour) & mask) ^ colour.
fill_row:
    beq .narrow
    move.l (a0),d1
    eor.l d7,d1
    and.l d3,d1
    eor.l d7,d1
    move.l d1,(a0)
    lsr.w #3,d2                         ; 4 bytes in the chain for each tile
    neg.w d2
    jmp fill_last+4(pc,d2.w)
.narrow:                                ; it ends in the tile it begins in
    or.l keep_from-keep_before(a5,d0.w),d3
    move.l (a0),d1
    eor.l d7,d1
    and.l d3,d1
    eor.l d7,d1
    move.l d1,(a0)
    bra next_row

flip_chain:
    eor.l d7,32*31(a0)
    eor.l d7,32*30(a0)
    eor.l d7,32*29(a0)
    eor.l d7,32*28(a0)
    eor.l d7,32*27(a0)
    eor.l d7,32*26(a0)
    eor.l d7,32*25(a0)
    eor.l d7,32*24(a0)
    eor.l d7,32*23(a0)
    eor.l d7,32*22(a0)
    eor.l d7,32*21(a0)
    eor.l d7,32*20(a0)
    eor.l d7,32*19(a0)
    eor.l d7,32*18(a0)
    eor.l d7,32*17(a0)
    eor.l d7,32*16(a0)
    eor.l d7,32*15(a0)
    eor.l d7,32*14(a0)
    eor.l d7,32*13(a0)
    eor.l d7,32*12(a0)
    eor.l d7,32*11(a0)
    eor.l d7,32*10(a0)
    eor.l d7,32*9(a0)
    eor.l d7,32*8(a0)
    eor.l d7,32*7(a0)
    eor.l d7,32*6(a0)
    eor.l d7,32*5(a0)
    eor.l d7,32*4(a0)
    eor.l d7,32*3(a0)
    eor.l d7,32*2(a0)
    eor.l d7,32*1(a0)
flip_last:
    move.l keep_before-keep_from(a5,d0.w),d3
    beq next_row
    and.l d7,d3
    eor.l d3,(a1)
    bra next_row


; Here the bits of the masks are those that change.
flip_row:
    beq .narrow
    and.l d7,d3
    eor.l d3,(a0)
    lsr.w #3,d2
    neg.w d2
    jmp flip_last+4(pc,d2.w)
.narrow:
    and.l keep_before-keep_from(a5,d0.w),d3
    and.l d7,d3
    eor.l d3,(a0)
    bra next_row

canvas_colours:
    dc.l $00000000,$11111111,$22222222,$33333333
    dc.l $44444444,$55555555,$66666666,$77777777
    dc.l $88888888,$99999999,$AAAAAAAA,$BBBBBBBB
    dc.l $CCCCCCCC,$DDDDDDDD,$EEEEEEEE,$FFFFFFFF
keep_before:                            ; the pixels before the first one
    dc.l $00000000,$F0000000,$FF000000,$FFF00000
    dc.l $FFFF0000,$FFFFF000,$FFFFFF00,$FFFFFFF0
keep_from:                              ; and those from the end on
    dc.l $FFFFFFFF,$0FFFFFFF,$00FFFFFF,$000FFFFF
    dc.l $0000FFFF,$00000FFF,$000000FF,$0000000F

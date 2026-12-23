; (image, frame, x, y, flags): appends the pieces of a frame to the list.
; A sprite table entry is y+128, size and link, attributes, x+128.
; The common case, one piece drawn unflipped, has its own short path.
hal_sprite:
    move.w (rt_args).w,d1
    cmpi.w #sprite_images,d1
    bcc .none
    lsl.w #2,d1
    lea sprite_table,a0
    movea.l (a0,d1.w),a0
    tst.w 6(a0)                         ; pieces - 1
    bne sprite_pieces
    tst.w (rt_args+8).w                 ; flags
    bne sprite_pieces
    move.w (rt_sprite_n).w,d0
    cmpi.w #MAX_SPRITES,d0
    bcc .none
    lea 12(a0),a1
    move.w (rt_args+2).w,d1             ; frame
    beq .first
    cmp.w 8(a0),d1
    bcc .first
    mulu.w 10(a0),d1
    adda.l d1,a1
.first:
    move.w (rt_args+4).w,d1             ; x
    cmpi.w #320,d1
    bge .none
    cmpi.w #-64,d1
    ble .none
    move.w d1,d2
    add.w 4(a1),d2                      ; right edge
    ble .none
    move.w (rt_args+6).w,d2             ; y
    cmpi.w #224,d2
    bge .none
    cmpi.w #-64,d2
    ble .none
    add.w 6(a1),d2                      ; bottom edge
    ble .none
    sub.w 6(a1),d2
    addi.w #128,d2
    addi.w #128,d1
    move.w d1,-(sp)
    move.w 4(a0),d1                     ; palette
    or.w 10(a1),d1                      ; tile
    move.w d0,a0
    adda.w a0,a0
    adda.w a0,a0
    adda.w a0,a0
    adda.w #rt_sprites&$FFFF,a0         ; sign-extends to the list
    move.w d2,(a0)+
    addq.w #1,d0                        ; the link is the following entry
    move.w 8(a1),d2
    or.w d0,d2
    move.w d2,(a0)+
    move.w d1,(a0)+
    move.w (sp)+,(a0)
    move.w d0,(rt_sprite_n).w
.none:
    rts

sprite_pieces:
    movem.l d3-d7/a2,-(sp)
    move.w (rt_sprite_n).w,d3
    move.w (rt_args+4).w,d4             ; x
    cmpi.w #320,d4
    bge .done
    cmpi.w #-64,d4
    ble .done
    move.w (rt_args+6).w,d5             ; y
    cmpi.w #224,d5
    bge .done
    cmpi.w #-64,d5
    ble .done
    move.w (rt_args+2).w,d0             ; frame
    cmp.w 8(a0),d0
    bcs .frame
    moveq #0,d0
.frame:
    mulu.w 10(a0),d0
    lea 12(a0,d0.l),a1
    move.w (rt_args+8).w,d7             ; flags
    move.w d3,d0
    lsl.w #3,d0
    lea (rt_sprites).w,a2
    adda.w d0,a2
    move.w 6(a0),d6                     ; pieces - 1
.piece:
    move.w (a1),d0                      ; dx
    btst #0,d7
    beq .x
    move.w (a0),d0                      ; width - dx - piece width
    sub.w (a1),d0
    sub.w 4(a1),d0
.x:
    add.w d4,d0
    cmpi.w #320,d0
    bge .next
    move.w d0,d2
    add.w 4(a1),d2
    ble .next
    move.w 2(a1),d1                     ; dy
    btst #1,d7
    beq .y
    move.w 2(a0),d1
    sub.w 2(a1),d1
    sub.w 6(a1),d1
.y:
    add.w d5,d1
    cmpi.w #224,d1
    bge .next
    move.w d1,d2
    add.w 6(a1),d2
    ble .next
    cmpi.w #MAX_SPRITES,d3
    bcc .done
    addi.w #128,d1
    move.w d1,(a2)+
    addq.w #1,d3                        ; the link is the following entry
    move.w 8(a1),d2
    or.w d3,d2
    move.w d2,(a2)+
    move.w 4(a0),d2                     ; palette
    or.w 10(a1),d2                      ; tile
    btst #0,d7
    beq .no_flip_x
    bset #11,d2
.no_flip_x:
    btst #1,d7
    beq .no_flip_y
    bset #12,d2
.no_flip_y:
    move.w d2,(a2)+
    addi.w #128,d0
    move.w d0,(a2)+
.next:
    lea 12(a1),a1
    dbra d6,.piece
.done:
    move.w d3,(rt_sprite_n).w
    movem.l (sp)+,d3-d7/a2
    rts

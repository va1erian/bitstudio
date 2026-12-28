; (image, frame, x, y, flags): appends the pieces of a frame to the list.
; A sprite table entry is y+128, size and link, attributes, x+128.
; The common case, one piece drawn unflipped, has its own short path. Many
; sprites in a row often show the same picture, so the last such piece is
; remembered, and drawing it again skips the tables.
hal_sprite:
    move.l (rt_args).w,d1               ; image and frame
    not.l d1                            ; nothing is remembered as 0
    cmp.l (rt_last_drawn).w,d1
    bne .look_up
    tst.w (rt_args+8).w                 ; flags
    bne .look_up
    move.w (rt_sprite_n).w,d0
    cmpi.w #MAX_SPRITES,d0
    bcs .place
    rts
.look_up:
    move.w (rt_args).w,d1
    cmpi.w #sprite_images,d1
    bcc .none
    add.w d1,d1
    add.w d1,d1
; if streams
    move.l (rt_args).w,(rt_args+12).w   ; as it was asked for, to be remembered
    lea stream_table,a1
    move.l (a1,d1.w),d0
    beq .all_there
    movea.l d0,a1
    lea sprite_table,a0
    movea.l (a0,d1.w),a0
    jsr stream_room
    bcs .none
    bra .there
.all_there:
; end if
    lea sprite_table,a0
    movea.l (a0,d1.w),a0
.there:
    move.w 6(a0),d0                     ; pieces - 1
    or.w (rt_args+8).w,d0               ; flags
    bne sprite_pieces
    move.w (rt_sprite_n).w,d0
    cmpi.w #MAX_SPRITES,d0
    bcc .none
    lea 12(a0),a1
    move.w (rt_args+2).w,d1             ; frame
    cmp.w 8(a0),d1
    bcc .first
    add.w d1,d1                         ; 12 bytes each, below 256 frames
    add.w d1,d1
    adda.w d1,a1
    add.w d1,d1
    adda.w d1,a1
.first:
; if streams
    move.l (rt_args+12).w,d1
; end if
; if no streams
    move.l (rt_args).w,d1
; end if
    not.l d1
    move.l d1,(rt_last_drawn).w
    move.l a1,(rt_last_piece).w
    move.l 8(a1),d1                     ; size, and tile
    or.w 4(a0),d1                       ; palette
    move.l d1,(rt_last_look).w
.place:
    ; With its corner on the screen it can be seen, whatever its size: as
    ; unsigned numbers, what is left of the screen or above it is past it too.
    move.w (rt_args+4).w,d1             ; x
    cmpi.w #320,d1
    bcc .beside
.across:
    move.w (rt_args+6).w,d2             ; y
    cmpi.w #224,d2
    bcc .above
.down:
    addi.w #128,d1
    addi.w #128,d2
    movea.w d0,a0
    adda.w a0,a0
    adda.w a0,a0
    adda.w a0,a0
    adda.w #rt_sprites&$FFFF,a0         ; sign-extends to the list
    move.w d2,(a0)+
    move.l (rt_last_look).w,(a0)+
    addq.w #1,d0                        ; the link is the following entry
    move.b d0,-3(a0)
    move.w d1,(a0)
    move.w d0,(rt_sprite_n).w
.none:
    rts
.beside:
    bpl .none
    movea.l (rt_last_piece).w,a1
    add.w 4(a1),d1                      ; right edge
    ble .none
    sub.w 4(a1),d1
    bra .across
.above:
    bpl .none
    movea.l (rt_last_piece).w,a1
    add.w 6(a1),d2                      ; bottom edge
    ble .none
    sub.w 6(a1),d2
    bra .down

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
; if over

; The same, in front of cells with priority: bit 15 of what a sprite table entry has for
; its tile (Genesis Software Manual, "Sprites"; jgenesis genesis-components/src/vdp/sprites.rs).
; Which of two sprites is on top is up to the list alone.
hal_sprite_over:
    move.w (rt_sprite_n).w,-(sp)
    jsr hal_sprite
    move.w (sp)+,d0
    move.w (rt_sprite_n).w,d1
    sub.w d0,d1                         ; entries that came
    beq .none
    lsl.w #3,d0
    lea (rt_sprites+4).w,a0
    adda.w d0,a0
    subq.w #1,d1
.entry:
    bset #7,(a0)
    addq.l #8,a0
    dbra d1,.entry
.none:
    rts
; end if

; Operations that only change the copies in RAM. Arguments are in rt_args.

; (layer, x, y, cell)
hal_set_cell:
    jsr cell_address
    move.w (rt_args+6).w,d1
    cmp.w (a0),d1
    beq .same                           ; nothing to upload
    move.w d1,(a0)
    lea (rt_dirty_front).w,a1
    tst.w (rt_args).w
    bne .mark
    lea (rt_dirty_back).w,a1
.mark:
    move.l (a1),d1
    bset d2,d1
    move.l d1,(a1)
.same:
    rts

; (layer, x, y) -> d0
hal_get_cell:
    jsr cell_address
    move.w (a0),d0
    rts

; a0: the shadow cell named by the arguments; d2: its row.
cell_address:
    move.w (rt_args+4).w,d2
    andi.w #31,d2
    move.w d2,d0
    lsl.w #7,d0
    move.w (rt_args+2).w,d1
    andi.w #63,d1
    add.w d1,d1
    add.w d1,d0
    lea (SHADOW_FRONT).l,a0
    tst.w (rt_args).w
    bne .front
    lea (SHADOW_BACK).l,a0
.front:
    adda.w d0,a0
    rts

; (layer, x, y): the map pixel at the screen's corner. The VDP's horizontal
; value moves the plane right, its vertical one moves it up.
hal_scroll:
    moveq #0,d0                         ; plane A shows layer 1
    tst.w (rt_args).w
    bne .front
    moveq #2,d0
.front:
    move.w (rt_args+2).w,d1
    neg.w d1
    lea (rt_hscroll).w,a0
    move.w d1,(a0,d0.w)
    lea (rt_vscroll).w,a0
    move.w (rt_args+4).w,(a0,d0.w)
    rts

; (index, color)
hal_set_color:
; if pictures
    tst.w (rt_picture).w
    bne .ignored
; end if
    move.w (rt_args).w,d0
    andi.w #63,d0
    add.w d0,d0
    lea (rt_palette).w,a0
    move.w (rt_args+2).w,(a0,d0.w)
    move.w #1,(rt_pal_dirty).w
.ignored:
    rts

; (level)
hal_fade:
    move.w (rt_args).w,d0
    cmpi.w #30,d0
    bls .ok
    moveq #30,d0
.ok:
    cmp.w (rt_fade).w,d0
    beq .same
    move.w d0,(rt_fade).w
    move.w #1,(rt_pal_dirty).w
.same:
    rts

; (stage): the display goes off at the next blank and stays off until the end
; of the frame, so the processor may write video memory all the time.
hal_stage:
    move.w #-1,(rt_canvas_free).w       ; loading may take longer than a blank
; if streams
    jsr send_all_frames
; end if
; if blanks
    move.w #1,(rt_uploads).w
; end if
    jsr look_before_blank               ; the interrupt of this blank may not
.spin:
    cmp.l (rt_vcount).w,d0
    beq .spin
; if lines
    jsr pause_lines
; end if
    move.w #VDP_HIDE,(VDP_CTRL).l
; if blanks
    clr.w (rt_uploads).w                ; what comes now is no matter of time
; end if
; Loads the stage in rt_args with the display off. stage_table has a pointer
; for each stage to 64 colours, the rows of its picture if there are any in
; the program, the number of loads, and for each load its
; source, the VDP command that sets the address, and the tiles less one. The
; source is the first of the pieces with these tiles if pictures are packed.
load_stage:
    move.l a2,-(sp)
; if streams
    jsr streams_load_stage
; end if
    move.w (rt_args).w,d0
    lsl.w #2,d0
    lea stage_table,a0
    movea.l (a0,d0.w),a0
    lea (rt_palette).w,a1
    moveq #63,d0
.colour:
    move.w (a0)+,(a1)+
    dbra d0,.colour
; if pictures
    move.w (a0)+,d0
    jsr set_picture
; end if
    move.w #1,(rt_pal_dirty).w
    ; Letters drawn for the last stage must not go up over the tiles of this one.
    move.w #$FFFF,(rt_letters_from).w
    clr.w (rt_letters_to).w
    clr.w (rt_letters_late).w
    lea (VDP_DATA).l,a2
; if packed
    movem.l d3-d5/a3-a5,-(sp)
    move.w (a0)+,d5
    bra .next_packed
.load_packed:
    movea.l (a0)+,a1
    move.l (a0)+,(VDP_CTRL).l
    move.w (a0)+,d3
.piece:
    jsr unpack_piece
    sub.w d1,d3
    subq.w #1,d1
    lea (pack_ram).l,a3
.unpacked_tile:
    move.l (a3)+,(a2)
    move.l (a3)+,(a2)
    move.l (a3)+,(a2)
    move.l (a3)+,(a2)
    move.l (a3)+,(a2)
    move.l (a3)+,(a2)
    move.l (a3)+,(a2)
    move.l (a3)+,(a2)
    dbra d1,.unpacked_tile
    tst.w d3
    bpl .piece
.next_packed:
    dbra d5,.load_packed
    movem.l (sp)+,d3-d5/a3-a5
; end if
; if not packed
    move.w (a0)+,d0
    bra .next
.load:
    movea.l (a0)+,a1
    move.l (a0)+,(VDP_CTRL).l
    move.w (a0)+,d1
.tile:
    move.l (a1)+,(a2)
    move.l (a1)+,(a2)
    move.l (a1)+,(a2)
    move.l (a1)+,(a2)
    move.l (a1)+,(a2)
    move.l (a1)+,(a2)
    move.l (a1)+,(a2)
    move.l (a1)+,(a2)
    dbra d1,.tile
.next:
    dbra d0,.load
; end if
; if pictures
    jsr keep_first_sprite
; end if
    movea.l (sp)+,a2
    rts

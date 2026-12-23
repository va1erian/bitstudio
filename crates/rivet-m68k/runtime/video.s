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
    move.w (rt_args).w,d0
    andi.w #63,d0
    add.w d0,d0
    lea (rt_palette).w,a0
    move.w (rt_args+2).w,(a0,d0.w)
    move.w #1,(rt_pal_dirty).w
    rts

; (level)
hal_fade:
    move.w (rt_args).w,d0
    cmpi.w #15,d0
    bls .ok
    moveq #15,d0
.ok:
    cmp.w (rt_fade).w,d0
    beq .same
    move.w d0,(rt_fade).w
    move.w #1,(rt_pal_dirty).w
.same:
    rts

; if maps
; Lines of maps (docs/architecture.md, "Playfields"). Only in programs that show them.
; The tables of each pool are one behind the other (src/codegen/data.rs), so a position
; is an index of up to 17 bits.

; (how, x, y, count, place, step, sheet)
hal_map_line:
    tst.w (rt_args+6).w
    beq .nothing
    movem.l d3-d7/a2-a5,-(sp)
    move.w (rt_args).w,d3
    andi.w #1,(rt_args).w
    jsr cell_address
    lea (rt_dirty_front).w,a4
    tst.w (rt_args).w
    bne .front
    lea (rt_dirty_back).w,a4
.front:
    moveq #0,d5
    btst #3,d3
    beq .below
    move.w #$8000,d5                    ; over sprites
.below:
    lea map_blocks,a1
    suba.l a2,a2                        ; no painting
    btst #2,d3
    beq .plain
    lea map_cells,a2
.plain:
    moveq #0,d0
    move.w (rt_args+8).w,d0
    add.l d0,d0
    lea map_places,a3
    adda.l d0,a3
    move.w (rt_args+12).w,d4
    move.w (rt_args+6).w,d6             ; the cells that are left
    ; Where the first cell is in its block.
    move.w (rt_args+4).w,d7
    andi.w #1,d7
    add.w d7,d7
    move.w (rt_args+2).w,d1
    andi.w #1,d1
    btst #1,d3
    bne .down

; To the right: d2 is the row.
    moveq #0,d3
    bset d2,d3
    move.w d7,(rt_args+4).w             ; what all cells of the line have in their block
    or.w d1,d7
    or.w (a3)+,d7
    move.w (rt_args+2).w,d1
    not.w d1
    andi.w #63,d1                       ; the cells up to the edge, less 1
.cell:
    moveq #0,d0
    move.w d7,d0
    add.l d0,d0
    moveq #0,d2
    move.w (a1,d0.l),d2
    cmpi.w #$FFFF,d2
    beq .empty
    add.w d4,d2
    move.l a2,d0
    beq .found
    add.l d2,d2
    move.w (a2,d2.l),d2
.found:
    tst.w d2
    beq .show
    or.w d5,d2
.show:
    cmp.w (a0)+,d2
    beq .same                           ; nothing to upload
    move.w d2,-2(a0)
    or.l d3,(a4)
.same:
    subq.w #1,d6
    beq .done
    dbra d1,.inside
    lea -128(a0),a0
    moveq #63,d1
.inside:
    bchg #0,d7
    beq .cell                           ; the second one of the block
    move.w (a3)+,d7
    or.w (rt_args+4).w,d7
    bra .cell
.empty:
    moveq #0,d2
    bra .show

; Down: the same, but for the way to the next cell and its row.
.down:
    moveq #0,d3
    bset d2,d3
    move.w d1,(rt_args+2).w
    or.w d1,d7
    or.w (a3),d7
    moveq #0,d0
    move.w (rt_args+10).w,d0
    add.l d0,d0
    movea.l d0,a5                       ; to the next block
    moveq #31,d1
    sub.w d2,d1
.down_cell:
    moveq #0,d0
    move.w d7,d0
    add.l d0,d0
    moveq #0,d2
    move.w (a1,d0.l),d2
    cmpi.w #$FFFF,d2
    beq .down_empty
    add.w d4,d2
    move.l a2,d0
    beq .down_found
    add.l d2,d2
    move.w (a2,d2.l),d2
.down_found:
    tst.w d2
    beq .down_show
    or.w d5,d2
.down_show:
    cmp.w (a0),d2
    beq .down_same
    move.w d2,(a0)
    or.l d3,(a4)
.down_same:
    lea 128(a0),a0
    rol.l #1,d3
    subq.w #1,d6
    beq .done
    dbra d1,.down_inside
    lea -4096(a0),a0
    moveq #31,d1
.down_inside:
    bchg #1,d7
    beq .down_cell
    adda.l a5,a3
    move.w (a3),d7
    or.w (rt_args+2).w,d7
    bra .down_cell
.down_empty:
    moveq #0,d2
    bra .down_show
.done:
    movem.l (sp)+,d3-d7/a2-a5
.nothing:
    rts
; end if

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

; (layer, x, y)
hal_show_canvas:
    ; A picture that is complete but in no cell yet makes way for this one, or the
    ; sets would change places in the middle of it. First nothing more may come.
    clr.w (rt_canvas_waits).w
    clr.w (rt_canvas_there).w
    move.l (rt_args).w,(rt_canvas_layer).w
    move.w (rt_args+4).w,(rt_canvas_y).w
    move.w #canvas_tiles,(rt_canvas_waits).w
    rts

hal_canvas_left:
    move.w (rt_canvas_waits).w,d0
    bne .left
    tst.w (rt_canvas_there).w
    beq .left
    ; The last tiles went up during this frame, which can still show them.
    movem.l d3-d5/a2,-(sp)
    jsr place_canvas
    movem.l (sp)+,d3-d5/a2
    moveq #0,d0
.left:
    rts

; The end of the vertical interrupt in a frame that is late: the canvas goes on.
; The program is in the middle of its work, and that does not touch the VDP.
send_canvas_meanwhile:
    tst.w (rt_canvas_waits).w
    beq .none
    tst.l (rt_canvas_rows).w            ; its tiles are still on the screen
    bne .none
    movem.l d0-d2/d4/a0,-(sp)
    jsr send_canvas
    movem.l (sp)+,d0-d2/d4/a0
; if lines
    move.l #CMD_CRAM,(VDP_CTRL).l       ; as restart_lines left it, for next_line
; end if
.none:
    rts

; Sends the next tiles of the canvas to the set that is not on the screen,
; unless letters or colours (d7.b) go up in this blank, and then the letters.
; Some must wait.
upload_canvas:
    tst.b d7
    bne .none
    tst.w (rt_letters_to).w
    bne .none
    jsr send_canvas
.none:
    jmp upload_letters

send_canvas:
    move.w (rt_canvas_waits).w,d1
    move.w #canvas_tiles,d0             ; how many are there already
    sub.w d1,d0
    move.w #CANVAS_PER_BLANK,d2
; if streams
    sub.w (rt_stream_spent).w,d2        ; frames of sprites went first
    bls .none
; end if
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
    jmp dma
; if streams
.none:
    rts
; end if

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

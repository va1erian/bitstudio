; if maps
; Lines of maps (docs/architecture.md, "Playfields"). Only in programs that show them.
;
; maps.rs writes what stands for `; read place`, which gets number A of the places, and
; for `; cell`, which is map_cell.s for one cell of a block. The loops take both cells
; that a line has in a block in turn, so a place is looked up for every second cell.
;
; A line down puts its cells into the list of cells.s. One to the right marks its row: to
; note each cell takes a quarter longer, and the whole row is sent as fast.
MAP_SHOWN_OVER = $2000  ; what makes a cell one over sprites

LINE_LEFT = HAL3        ; cells after those before the next edge of the playfield
LINE_PLACE = HAL4       ; of the next block
LINE_STEP = HAL5
LINE_SHEET = HAL6       ; less 1
LINE_OVER = T0
LINE_PAINTED = T1       ; bit 15: the sheet is a painting
LINE_RUN = T2           ; cells before the next edge of the playfield
LINE_CELL = T3          ; the first cell that the line has in this block, in the pool of
LINE_HALF = T4          ; blocks, and in the block
LINE_CHANGED = T5       ; to the right: how many cells changed
LINE_LIST = T5          ; down: the end of the list,
LINE_FROM = T6          ; and where it was before

; (how, x, y, count, place, step, sheet)
rt_map_line:
    lda.b HAL3          ; at most 256 down, as high as a map can be: see `CELLS`
    bne @something
    rtl
@something:
    ldy.b HAL0
    tya
    and #$0001
    sta.b HAL0          ; the layer alone, for `cell_offset` and `mark_row`
    jsr.w cell_offset
; if letter layer
    lda.b HAL0
    beq @no_letters
    lda.b HAL3
    jsr.w uncover_line
@no_letters:
; end if
    phx
    dec.b LINE_SHEET
    tya
    and #$0008
    beq @below
    lda #MAP_SHOWN_OVER
@below:
    sta.b LINE_OVER
    tya
    and #$0004
    beq @plain
    lda #$8000
@plain:
    sta.b LINE_PAINTED
    tya
    ply
    and #$0002
    jne @line_down

    stz.b LINE_CHANGED
    lda.b HAL2
    and #$0001
    asl
    sta.b LINE_HALF
    lda.b HAL1
    jsr.w begin_line
    jcs @right_second
@right:
    lda.b LINE_PLACE
    inc.b LINE_PLACE
; read place
    ora.b LINE_HALF
    sta.b LINE_CELL
; cell 0 right
@right_second:
; cell 1 right
    jmp @right

; The line goes on in the other map, where a block begins as well.
@right_edge:
    lda.b LINE_LEFT
    beq @right_done
    lda #32
    jsr.w run_to_edge
    tya
    sec
    sbc #$0040
    eor #$0800
    tay
    jmp @right
@right_done:
    lda.b LINE_CHANGED
    beq @no_change
    jsr.w mark_row
@no_change:
    rtl

@line_down:
    lda.b LINE_LEFT
    pha
    ; A list without room for all cells is never sent, and may be written over.
    asl
    asl
    adc.w CELLS_END     ; the carry is clear
    ldx.w CELLS_END
    cmp #CELLS_FULL+1
    bcc @room
    ldx #0
@room:
    stx.b LINE_LIST
    stx.b LINE_FROM
    lda.b HAL1
    and #$0001
    sta.b LINE_HALF
    lda.b HAL2
    jsr.w begin_line
    jcs @down_second
@down:
    lda.b LINE_PLACE
    tax
    clc
    adc.b LINE_STEP
    sta.b LINE_PLACE
    txa
; read place
    ora.b LINE_HALF
    sta.b LINE_CELL
; cell 0 down
@down_second:
; cell 2 down
    jmp @down

; The line goes on at the top of the playfield, where a block begins as well.
@down_edge:
    lda.b LINE_LEFT
    beq @down_done
    lda #32
    jsr.w run_to_edge
    tya
    sec
    sbc #$0800
    tay
    jmp @down
@down_done:
    ply                 ; how many cells it had
    lda.b LINE_LIST
    cmp.b LINE_FROM
    beq @listed
    ldx.b LINE_FROM
    bne @check
    ldx.w CELLS_END
    bne @no_room
@check:
    cmp #CELLS_FULL+1
    bcc @fits
@no_room:
    lda #CELLS_FULL+4
@fits:
    sta.w CELLS_END
    ; The rows of the line, for `drop_list`.
    ldx #0
    lda.b HAL0
    bne @front
    ldx #LISTED_BACK-LISTED_FRONT
@front:
    stx.b T0
    lda.b HAL2
    and #$001F
    asl                 ; which clears the carry
    ora.b T0
    tax
    lda.b T0
    adc #64
    sta.b T0            ; behind the last row, and never 0
@row:
    sta.w LISTED_FRONT,x
    inx
    inx
    cpx.b T0
    beq @first_row
@marked:
    dey
    bne @row
@listed:
    rtl
@first_row:
    txa
    sbc #64             ; equal numbers set the carry
    tax
    lda.b T0
    bra @marked

; For a line that begins at A along its way: takes the cells before the first edge of a
; playfield, which is two maps of 32 by 32 cells side by side. If the first cell is the
; second one of a block, the carry is set and the block looked up.
begin_line:
    pha
    and #$001F
    eor #$FFFF
    sec
    adc #32
    jsr.w run_to_edge
    pla
    lsr
    bcc @even
    lda.b LINE_PLACE
    pha
    clc
    adc.b LINE_STEP
    sta.b LINE_PLACE
    pla
; read place
    ora.b LINE_HALF
    sta.b LINE_CELL
    sec
@even:
    rts

; Takes A cells from those that are left, or all.
run_to_edge:
    cmp.b LINE_LEFT
    bcc @fits
    lda.b LINE_LEFT
@fits:
    sta.b LINE_RUN
    lda.b LINE_LEFT
    sec
    sbc.b LINE_RUN
    sta.b LINE_LEFT
    rts
; end if

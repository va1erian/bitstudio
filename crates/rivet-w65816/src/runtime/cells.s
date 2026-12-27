; The cells of the playfields: the shadow maps, and a list of what changed in them.
;
; A changed cell goes into CELLS as a video memory address and a value. One DMA
; sends the list: in mode 4 it writes to $2116, $2117, $2118 and $2119 in turn, so
; it sets the address of each word itself (ares `sfc/cpu/dma.cpp`,
; `Channel::transfer`, and `sfc/ppu/io.cpp`; jgenesis `snes-core/src/memory/dma.rs`).
; That is 32 master cycles a cell, as little as in a whole row. Only when the list
; is full, the rows of further cells are marked, and go up after it (frame.s).

; The list holds CELLS_FULL bytes at most, which canvas.rs works out, and is sent
; whole or not at all.

; The two maps in video memory are the other way round than in work RAM: offset
; $0000 is word $4800, offset $1000 is word $4000.
CELL_VRAM = $4800

; A = byte offset of cell (HAL1, HAL2) of layer HAL0 in the shadow maps. A row
; is 64 bytes; the second screen starts $800 bytes up.
cell_offset:
    lda.b HAL2
    and #$001F
    xba
    lsr
    lsr
    sta.b T0            ; row * 64
    lda.b HAL1
    and #$003F
    asl
    cmp #$0040
    bcc @first
    adc #$07BF          ; the carry makes it $800 - $40
@first:
    ora.b T0
    ldx.b HAL0
    beq @back
    ora #$1000
@back:
    tax
    rts

rt_set_cell:
    lda.b HAL2          ; cell_offset, written out: a call would be 7% of this
    and #$001F
    xba
    lsr
    lsr
    sta.b T0
    lda.b HAL1
    and #$003F
    asl
    cmp #$0040
    bcc @first
    adc #$07BF
@first:
    ora.b T0
    ldx.b HAL0
    beq @back
    ora #$1000
@back:
    tax
    lda.b HAL3
    cmp.w MAP,x
    beq @same           ; nothing to upload
    sta.w MAP,x
    ldy.w CELLS_END
    cpy #CELLS_FULL
    bcs @full
    sta.w CELLS+2,y
    txa
    lsr                 ; X is even: the carry is clear from here on
    eor #CELL_VRAM
    sta.w CELLS,y
    tya
    adc #4
    sta.w CELLS_END
@same:
    rtl
@full:
    jsr.w mark_row
    rtl

; Row HAL2 of layer HAL0 has changed.
mark_row:
    lda.b HAL2
    and #$001F
    asl
    tax
    ldy.b HAL0
    bne @front
    lda.l dirty_low,x
    tsb.b DIRTY
    lda.l dirty_high,x
    tsb.b DIRTY+2
    rts
@front:
    lda.l dirty_low,x
    tsb.b DIRTY+4
    lda.l dirty_high,x
    tsb.b DIRTY+6
    rts

; The 32-bit mask of each row, as two words.
dirty_low:
    .word $0001, $0002, $0004, $0008, $0010, $0020, $0040, $0080
    .word $0100, $0200, $0400, $0800, $1000, $2000, $4000, $8000
    .word 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
dirty_high:
    .word 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
    .word $0001, $0002, $0004, $0008, $0010, $0020, $0040, $0080
    .word $0100, $0200, $0400, $0800, $1000, $2000, $4000, $8000

rt_get_cell:
    jsr.w cell_offset
    lda.w MAP,x
    rtl

; Before the blank: a cell in the list whose row is marked as well may have
; changed again since the list was full. The row can have to wait for a later blank,
; so the list must not show the older value until then.
refresh_cells:
    lda.b DIRTY
    ora.b DIRTY+2
    ora.b DIRTY+4
    ora.b DIRTY+6
    beq @done
    ldx.w CELLS_END
    beq @done
@cell:
    lda.w CELLS-4,x
    eor #CELL_VRAM
    asl
    tay
    lda.w MAP,y
    sta.w CELLS-2,x
    dex
    dex
    dex
    dex
    bne @cell
@done:
    rts

; In the blank, data bank 0: sends the list. It goes before the rows, which hold
; newer values if both have a cell.
upload_cells:
    lda.l $7E0000+CELLS_END
    beq @none
    sta $4305
    lda #$1604          ; four registers, from $2116 on
    sta $4300
    lda #CELLS
    sta $4302
    lda #0
    sta.l $7E0000+CELLS_END
    sep #$20
    .a8
    lda #$80
    sta $2115
    lda #$7E
    sta $4304
    lda #$01
    sta $420B
    rep #$20
    .a16
@none:
    rts

; The cells of the playfields: the shadow maps, and a list of what changed in them.
;
; A changed cell goes into CELLS as a video memory address and a value. One DMA
; sends the list: in mode 4 it writes to $2116, $2117, $2118 and $2119 in turn, so
; it sets the address of each word itself (ares `sfc/cpu/dma.cpp`,
; `Channel::transfer`, and `sfc/ppu/io.cpp`; jgenesis `snes-core/src/memory/dma.rs`).
; That is 32 master cycles a cell, as little as in a whole row. If more cells change
; than the list holds, all their rows are marked instead, to go up whole (frame.s).

; The list holds CELLS_FULL bytes at most, which canvas.rs works out, and is sent
; whole or not at all. CELLS_END says how many, or is one of these:
; CELLS_FULL+4 if there were more, and CELLS_SENT until the blank is over.
CELLS_SENT = $8000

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

; Row and offset are worked out as in `cell_offset`: a call would be 7% of this.
; Each layer has a way of its own to the list, which saves another test. With a layer for
; letters, pictures in the front layer cost next to nothing as long as there are none.
rt_set_cell:
    lda.b HAL2
    and #$001F
    asl
    tay                 ; where the row is among those LISTED
    xba
    lsr
    lsr
    lsr
    sta.b T0            ; row * 64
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
    tax
    lda.b HAL3
; if letter layer
    bit.w LETTERS_NONE
    beq @letters        ; not a picture, or there are letters
; end if
    cmp.w MAP,x
    beq @same           ; nothing to upload
; if letter layer
@front:
; end if
    sta.w MAP,x
    txa
    lsr                 ; X is even: the carry is clear from here on
    eor #CELL_VRAM      ; never 0
    sta.w LISTED_FRONT,y
    bra @list
@back:
    tax
    lda.b HAL3
    cmp.w MAP,x
    beq @same
    sta.w MAP,x
    txa
    lsr
    eor #CELL_VRAM
    sta.w LISTED_BACK,y
@list:
    ldy.w CELLS_END
    cpy #CELLS_FULL
    bcs @full
    sta.w CELLS,y
    lda.b HAL3
    sta.w CELLS+2,y
    tya
    adc #4
    sta.w CELLS_END
@same:
    rtl
@full:
    lda #CELLS_FULL+4
    sta.w CELLS_END
    rtl
; if letter layer
@letters:               ; most cells have none and get none: no call for those
    bit #$13FF
    beq @blank
    bit #$1000
    beq @split
@blank:
    lda.l FRONT_LETTERS,x
    beq @apart
@split:
    jsr.w split_cell
@apart:
    lda.b HAL3
    cmp.w MAP,x
    bne @front
    rtl
; end if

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
; if letter layer
    bne @there
    cpx #$1000
    bcc @there          ; of the back layer, and 0
    lda.l FRONT_LETTERS,x
@there:
; end if
    rtl

; Before the blank: if there were more cells than the list holds, marks the rows of
; all of them and drops the list. A row must not go up twice, as cells and whole.
drop_full_list:
    lda.w CELLS_END
    cmp #CELLS_FULL+1
    bcc list_stays
; Marks the rows of all cells in the list instead.
drop_list:
    stz.w CELLS_END
    ldy #LISTED_BACK
    ldx #DIRTY
    jsr.w mark_listed
    ldy #LISTED_FRONT
    ldx #DIRTY+4
    jsr.w mark_listed
    jmp clear_listed
list_stays:
    rts

; Marks the rows in the table at Y in the 32 bits at X of the direct page.
mark_listed:
    jsr.w @word
    inx
    inx
@word:
    lda #16
    sta.b T0
@row:
    lda.w 0,y
    cmp #1              ; the carry: whether it is one
    ror.b T1            ; the first row ends up in bit 0
    iny
    iny
    dec.b T0
    bne @row
    lda.b 0,x
    ora.b T1
    sta.b 0,x
    rts

clear_listed:
    ldx #62
@row:
    stz.w LISTED_BACK,x
    stz.w LISTED_FRONT,x
    dex
    dex
    bpl @row
    rts

; In the blank, data bank 0: sends the list.
upload_cells:
    lda.l WORK+CELLS_END
    beq @none
    sta $4305
    lda #$1604          ; four registers, from $2116 on
    sta $4300
    lda #CELLS
    sta $4302
    lda #CELLS_SENT
    sta.l WORK+CELLS_END
    sep #$20
    .a8
    lda #$80
    sta $2115
    lda #^WORK
    sta $4304
    lda #$01
    sta $420B
    rep #$20
    .a16
@none:
    rts

; After the blank: a list that went up is empty. One that waits for letters stays.
empty_sent_list:
    lda.w CELLS_END
    bpl @stays
    stz.w CELLS_END
    jmp clear_listed
@stays:
    rts

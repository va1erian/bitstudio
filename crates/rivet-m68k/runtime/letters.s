; Letters of their own width. They are drawn into a copy of their tiles in work
; RAM, at `letter_ram`, which the vertical blank sends to video memory.

; What a blank sends at most. It is as much as 24 rows of cells, 15 lines of the
; blank by the count in frame.s, and leaves room for the sprites before it.
LETTERS_PER_BLANK equ 96

; (tile, letter, x)
hal_draw_letter:
    movem.l d3-d5,-(sp)
    move.w (rt_args).w,d0
    cmp.w (rt_letters_from).w,d0
    bcc .after
    move.w d0,(rt_letters_from).w
.after:
    cmp.w (rt_letters_to).w,d0
    bcs .before
    move.w d0,d1
    addq.w #1,d1
    move.w d1,(rt_letters_to).w
.before:
    lsl.w #5,d0
    lea (letter_ram).l,a1
    adda.w d0,a1
    move.w (rt_args+2).w,d0
    lsl.w #5,d0
    lea letter_pictures,a0
    move.l (a0),d3                      ; paper, all the space consists of
    adda.w d0,a0
    moveq #7,d2
    moveq #-1,d4
    move.w (rt_args+4).w,d1             ; a row is a long, 4 bits a pixel
    bmi .cut
    lsl.w #2,d1
    lsr.l d1,d4
    not.l d4                            ; the pixels that stay
.row:
    move.l (a0)+,d0
    lsr.l d1,d0
    move.l (a1),d5
    and.l d4,d5
    or.l d5,d0
    move.l d0,(a1)+
    dbra d2,.row
    movem.l (sp)+,d3-d5
    rts
.cut:                                   ; the letter began in the tile before
    neg.w d1
    lsl.w #2,d1
    lsl.l d1,d4
    not.l d4
    and.l d4,d3                         ; paper right of it
.cut_row:
    move.l (a0)+,d0
    lsl.l d1,d0
    or.l d3,d0
    move.l d0,(a1)+
    dbra d2,.cut_row
    movem.l (sp)+,d3-d5
    rts

; Sends the tiles drawn into since the last blank, as one run. Cells must not
; show a tile before it is there: if some remain, rt_letters_late keeps the rows
; back. Three blanks are enough for all tiles, so rows go up in every third one
; whatever remains, and no program can stop them for good.
upload_letters:
    move.w (rt_letters_from).w,d0
    move.w (rt_letters_to).w,d2
    sub.w d0,d2
    bls .none
    cmpi.w #LETTERS_PER_BLANK,d2
    bls .last
    move.w #LETTERS_PER_BLANK,d2
    move.w d0,d1
    add.w d2,d1
    move.w d1,(rt_letters_from).w
    addq.w #1,(rt_letters_late).w
    cmpi.w #3,(rt_letters_late).w
    bne .send
    clr.w (rt_letters_late).w
    bra .send
.last:
    move.w #$FFFF,(rt_letters_from).w
    clr.w (rt_letters_to).w
    clr.w (rt_letters_late).w
.send:
    moveq #0,d1
    move.w d0,d1
    lsl.w #5,d1
    add.l #letter_ram&$00FFFFFF,d1
    lsl.w #4,d2                         ; words
    addi.w #letter_first,d0
    mulu #32,d0                         ; the address in video memory
    lsl.l #2,d0                         ; its bits 14 and 15 go to 0 and 1
    lsr.w #2,d0
    swap d0
    addi.l #CMD_VRAM,d0
    jsr dma
.none:
    rts

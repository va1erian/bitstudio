; if lines
; Lines of the picture with a value of their own (docs/architecture.md, "Lines").
; Only in programs that have values for lines.
;
; Scroll is a table in video memory with an entry for every line (Genesis
; Software Manual, "VDP Registers", $8B). The colour is sent by the horizontal
; interrupt, which register $8A keeps away from the lines that change nothing.
;
; `line_ram` holds 224 words of each channel, 0 the colours as they were asked
; for, 1 and 2 the scroll as the VDP wants it, and then the two lists.
LINES       equ 224
LINE_BYTES  equ 2*LINES
line_lists  equ line_ram+3*LINE_BYTES

; What the interrupt reads: the colour of line 0, then for each interrupt the
; colour that the next one sends and the register write for the time after it,
; because the VDP reads register $8A when it counts down to the next one. Every
; change of colour is an interrupt, and so are lines 0 and 1 always.
LIST_BYTES  equ 2+4*(LINES+1)
NO_MORE     equ $8AFF

; Where in a line a division has to wait for its end (src/line_ends.rs), and where
; that is over: just behind the interrupt, at $A5. An instruction that ends more than
; 40 cycles after that makes its colour late (measured). `divu` takes up to 140
; cycles and `divs` 158 (M68000 User's Manual, "Instruction Execution Times"), with
; some 25 for the operand, the look at the counter and the refresh of memory. A step
; of the counter is 16/7 cycles, and the rest is for the Z80, which stops the 68000
; for 10 cycles whenever it reads the ROM: for a drum, once in some 65 cycles
; (z80_drum.s). Earlier than this makes no fewer lines late (measured).
DIVU_WAITS  equ $60
DIVS_WAITS  equ $52
LINE_ENDED  equ $A6

rt_lines_used  equ rt_base+$406 ; byte: a bit for each channel ever written
rt_lines_new   equ rt_base+$407 ; byte: those to present
rt_line_list   equ rt_base+$408 ; long: the list shown, or 0
rt_line_at     equ rt_base+$40C ; long: where the interrupt is in it
rt_line_next   equ rt_base+$410 ; word: the colour it sends next
rt_line_fade   equ rt_base+$412 ; word: the brightness the list is for

; (channel, y, count, from, add)
hal_lines:
    move.w (rt_args+4).w,d2
    beq .nothing
    move.w (rt_args).w,d0
    bset d0,(rt_lines_used).w
    bset d0,(rt_lines_new).w
    lea (line_ram).l,a1
    move.w d0,d1                        ; times LINE_BYTES, which is 512-64: a
    lsl.w #3,d1                         ; multiplication would hold up a colour
    sub.w d0,d1
    lsl.w #6,d1
    adda.w d1,a1
    move.w (rt_args+2).w,d1
    add.w d1,d1
    adda.w d1,a1
    lea line_values,a0
    move.w (rt_args+6).w,d1
    add.w d1,d1
    adda.w d1,a0
    move.w (rt_args+8).w,d1
    move.l d3,-(sp)
    tst.w (rt_args+6).w
    beq .fill                           ; from the zeros
    move.w d2,d3
    andi.w #3,d2                        ; first what does not make four
    lsr.w #2,d3
    tst.w d0
    bne .scroll
    bra .colour_next
.colour:
    move.w (a0)+,d0
    add.w d1,d0
    move.w d0,(a1)+
.colour_next:
    dbra d2,.colour
    bra .colours_next
.colours:
    move.w (a0)+,d0
    add.w d1,d0
    move.w d0,(a1)+
    move.w (a0)+,d0
    add.w d1,d0
    move.w d0,(a1)+
    move.w (a0)+,d0
    add.w d1,d0
    move.w d0,(a1)+
    move.w (a0)+,d0
    add.w d1,d0
    move.w d0,(a1)+
.colours_next:
    dbra d3,.colours
    move.l (sp)+,d3
.nothing:
    rts
.fill:
    tst.w d0
    beq .value
    neg.w d1
.value:
    move.w d1,d3
    swap d3
    move.w d1,d3
    lsr.w #1,d2
    bcc .pairs
    move.w d1,(a1)+
.pairs:
    moveq #3,d0
    and.w d2,d0
    lsr.w #2,d2
    bra .pair_next
.pair:
    move.l d3,(a1)+
.pair_next:
    dbra d0,.pair
    bra .pairs_next
.eight:
    move.l d3,(a1)+
    move.l d3,(a1)+
    move.l d3,(a1)+
    move.l d3,(a1)+
.pairs_next:
    dbra d2,.eight
    move.l (sp)+,d3
    rts
.scroll:                                ; the VDP moves the plane right
    neg.w d1
    bra .line_next
.line:
    move.w d1,d0
    sub.w (a0)+,d0
    move.w d0,(a1)+
.line_next:
    dbra d2,.line
    bra .lines_next
.lines:
    move.w d1,d0
    sub.w (a0)+,d0
    move.w d0,(a1)+
    move.w d1,d0
    sub.w (a0)+,d0
    move.w d0,(a1)+
    move.w d1,d0
    sub.w (a0)+,d0
    move.w d0,(a1)+
    move.w d1,d0
    sub.w (a0)+,d0
    move.w d0,(a1)+
.lines_next:
    dbra d3,.lines
    move.l (sp)+,d3
    rts

; Before the blank: everything that takes long.
prepare_lines:
    btst #0,(rt_lines_used).w
    beq .scroll
    bclr #0,(rt_lines_new).w
    bne .list
    move.w (rt_fade).w,d0
    cmp.w (rt_line_fade).w,d0
    beq .scroll
.list:
    jsr list_colours
.scroll:
    ; From the first time on that one plane has lines, so does the other: the
    ; table is for both.
    move.b (rt_lines_used).w,d0
    andi.b #6,d0
    beq .none
    moveq #1,d2                         ; the back plane's channel, B in rt_hscroll
    lea (line_ram+LINE_BYTES).l,a0
    lea (rt_hscroll+2).w,a1
    jsr .plane
    moveq #2,d2
    lea (line_ram+2*LINE_BYTES).l,a0
    lea (rt_hscroll).w,a1
.plane:
    btst d2,(rt_lines_used).w
    bne .own
    move.w (a1),d0
    btst #7,(rt_lines_used).w           ; the first time, whatever it is
    beq .fill
    cmp.w (a0),d0
    beq .none
.fill:
    bset d2,(rt_lines_new).w
    move.w d0,d1
    swap d0
    move.w d1,d0
    moveq #LINES/8-1,d1
.fill_next:
    move.l d0,(a0)+
    move.l d0,(a0)+
    move.l d0,(a0)+
    move.l d0,(a0)+
    dbra d1,.fill_next
.none:
    rts
.own:
    move.w (a0),(a1)                    ; EndFrame writes this one as before
    rts

; Makes the list that is not shown from the colours at the present brightness,
; and shows it from the next blank on.
list_colours:
    movem.l d7/a3,-(sp)                 ; in two, as in `hal_end_frame`
    movem.l d5-d6,-(sp)
    move.w (rt_fade).w,d0
    move.w d0,(rt_line_fade).w
    lsl.w #3,d0
    lea fade_table,a2
    adda.w d0,a2
    lea (line_lists).l,a1
    cmpa.l (rt_line_list).w,a1
    bne .free
    lea LIST_BYTES(a1),a1
.free:
    move.l a1,d7
    lea (line_ram).l,a0
    jsr .colour
    move.w (a0),d6
    jsr .colour
    movea.l a0,a3                       ; behind the line of the last interrupt
    move.w #LINES-3,d5
.same:
    cmp.w (a0)+,d6
    dbne d5,.same
    beq .end
    move.l a0,d0
    sub.l a3,d0
    lsr.w #1,d0
    addi.w #$8A00-1,d0                  ; the lines between the two
    move.w d0,(a1)+
    movea.l a0,a3
    move.w -(a0),d6
    jsr .colour
    dbra d5,.same
.end:
    move.w #NO_MORE,(a1)+
    clr.w (a1)+                         ; never sent
    move.w #NO_MORE,(a1)
    move.l d7,(rt_line_list).w
    movem.l (sp)+,d5-d6
    movem.l (sp)+,d7/a3
    rts
.colour:                                ; from (a0)+ to (a1)+
    cmpi.w #15,(rt_line_fade).w
    bne .dim
    move.w (a0)+,(a1)+
    rts
.dim:
    moveq #0,d3
    jmp fade_colours

; In the blank, with the interrupt off: the columns that changed. An entry is a
; word for plane A and one for B.
upload_line_scroll:
    move.b (rt_lines_used).w,d0
    andi.b #6,d0
    beq .none
    bset #7,(rt_lines_used).w
    lea (VDP_CTRL).l,a0
    move.w #$8B03,(a0)                  ; scroll by the line
    move.w #$8F04,(a0)
    bclr #2,(rt_lines_new).w
    beq .back
    move.l #CMD_VRAM|((VRAM_HSCROLL&$3FFF)<<16)|(VRAM_HSCROLL>>14),d0
    move.l #(line_ram+2*LINE_BYTES)&$00FFFFFF,d1
    move.w #LINES,d2
    jsr dma
.back:
    bclr #1,(rt_lines_new).w
    beq .done
    move.l #CMD_VRAM|(((VRAM_HSCROLL+2)&$3FFF)<<16)|(VRAM_HSCROLL>>14),d0
    move.l #(line_ram+LINE_BYTES)&$00FFFFFF,d1
    move.w #LINES,d2
    jsr dma
.done:
    move.w #$8F02,(VDP_CTRL).l
.none:
    rts

; Once the beam has left the border below: what is above the picture has the
; colour of its first line.
show_first_colour:
    move.l (rt_line_list).w,d0
    beq .none
    movea.l d0,a0
    move.l #CMD_CRAM,(VDP_CTRL).l
    move.w (a0),(VDP_DATA).l
.none:
    rts

; After the last upload: lets the interrupt go on.
resume_lines:
    tst.l (rt_line_list).w
    beq .none
    move.w #$8014,(VDP_CTRL).l          ; full palette, horizontal interrupt
    move.l #CMD_CRAM,(VDP_CTRL).l
.none:
    move.w #$2300,sr
    rts

; Before a stage is loaded, right after the vertical interrupt: from here on
; neither interrupt writes to the VDP, or it would cut an upload in two. The next
; EndFrame makes the list again, as for another brightness.
pause_lines:
    clr.l (rt_line_list).w
    move.w #$FFFF,(rt_line_fade).w
    move.w #$8004,(VDP_CTRL).l          ; full palette, no horizontal interrupt
    rts

; In the vertical interrupt, so that a game that misses it keeps its colours:
; back to the first line. The first two interrupts are at lines 0 and 1.
restart_lines:
    tst.l (rt_line_list).w
    beq .none
    move.l a0,-(sp)
    movea.l (rt_line_list).w,a0
    move.w (a0)+,(rt_line_next).w
    move.l a0,(rt_line_at).w
    movea.l (sp)+,a0
    move.w #$8A00,(VDP_CTRL).l
    move.l #CMD_CRAM,(VDP_CTRL).l       ; a register write changes the address
.none:
    rts

; The horizontal interrupt, at the end of the line before. The colour comes
; first, as the beam is about to return.
next_line:
    move.w (rt_line_next).w,(VDP_DATA).l
    move.l a0,-(sp)
    movea.l (rt_line_at).w,a0
    move.w (a0)+,(rt_line_next).w
    move.w (a0)+,(VDP_CTRL).l
    move.l a0,(rt_line_at).w
    movea.l (sp)+,a0
    move.l #CMD_CRAM,(VDP_CTRL).l
    rte
; end if

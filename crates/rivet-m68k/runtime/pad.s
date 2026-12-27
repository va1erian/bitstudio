; (player) -> d0
hal_pad:
    move.w (rt_args).w,d0
    andi.w #1,d0
    add.w d0,d0
    lea (rt_turn).w,a0
    move.w (a0,d0.w),d0
    rts

; At the end of a turn: what hal_pad gives in the next one, the buttons held now or
; down since the last turn, however shortly. The high byte has those that the last turn
; already had and that went down again, which the program could not tell otherwise. A
; blank may add to rt_presses at any time: only what was taken is cleared.
take_pads:
    lea (rt_turn).w,a0
    lea (rt_presses).w,a1
    jsr .one                            ; then the second pad
.one:
    move.w (a1),d0
    eor.w d0,(a1)+
    move.w d0,d1
    and.w (a0),d1                       ; down again; rt_presses has no high byte
    lsl.w #8,d1
    or.w d1,d0
    or.w rt_pads-rt_presses-2(a1),d0
    move.w d0,(a0)+
    rts

; For what waits for a blank: waits until two lines of the picture are left and looks
; at the pads then, where there is nothing else to do. Looks that are only at the ends
; of hal_end_frame, or after what a blank sends, can be more than a frame apart, and
; a short press would fit between them. Returns in d0 the count of blanks from before
; all of it, to wait for the next with. Changes d1, d2 and a0.
look_before_blank:
    move.l (rt_vcount).w,-(sp)
    cmpi.b #$FF,(VDP_VCOUNTER).l        ; the last line of a blank: no need to wait
    beq .look
.line:
    move.l (sp),d0
    cmp.l (rt_vcount).w,d0              ; the blank has come
    bne .done
    move.b (VDP_VCOUNTER).l,d0          ; no line of a blank reads $DE or $DF
    cmpi.b #$DF,d0                      ; too late: looking would hold up the uploads
    beq .done
    cmpi.b #$DE,d0
    bne .line
.look:
; if samples
    jsr take_z80                        ; what it reads from the ROM would disturb this
; end if
    jsr read_pads
; if samples
    move.w #0,(Z80_BUSREQ).l
; end if
.done:
    move.l (sp)+,d0
    rts

; Three-button pads (jgenesis genesis-core/src/input.rs): with TH high the
; port reads C B right left down up, with TH low start A 0 0 down up; a held
; button reads 0.
;
; Both pads are looked at in every frame, by hal_end_frame or the vertical interrupt,
; and what has gone down since the last look is added to rt_presses. Changes d0-d2 and
; a0.
read_pads:
    lea (IO_DATA1).l,a0
    jsr read_pad
    move.w (rt_pads).w,d1
    move.w d0,(rt_pads).w
    not.w d1
    and.w d1,d0
    or.w d0,(rt_presses).w
    lea (IO_DATA2).l,a0
    jsr read_pad
    move.w (rt_pads+2).w,d1
    move.w d0,(rt_pads+2).w
    not.w d1
    and.w d1,d0
    or.w d0,(rt_presses+2).w
    rts

read_pad:
    move.b #$40,(a0)
    nop
    nop
    move.b (a0),d0
    move.b #$00,(a0)
    nop
    nop
    move.b (a0),d1
    move.b #$40,(a0)
    not.b d0
    not.b d1
    move.w d0,d2
    andi.w #$000F,d2                    ; directions
    andi.w #$0030,d0
    add.w d0,d0                         ; B = 32, C = 64
    or.w d2,d0
    move.w d1,d2
    andi.w #$0010,d2                    ; A = 16
    or.w d2,d0
    andi.w #$0020,d1
    lsl.w #2,d1                         ; start = 128
    or.w d1,d0
    rts

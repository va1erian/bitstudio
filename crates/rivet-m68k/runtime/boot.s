start:
    move.w #$2700,sr
    move.b (IO_VERSION).l,d0
    andi.b #$0F,d0
    beq .tmss_done
    move.l #$53454741,(TMSS_PORT).l     ; "SEGA" unlocks the VDP
.tmss_done:
    tst.w (VDP_CTRL).l                  ; drop a half-written command
    ; Take the Z80 bus, and keep it unless there are samples: the Z80 is unused, and
    ; the 68000 may only reach the YM2612 while it holds the bus with the reset line
    ; released.
    move.w #$100,(Z80_BUSREQ).l
    move.w #$100,(Z80_RESET).l
.z80_wait:
    btst #0,(Z80_BUSREQ).l
    bne .z80_wait
    lea ($00FF0000).l,a0
    moveq #0,d0
    move.w #$3FFF,d1
.ram:
    move.l d0,(a0)+
    dbra d1,.ram

    lea vdp_registers(pc),a0
    lea (VDP_CTRL).l,a1
    moveq #vdp_register_count-1,d1
.registers:
    move.w (a0)+,(a1)
    dbra d1,.registers
    lea (VDP_DATA).l,a2
    move.l #CMD_VRAM,(a1)
    move.w #$3FFF,d1
    moveq #0,d0
.vram:
    move.l d0,(a2)
    dbra d1,.vram
    move.l #CMD_VSRAM,(a1)
    moveq #39,d1
.vsram:
    move.w d0,(a2)
    dbra d1,.vsram
; if streams
    jsr streams_init
; end if
    jsr load_stage                      ; rt_args is clear: the first stage
    lea (rt_palette).w,a0
.border:
    cmpi.b #$E8,(VDP_VCOUNTER).l        ; or the colours show, see frame.s
    bne .border
    move.l #CMD_CRAM,(VDP_CTRL).l
    moveq #63,d1
.palette:
    move.w (a0)+,(VDP_DATA).l
    dbra d1,.palette
    move.w #15,(rt_fade).w

    move.b #$40,(IO_CTRL1).l            ; TH is an output
    move.b #$40,(IO_CTRL2).l
    move.b #$40,(IO_DATA1).l
    move.b #$40,(IO_DATA2).l
; if samples
    jsr start_z80
; end if
    jsr sound_init
    jsr game_init
    move.w #VDP_SHOW,(VDP_CTRL).l       ; display, V interrupt, DMA, mode 5
    move.w #-1,(rt_canvas_free).w       ; the first turn's blanks look at the pads
    move.w #$2300,sr
    jsr game_entry
    bra crash

; Mode registers (Genesis Software Manual, "VDP Registers"). Display and
; interrupts stay off until everything is loaded.
vdp_registers:
    dc.w $8004                          ; full palette
    dc.w $8114                          ; DMA, mode 5
    dc.w $8200|(VRAM_PLANE_A>>10)
    dc.w $833C                          ; window table, unused
    dc.w $8400|(VRAM_PLANE_B>>13)
    dc.w $8500|(VRAM_SPRITES>>9)
    dc.w $8600
    dc.w $8700                          ; backdrop: palette 0, entry 0
    dc.w $8AFF
    dc.w $8B00                          ; scroll each plane as a whole
    dc.w $8C81                          ; 40 cells wide
    dc.w $8D00|(VRAM_HSCROLL>>10)
    dc.w $8E00
    dc.w $8F02                          ; increment by a word
    dc.w $9001                          ; planes of 64x32 cells
    dc.w $9100                          ; no window
    dc.w $9200
vdp_register_count equ (*-vdp_registers)>>1

vblank:
    addq.l #1,(rt_vcount).w
; if lines
    jsr restart_lines
; end if
; if blanks
    tst.w (rt_uploads).w                ; hal_end_frame waits, and has no time to lose
    bne vblank_uploading
; end if
    tst.w (rt_canvas_free).w
    beq .sent                           ; hal_end_frame looks at the pads itself
    ; A turn that goes on: the pads are looked at here, or a short press would be
    ; missed. Once the Z80 takes nothing from the ROM, which would disturb it.
    movem.l d0-d2/a0,-(sp)
; if samples
    jsr z80_looks_away
; end if
    jsr read_pads
    movem.l (sp)+,d0-d2/a0
    tst.w (rt_canvas_free).w
    bmi .sent
    jsr send_canvas_meanwhile
.sent:
; if blanks
    move.w #$2300,sr                    ; lines go on, and the next blank counts
    jsr call_at_blank
; end if
hblank:
    rte
; if blanks
; A stage that is loading takes blanks too, and only the pads are looked at.
vblank_uploading:
    tst.w (rt_canvas_free).w
    bpl hblank
    movem.l d0-d2/a0,-(sp)
; if samples
    jsr z80_looks_away
; end if
    jsr read_pads
    movem.l (sp)+,d0-d2/a0
    rte
; end if

; if blanks
; Calls the program's function for blanks, from wherever the program is: as if
; nothing had happened, but for what that function is about.
call_at_blank:
    ; In pieces: nothing can interrupt one `movem`, and with all 15 registers it would
    ; hold up the colour of a line (hal_lines).
    movem.l a2-a6,-(sp)
    movem.l d5-d7/a0-a1,-(sp)
    movem.l d0-d4,-(sp)
    movem.l (rt_args).w,d0-d3
    movem.l d0-d3,-(sp)
    jsr game_bases
    move.w (rt_vcount+2).w,(blank_count).l
    jsr blank_entry
    movem.l (sp)+,d0-d3
    movem.l d0-d3,(rt_args).w
    movem.l (sp)+,d0-d4
    movem.l (sp)+,d5-d7/a0-a1
    movem.l (sp)+,a2-a6
    rts
; end if

; Any exception: a red screen, silence, and nothing more.
crash:
    move.w #$2700,sr
    move.w #$8104,(VDP_CTRL).l          ; display off shows the backdrop
    move.w #$8700,(VDP_CTRL).l
    move.l #CMD_CRAM,(VDP_CTRL).l
    move.w #$000E,(VDP_DATA).l
    jsr sound_off
; if samples
    jsr sample_off
; end if
.halt:
    stop #$2700
    bra .halt

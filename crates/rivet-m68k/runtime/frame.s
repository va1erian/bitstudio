; () -> d0: presents the frame at the next vertical blank.
hal_end_frame:
    movem.l d6-d7/a2,-(sp)              ; in pieces: a longer `movem` would hold up the
    movem.l d3-d5,-(sp)                 ; colour of a line
    move.l a3,-(sp)
    clr.w (rt_canvas_free).w            ; this blank belongs to the frame
; if streams
    jsr send_frames_ahead
; end if
    jsr finish_sprites
; if lines
; if pictures
    tst.w (rt_picture).w
    bne .no_lines
; end if
    jsr prepare_lines
.no_lines:
; end if
    tst.w (rt_pal_dirty).w
    sne d7
    beq .wait
    clr.w (rt_pal_dirty).w
    jsr fade_palette
.wait:
    ; Looked at now: in the blank it would cost a row its place.
    lea (upload_letters).l,a2
    tst.w (rt_canvas_waits).w
    beq .ready
    tst.l (rt_canvas_rows).w            ; its tiles are still on the screen
    bne .ready
    lea (upload_canvas).l,a2
.ready:
    ; Before the colours: looking at 64 rows in vain would take as long as sending some
    ; 40 tiles, and make them late.
; if pictures
    jsr hide_rows
; end if
    lea upload_rows(pc),a3
    move.l (rt_dirty_front).w,d0
    or.l (rt_dirty_back).w,d0
    bne .some_rows
    lea no_rows(pc),a3
.some_rows:
; if blanks
    move.w #1,(rt_uploads).w
; end if
    move.l (rt_vcount).w,d0
    ; A turn that a blank has passed in was looked at there last, more than a frame
    ; before the look at the end of this. Not after every turn: each look holds up
    ; the Z80, and a sample with it.
    cmp.l (rt_last).w,d0
    beq .spin
    jsr look_before_blank
.spin:
    cmp.l (rt_vcount).w,d0
    beq .spin
; if lines
    move.w #$2400,sr                    ; or next_line would cut a command in two
; end if

; if samples
    jsr z80_looks_away
; end if
; if pictures
    tst.w (rt_picture).w
    beq .playfields
    jsr light_picture
    bra .letters
.playfields:
; end if
    ; Sprite list and scroll first, then as many rows as fit.
    move.l #CMD_VRAM|((VRAM_SPRITES&$3FFF)<<16)|(VRAM_SPRITES>>14),d0
    move.l #rt_sprites&$00FFFFFF,d1
    move.w (rt_sprite_n).w,d2
    bne .some
    moveq #1,d2
.some:
    lsl.w #2,d2
    jsr dma
    move.l #CMD_VRAM|((VRAM_HSCROLL&$3FFF)<<16)|(VRAM_HSCROLL>>14),(VDP_CTRL).l
    move.l (rt_hscroll).w,(VDP_DATA).l
; if lines
    jsr upload_line_scroll
; end if
    move.l #CMD_VSRAM,(VDP_CTRL).l
    move.l (rt_vscroll).w,(VDP_DATA).l
; if streams
    move.w #STREAM_PER_BLANK,d0
    jsr send_frames
; end if
.letters:
    jsr (a2)

; if lines
    btst #0,(rt_lines_used).w
    beq .palette
    ori.b #1,d7                         ; no palette, but a colour to send
.palette:
; end if
    tst.b d7
    beq .rows
    ; Every colour sent while the beam is on shows as a dot, and for 8 lines
    ; ($E0-$E7, on NTSC) it still draws the border. Rows go up meanwhile. With
    ; $EB they stop being started at $E7; a few lines more do no harm here.
    move.w #$EB,d5
    tst.w (rt_letters_late).w
    bne .border
; if lines
    move.w d7,-(sp)
; end if
    jsr (a3)
; if lines
    move.w (sp)+,d7
; end if
.border:
    cmpi.b #$E8,(VDP_VCOUNTER).l
    bcs .border
; if lines
    tst.b d7
    bpl .first_colour
; end if
    move.l #CMD_CRAM,d0
    move.l #rt_faded&$00FFFFFF,d1
    moveq #64,d2
    jsr dma
; if lines
.first_colour:
    jsr show_first_colour
; end if
    ; Most often all rows went up while the colours waited, and looking through all
    ; 64 again for nothing takes a dozen lines of the program's time.
    move.l (rt_dirty_front).w,d0
    or.l (rt_dirty_back).w,d0
    bne .rows
    move.w #VDP_SHOW,(VDP_CTRL).l
    bra .pads
.rows:
    move.w #ROWS_END,d5                 ; until the picture starts
    move.w #VDP_SHOW,(VDP_CTRL).l       ; loading a stage turned it off
    tst.w (rt_letters_late).w
    bne .pads
    ; Also when there are none: the time it takes to look brings the pads behind line
    ; $E8, where jgenesis takes new input (genesis-components/src/vdp.rs,
    ; `advance_to_next_line`). Before it, they would be a frame old.
; if streams
    clr.w (rt_rows_late).w
; end if
    jsr upload_rows
.pads:
    jsr place_canvas
; if lines
    jsr resume_lines
; end if
; if samples
    jsr take_z80                        ; what it reads from the ROM would disturb this
; end if
    jsr read_pads
; if samples
    move.w #0,(Z80_BUSREQ).l
; end if
    jsr take_pads
; if blanks
    clr.w (rt_uploads).w
    jsr call_at_blank
; end if
    clr.w (rt_sprite_n).w
; if streams
    jsr streams_next_frame
; end if
    move.l (rt_vcount).w,d0
    move.l d0,d1
    sub.l (rt_last).w,d0
    move.l d1,(rt_last).w
    move.w #1,(rt_canvas_free).w
    movea.l (sp)+,a3
    movem.l (sp)+,d3-d5
    movem.l (sp)+,d6-d7/a2
    rts

; DMA of d2.w words from 68000 address d1 to the VDP command d0.
; Registers 19-23 hold the length and the source address halved.
dma:
    lea (VDP_CTRL).l,a0
    move.w #$9300,d4
    move.b d2,d4
    move.w d4,(a0)
    lsr.w #8,d2
    move.w #$9400,d4
    move.b d2,d4
    move.w d4,(a0)
    lsr.l #1,d1
    move.w #$9500,d4
    move.b d1,d4
    move.w d4,(a0)
    lsr.l #8,d1
    move.w #$9600,d4
    move.b d1,d4
    move.w d4,(a0)
    lsr.l #8,d1
    andi.w #$7F,d1                      ; bit 7 clear: copy from the 68000 bus
    ori.w #$9700,d1
    move.w d1,(a0)
    ori.w #$80,d0
    move.l d0,(a0)
    rts

; Uploads runs of changed rows until line d5 of the blank, as counted by the
; second pass of the line counter (see .run). Rows are numbered 0-31
; for the front layer and 32-63 for the back one. A frame that runs out of
; time records where it stopped, and the next one carries on from there, so
; that rows changed every frame cannot keep the others waiting; otherwise the
; front layer comes first.
upload_rows:
    move.w (rt_row_next).w,d0           ; row
    clr.w (rt_row_next).w
    moveq #64,d6                        ; rows still to look at
.scan:
    move.l (rt_dirty_front).w,d7
    cmpi.w #32,d0
    bcs .plane
    move.l (rt_dirty_back).w,d7
.plane:
    btst d0,d7                          ; the bit number is taken modulo 32
    bne .run
    addq.w #1,d0
    andi.w #63,d0
    subq.w #1,d6
    bne .scan
    rts
.run:
    ; Lines left before line d5. $E5..$EA come round twice, so from
    ; $E5 on they are counted as the second pass, which never promises too many.
    move.w (VDP_VCOUNTER).l,d1
    lsr.w #8,d1
    cmpi.w #$E0,d1
    bcs .late
    move.w d5,d3
    sub.w d1,d3
    cmpi.w #$E5,d1
    bcc .counted
    addq.w #6,d3                        ; the first pass: the repeat is ahead
.counted:
    ; A row costs under 0.8 of a line (0.6 of DMA, the rest finding it), and
    ; starting a run under 1: one row a line, less three lines, is safe.
    subq.w #3,d3                        ; rows that fit
    ble .late
    move.w d0,a1                        ; first row
    moveq #0,d2                         ; rows in the run
.grow:
    bclr d0,d7
    addq.w #1,d2
    addq.w #1,d0
    subq.w #1,d6
    beq .flush
    cmp.w d3,d2
    beq .flush
    move.w d0,d1
    andi.w #31,d1
    beq .flush                         ; a run stays within one plane
    btst d0,d7
    bne .grow
.flush:
    cmpa.w #32,a1
    bcc .back
    move.l d7,(rt_dirty_front).w
    bra .send
.back:
    move.l d7,(rt_dirty_back).w
.send:
    ; The DMA of d2 rows from row a1. Row r's shadow is at $FF0000 + 128 r in
    ; both layers, and its cells at $C000 + 128 r in the front plane or
    ; $D000 + 128 r in the back one. Setting this up is written out here: with
    ; scattered rows it is what limits how many a blank takes.
    lea (VDP_CTRL).l,a0
    lsl.w #6,d2                         ; 64 words a row
    move.w #$9300,d1
    move.b d2,d1
    move.w d1,(a0)
    lsr.w #8,d2
    ori.w #$9400,d2
    move.w d2,(a0)
    move.w a1,d1
    lsl.w #6,d1
    addi.w #$8000,d1                    ; source / 2, low half
    move.w #$9500,d2
    move.b d1,d2
    move.w d2,(a0)
    lsr.w #8,d1
    ori.w #$9600,d1
    move.w d1,(a0)
    move.w #$977F,(a0)                  ; source / 2 = $7Fxxxx, from RAM
    move.w a1,d1
    lsl.w #7,d1
    addi.w #$4000,d1                    ; VRAM write, address bits 0-13
    cmpa.w #32,a1
    bcs .command
    addi.w #$1000,d1
.command:
    move.w d1,(a0)
    move.w #$0083,(a0)                  ; address bits 14-15, start the DMA
    andi.w #63,d0
    tst.w d6
    bne .scan
    rts
.late:
    move.w d0,(rt_row_next).w
; if streams
    move.w #1,(rt_rows_late).w
; end if
no_rows:
    rts

; Marks the end of the sprite list, or hides the only entry of an empty one.
finish_sprites:
    move.w (rt_sprite_n).w,d0
    bne .used
    lea (rt_sprites).w,a0
    clr.l (a0)+                         ; y = 0 is above the screen
    move.l #1,(a0)
    rts
.used:
    lsl.w #3,d0
    lea (rt_sprites-5).w,a0             ; the link byte of the last entry
    clr.b (a0,d0.w)
    rts

; rt_faded = rt_palette at brightness rt_fade.
fade_palette:
    move.w (rt_fade).w,d0
    lsl.w #3,d0
    lea fade_table,a2
    lea (a2,d0.w),a2
    lea (rt_palette).w,a0
    lea (rt_faded).w,a1
    moveq #63,d3
fade_colours:                           ; d3+1 colours from a0 to a1 by row a2
    moveq #0,d0
    moveq #0,d1
.colour:
    move.w (a0)+,d0
    move.w d0,d1
    lsr.w #1,d1
    andi.w #7,d1
    moveq #0,d2
    move.b (a2,d1.w),d2                 ; red
    lsl.w #1,d2
    move.w d0,d1
    lsr.w #5,d1
    andi.w #7,d1
    moveq #0,d4
    move.b (a2,d1.w),d4                 ; green
    lsl.w #5,d4
    or.w d4,d2
    move.w d0,d1
    lsr.w #8,d1
    lsr.w #1,d1
    andi.w #7,d1
    moveq #0,d4
    move.b (a2,d1.w),d4                 ; blue
    lsl.w #8,d4
    add.w d4,d4
    or.w d4,d2
    move.w d2,(a1)+
    dbra d3,.colour
    rts

; Sprites whose frames are not all in video memory (`Stream` in rivet-mir): a frame
; that is drawn is given a room there, and sent in the blank in which it is first seen.
;
; A stream record (src/streams.rs) has what is known of one such image:
S_ROOMS     equ 0               ; word: its rooms, less one
S_TILES     equ 2               ; word: the tiles of a frame
S_FRAMES    equ 4               ; word: its frames
S_STATE     equ 6               ; long: the rooms' state in work RAM
S_STAGES    equ 10              ; four longs: the stages that have the rooms, a bit each from the first on
S_COMMANDS  equ 26              ; long: the VDP commands to write to each room
S_SOURCES   equ 30              ; longs: where each frame is in the ROM
; The state of a room: the frame number (rt_stream_now) when it was last drawn, 0 for
; never, and the source of the frame it holds, 0 for none.
R_USED      equ 0
R_HOLDS     equ 2
ROOM_BYTES  equ 6
; What is to be sent: source, VDP command, tiles.
Q_BYTES     equ 10

; What a blank sends at most, in tiles, as for the canvas (canvas.s). Setting up a DMA
; takes as long as four of them.
STREAM_PER_BLANK equ 160
STREAM_SETUP equ 4
; Changed rows of the playfields go up last. 160 tiles leave time for them, but not always
; when there are also colours, or a scroll for each line in one layer or both. If a blank
; left some behind, frames get this much less of the next one (measured, with a full list
; of sprites and with `z80_looks_away`), or they could keep the rows waiting for ever.
COLOURS_COST equ 20
SCROLL_COST equ 40
; So it is with a canvas, if it got less than CANVAS_LEAST tiles.
CANVAS_SHARE equ 32
CANVAS_LEAST equ 8

; Before the display is on.
streams_init:
    move.w #2,(rt_stream_now).w         ; 0 is never, and nothing was drawn in frame 1
empty_stream_queue:
    move.l #stream_queue,(rt_stream_next).w
    move.l #stream_queue,(rt_stream_low).w
    move.l #stream_queue_end,(rt_stream_high).w
    rts

; For hal_sprite, whose arguments are in rt_args: the room for the frame of the image at
; a0, whose stream record is a1, takes the frame's place there. The carry is set if there
; is nothing to draw: it is off the screen, or there is no room.
stream_room:
    move.w (rt_args+4).w,d0             ; x
    cmpi.w #320,d0
    bge .none
    add.w (a0),d0                       ; width
    ble .none
    move.w (rt_args+6).w,d0             ; y
    cmpi.w #224,d0
    bge .none
    add.w 2(a0),d0                      ; height
    ble .none
    move.w (rt_args+2).w,d0             ; frame
    cmp.w S_FRAMES(a1),d0
    bcs .frame
    moveq #0,d0
.frame:
    lsl.w #2,d0
    move.l S_SOURCES(a1,d0.w),d1
    movem.l d3/a0,-(sp)
    movea.l S_STATE(a1),a0
    move.w S_ROOMS(a1),d2
.look:
    cmp.l R_HOLDS(a0),d1
    beq .found
    addq.l #ROOM_BYTES,a0
    dbra d2,.look
    jsr claim_room
    bcs .full
.found:
    move.w (rt_stream_now).w,R_USED(a0)
    move.w S_ROOMS(a1),d0
    sub.w d2,d0
    move.w d0,(rt_args+2).w
    movem.l (sp)+,d3/a0
    andi.b #$FE,ccr
    rts
.full:
    movem.l (sp)+,d3/a0
.none:
    ori.b #1,ccr
    rts

; Gives the frame at d1 a room of the stream a1: the best is one that nothing has been
; drawn from in this frame nor in the last, which the screen still shows. Returns its
; state in a0 and in d2 how many rooms follow it, or the carry if all are taken.
claim_room:
    move.w (rt_stage).w,d0
    move.w d0,d2
    lsr.w #5,d2
    lsl.w #2,d2
    move.l S_STAGES(a1,d2.w),d2
    btst d0,d2                          ; modulo 32
    beq .none
    movea.l S_STATE(a1),a0
    move.w S_ROOMS(a1),d2
    moveq #-1,d3                        ; no room yet
.look:
    move.w (rt_stream_now).w,d0
    sub.w R_USED(a0),d0
    beq .taken
    subq.w #1,d0
    bne .hidden
    move.w d2,d3
.taken:
    addq.l #ROOM_BYTES,a0
    dbra d2,.look
    move.w d3,d2
    bmi .none
    ; It is on the screen: its new frame goes to the end of the queue.
    move.w S_ROOMS(a1),d0
    sub.w d2,d0
    mulu #ROOM_BYTES,d0
    movea.l S_STATE(a1),a0
    adda.l d0,a0
    move.l d1,R_HOLDS(a0)
    subi.l #Q_BYTES,(rt_stream_high).w
    move.l (rt_stream_high).w,d3
    bra .queue
.hidden:
    move.l d1,R_HOLDS(a0)
    move.l (rt_stream_low).w,d3
    addi.l #Q_BYTES,(rt_stream_low).w
.queue:
    move.l a2,-(sp)
    movea.l d3,a2
    move.l d1,(a2)+
    move.w S_ROOMS(a1),d0
    sub.w d2,d0
    lsl.w #2,d0
    move.l a0,-(sp)
    movea.l S_COMMANDS(a1),a0
    move.l (a0,d0.w),(a2)+
    movea.l (sp)+,a0
    move.w S_TILES(a1),d0
    move.w d0,(a2)
    addq.w #STREAM_SETUP,d0
    add.w d0,(rt_stream_cost).w
    movea.l (sp)+,a2
    andi.b #$FE,ccr
    rts
.none:
    ori.b #1,ccr
    rts

; Sends frames from the queue in this blank, as long as they are of no more than d0
; tiles, and keeps in rt_stream_spent how many that were.
send_frames:
    movem.l d3-d5/a2,-(sp)
    move.w d0,d5
    move.w d0,(rt_stream_spent).w
    movea.l (rt_stream_next).w,a2
.next:
    cmpa.l (rt_stream_low).w,a2
    bne .more
    movea.l (rt_stream_high).w,a2
.more:
    cmpa.l #stream_queue_end,a2
    beq .all
    move.w 8(a2),d2
    move.w d2,d3
    addq.w #STREAM_SETUP,d3
    cmp.w d3,d5
    bcs .stop
    sub.w d3,d5
    sub.w d3,(rt_stream_cost).w
    move.l (a2)+,d1
    move.l (a2)+,d0
    addq.l #2,a2
    lsl.w #4,d2                         ; words
    jsr dma
    bra .next
.all:
    jsr empty_stream_queue
    bra .sent
.stop:
    move.l a2,(rt_stream_next).w
.sent:
    sub.w d5,(rt_stream_spent).w
    movem.l (sp)+,d3-d5/a2
    rts

; Before the blank of EndFrame: takes blanks more, as long as that one could not send
; all that waits and everything else too. The last picture stays on the screen meanwhile;
; what it does not show goes first.
send_frames_ahead:
    jsr stream_budget
    cmp.w (rt_stream_cost).w,d0
    bge .fits
    jsr send_in_extra_blank
    bra send_frames_ahead
.fits:
    rts

; How many tiles of frames fit in the blank of EndFrame beside all else, in d0.
stream_budget:
    move.w #STREAM_PER_BLANK,d0
    tst.w (rt_rows_late).w
    beq .no_rows
; if lines
    move.b (rt_lines_used).w,d1
    andi.b #6,d1                        ; the back layer's scroll, and the front one's
    beq .no_scroll
    subi.w #SCROLL_COST,d0
.no_scroll:
    btst #0,(rt_lines_used).w           ; the colour of the first line
    bne .colours
; end if
    tst.w (rt_pal_dirty).w
    beq .no_rows
.colours:
    subi.w #COLOURS_COST,d0
.no_rows:
    tst.w (rt_canvas_starved).w
    beq .letters
    ; As `upload_canvas` decides whether the canvas goes up.
    tst.w (rt_pal_dirty).w
    bne .letters
    tst.w (rt_letters_to).w
    bne .letters
    tst.l (rt_canvas_rows).w
    bne .letters
    tst.w (rt_canvas_waits).w
    beq .letters
    subi.w #CANVAS_SHARE,d0
.letters:
    move.w (rt_letters_to).w,d1
    sub.w (rt_letters_from).w,d1
    bls .limit
    cmpi.w #LETTERS_PER_BLANK,d1
    bls .some
    move.w #LETTERS_PER_BLANK,d1
.some:
    sub.w d1,d0
.limit:
    tst.w d0
    bpl .done
    moveq #0,d0
.done:
    rts

; Before another stage is loaded: all that waits is sent.
send_all_frames:
    tst.w (rt_stream_cost).w
    beq .none
    jsr send_in_extra_blank
    bra send_all_frames
.none:
    rts

send_in_extra_blank:
; if blanks
    move.w #1,(rt_uploads).w
; end if
    ; These blanks are part of no turn that the interrupt looks at the pads in, and
    ; there may be several.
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
    move.w #STREAM_PER_BLANK,d0
    jsr send_frames
    clr.w (rt_stream_spent).w
; if lines
    move.l #CMD_CRAM,(VDP_CTRL).l       ; as restart_lines left it, for next_line
    move.w #$2300,sr
; end if
; if blanks
    clr.w (rt_uploads).w
    jsr call_at_blank
; end if
    rts

; After the blank of EndFrame. Before the count of frames begins again, all rooms are
; made as if they had not been drawn from for long.
streams_next_frame:
    cmpi.w #STREAM_PER_BLANK-CANVAS_LEAST+1,(rt_stream_spent).w
    scc d0
    move.b d0,(rt_canvas_starved).w
    clr.w (rt_stream_spent).w
    clr.l (rt_last_drawn).w             ; its room can be given away from here on
    addq.w #1,(rt_stream_now).w
    bne .counted
    move.w #2,(rt_stream_now).w
    lea (stream_rooms).l,a0
    move.w #stream_room_count-1,d0
.room:
    clr.w R_USED(a0)
    addq.l #ROOM_BYTES,a0
    dbra d0,.room
.counted:
    rts

; While the stage in rt_args is loaded: the rooms that it does not have hold nothing
; any more. The others keep their frames.
streams_load_stage:
    clr.l (rt_last_drawn).w
    move.w (rt_args).w,d0
    move.w d0,(rt_stage).w
    move.l d3,-(sp)
    lea stream_list,a0
    moveq #stream_count-1,d3
.stream:
    movea.l (a0)+,a1
    move.w d0,d2
    lsr.w #5,d2
    lsl.w #2,d2
    move.l S_STAGES(a1,d2.w),d2
    btst d0,d2
    bne .there
    move.w S_ROOMS(a1),d1
    movea.l S_STATE(a1),a1
.room:
    clr.w (a1)+
    clr.l (a1)+
    dbra d1,.room
.there:
    dbra d3,.stream
    move.l (sp)+,d3
    rts

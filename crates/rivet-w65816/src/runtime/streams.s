; Sprites whose frames are not all in video memory (`Stream` in rivet-mir): a frame
; that is drawn is given a room there, and sent in the blank in which it is first seen.
;
; stream_data begins with twice the number of such images and the offset of each one's
; record, which streams.rs makes. The words of a record:
S_ROOMS = 0             ; the bytes of its rooms' state
S_STATE = 2             ; where that is
S_WIDTH = 4             ; the bytes of a row of tiles
S_HEIGHT = 6            ; the rows
S_COST = 8              ; what a frame takes of a blank, in tiles
S_STAGES = 10           ; eight words: the stages that have the rooms, a bit each
S_FRAMES = 26           ; the offset of a list with, for each frame, that of its source
S_PLACES = 28           ; the address of each room in video memory
; A source is the address and the bank of a frame's tiles, row by row.
;
; The state of a room: the frame number (STREAM_NOW) when it was last drawn, 0 for
; never, and the source of the frame it holds, 0 for none.
R_USED = 0
R_HOLDS = 2
ROOM_BYTES = 4
; If a blank left a canvas less than CANVAS_LEAST tiles, frames leave it at least
; CANVAS_SHARE of the next one, or they could hold it up for ever.
CANVAS_SHARE = 32
CANVAS_LEAST = 8
; What is to be sent.
Q_RECORD = 0
Q_SOURCE = 2
Q_PLACE = 4
Q_BYTES = 6

; Before the first stage is loaded.
streams_init:
    lda #2              ; 0 is never, and nothing was drawn in frame 1
    sta.w STREAM_NOW
    lda #CANVAS_PER_BLANK
    sta.w STREAM_LEAVES
    ldx #STREAM_QUEUE
    stx.w STREAM_NEXT
    stx.w STREAM_LOW
    ldx #STREAM_QUEUE_END
    stx.w STREAM_HIGH
    rts

; For rt_sprite, whose arguments are in HAL0 to HAL4: the room for the frame of the
; image whose header is at X, and whose record is A, takes the frame's place in HAL1.
; The carry is set if there is nothing to draw: it is off the screen, or there is no
; room. X stays.
stream_room:
    sta.b T0
    lda.b HAL2
    cmp #256
    bcc @across
    clc
    adc.l sprite_data,x ; visible when -width < x
    dec
    cmp.l sprite_data,x
    bcs @none
@across:
    lda.b HAL3
    cmp #224
    bcc @down
    clc
    adc.l sprite_data+2,x
    dec
    cmp.l sprite_data+2,x
    bcs @none
@down:
    phx
    ldx.b T0
    lda.b HAL1
    asl
    clc
    adc.l stream_data+S_FRAMES,x
    tax
    lda.l stream_data,x
    sta.b T1            ; the source
    ldx.b T0
    lda.l stream_data+S_STATE,x
    tay                 ; Y = the room
    clc
    adc.l stream_data+S_ROOMS,x
    sta.b T2            ; behind the last one
    lda.b T1
@look:
    cmp.w R_HOLDS,y
    beq @found
    iny
    iny
    iny
    iny
    cpy.b T2
    bne @look
    jsr.w claim_room
    bcs @full
@found:
    lda.w STREAM_NOW
    sta.w R_USED,y
    ldx.b T0
    tya
    sec
    sbc.l stream_data+S_STATE,x
    lsr
    lsr
    sta.b HAL1
    plx
    clc
    rts
@full:
    plx
@none:
    sec
    rts

; Gives the frame at T1 a room of the stream T0: the best is one that nothing has been
; drawn from in this frame nor in the last, which the screen still shows. Returns it in
; Y, or the carry if all are taken.
claim_room:
    lda.w STAGE
    lsr
    lsr
    lsr
    and #$000E          ; a word for 16 stages
    clc
    adc.b T0
    tax
    lda.l stream_data+S_STAGES,x
    sta.b T3
    lda.w STAGE
    and #$000F
    asl
    tax
    lda.l dirty_low,x   ; the bit of that number
    and.b T3
    beq @none
    ldx.b T0
    lda.l stream_data+S_STATE,x
    tay
    stz.b T3            ; no room yet
@look:
    lda.w STREAM_NOW
    sec
    sbc.w R_USED,y
    beq @taken
    dec
    bne @hidden
    sty.b T3
@taken:
    iny
    iny
    iny
    iny
    cpy.b T2
    bne @look
    ldy.b T3
    beq @none
    ; It is on the screen: its new frame goes to the end of the queue.
    lda.w STREAM_HIGH
    sec
    sbc #Q_BYTES
    sta.w STREAM_HIGH
    tax
    bra @queue
@none:
    sec
    rts
@hidden:
    lda.w STREAM_LOW
    tax
    clc
    adc #Q_BYTES
    sta.w STREAM_LOW
@queue:
    lda.b T0
    sta.w Q_RECORD,x
    lda.b T1
    sta.w Q_SOURCE,x
    sta.w R_HOLDS,y
    phx
    ldx.b T0
    tya
    sec
    sbc.l stream_data+S_STATE,x
    lsr
    clc
    adc.b T0
    tax
    lda.l stream_data+S_PLACES,x
    plx
    sta.w Q_PLACE,x
    ldx.b T0
    lda.l stream_data+S_COST,x
    clc
    adc.w STREAM_COST
    sta.w STREAM_COST
    clc
    rts

; In the blank, data bank 0: sends frames from the queue, as long as they are of no more
; than A tiles, and leaves the rest of these to the canvas.
send_frames:
    sta.b T5
    lda #$1801          ; two registers, to $2118
    sta $4300
    sep #$20
    .a8
    lda #$80
    sta $2115
    rep #$20
    .a16
    lda.l $7E0000+STREAM_NEXT
    tax
@next:
    txa
    cmp.l $7E0000+STREAM_LOW
    bne @more
    lda.l $7E0000+STREAM_HIGH
    tax
@more:
    cpx #STREAM_QUEUE_END
    beq @all
    stx.b T3
    lda.l $7E0000+Q_SOURCE,x
    sta.b T1
    lda.l $7E0000+Q_PLACE,x
    sta.b T2
    lda.l $7E0000+Q_RECORD,x
    tax
    lda.b T5
    sec
    sbc.l stream_data+S_COST,x
    bcc @stop
    sta.b T5
    lda.l $7E0000+STREAM_COST
    sec
    sbc.l stream_data+S_COST,x
    sta.l $7E0000+STREAM_COST
    lda.l stream_data+S_HEIGHT,x
    sta.b T4
    lda.l stream_data+S_WIDTH,x
    ldx.b T1
    sta.b T1
    lda.l stream_data,x
    sta $4302
    lda.l stream_data+2,x
    sta $4304           ; the high byte is overwritten next
; if lines
    lda.l $7E0000+HDMA_ON
    tay                 ; STY $420B starts channel 0 and keeps HDMA on
; end if
; if no lines
    ldy #$0001          ; STY $420B starts channel 0 and leaves HDMA off
; end if
    ldx.b T1
    lda.b T2
    clc
@row:                   ; the source goes on by itself
    sta $2116
    stx $4305
    sty $420B
    adc #$0100          ; 16 tiles further: never a carry
    dec.b T4
    bne @row
    lda.b T3
    adc #Q_BYTES
    tax
    bra @next
@all:
    lda #STREAM_QUEUE
    sta.l $7E0000+STREAM_NEXT
    sta.l $7E0000+STREAM_LOW
    lda #STREAM_QUEUE_END
    sta.l $7E0000+STREAM_HIGH
    bra @sent
@stop:
    lda.b T3
    sta.l $7E0000+STREAM_NEXT
@sent:
    lda.b T5
    cmp #CANVAS_PER_BLANK
    bcc @leaves
    lda #CANVAS_PER_BLANK
@leaves:
    sta.l $7E0000+STREAM_LEAVES
    rts

; Before the blank of EndFrame: takes blanks more, as long as that one could not send
; all that waits, the letters and the changed cells too. The last picture stays on the
; screen meanwhile; what it does not show goes first.
send_frames_ahead:
    lda.w CELLS_END
    clc
    adc #31
    lsr
    lsr
    lsr
    lsr
    lsr
    sta.b T0
    lda.w LETTERS_TO
    sec
    sbc.w LETTERS_FROM
    bcs @letters        ; else there are none
    lda #0
@letters:
    cmp #LETTERS_PER_BLANK
    bcc @some
    lda #LETTERS_PER_BLANK
@some:
    clc
    adc.b T0
    eor #$FFFF
    sec
    adc #STREAM_PER_BLANK
    bpl @limit
    lda #0
@limit:
    sta.w STREAM_BUDGET ; the canvas gets what is left of it
    lda.w STREAM_COST
    beq @fits
    sta.b T0
    lda.w CANVAS_STARVED
    beq @compare
    lda.w CANVAS_WAITS
    beq @compare
    lda.w CANVAS_ROWS   ; as `upload_canvas` decides whether it goes up
    ora.w CANVAS_ROWS+2
    ora.w LETTERS_TO
    bne @compare
    lda.b T0
    clc
    adc #CANVAS_SHARE
    sta.b T0
@compare:
    lda.w STREAM_BUDGET
    cmp.b T0
    bcs @fits
    jsr.w send_in_extra_blank
    bra send_frames_ahead
@fits:
    rts

; Before another stage is loaded: all that waits is sent.
send_all_frames:
    lda.w STREAM_COST
    beq @none
    jsr.w send_in_extra_blank
    bra send_all_frames
@none:
    rts

send_in_extra_blank:
    ; The pads are read after the frames are sent, and not in the interrupt, which
    ; would take that time from the blank.
    lda #1
    sta.l $7E0000+PADS_MINE
    lda.b FRAME
@wait:
    cmp.b FRAME
    beq @wait
    phb
    pea #$0000
    plb
    plb
    lda #STREAM_PER_BLANK
    jsr.w send_frames
    jsr.w read_pads
    lda #0
    sta.l $7E0000+PADS_MINE
    plb
    rts

; After the blank of EndFrame. Before the count of frames begins again, all rooms are
; made as if they had not been drawn from for long.
streams_next_frame:
    stz.w CANVAS_STARVED
    lda.w STREAM_LEAVES
    cmp #CANVAS_LEAST
    bcs @enough
    inc.w CANVAS_STARVED
@enough:
    lda #CANVAS_PER_BLANK
    sta.w STREAM_LEAVES
    inc.w STREAM_NOW
    bne @counted
    lda #2
    sta.w STREAM_NOW
    ldx #STREAM_ROOMS
@room:
    stz.w R_USED,x
    inx
    inx
    inx
    inx
    cpx #STREAM_QUEUE
    bne @room
@counted:
    rts

; While stage HAL0 is loaded: the rooms that it does not have hold nothing any more.
; The others keep their frames.
streams_load_stage:
    lda.b HAL0
    sta.w STAGE
    lsr
    lsr
    lsr
    and #$000E
    sta.b T0            ; which word of stages
    lda.b HAL0
    and #$000F
    asl
    tax
    lda.l dirty_low,x
    sta.b T1            ; and its bit
    lda.l stream_data
    tax                 ; the last record's place in the list
@stream:
    phx
    lda.l stream_data,x
    pha
    clc
    adc.b T0
    tax
    lda.l stream_data+S_STAGES,x
    plx
    and.b T1
    bne @there
    lda.l stream_data+S_STATE,x
    tay
    clc
    adc.l stream_data+S_ROOMS,x
    sta.b T2
    lda #0
@room:
    sta.w R_USED,y
    sta.w R_HOLDS,y
    iny
    iny
    iny
    iny
    cpy.b T2
    bne @room
@there:
    plx
    dex
    dex
    bne @stream
    rts

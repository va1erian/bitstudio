; if pictures
; Pictures that fill the screen (`Still` in rivet-mir): BG1 in mode 3, with 256 colours.
; Only in programs that have some.
;
; Below one that leaves room, HDMA channel 7 goes back to the usual mode and to the map of
; the front layer, which text is in. So nothing may be sent to the back layer meanwhile,
; whose map is where the picture's is, and to none if the picture fills the screen. When it
; ends, all of that is sent again from its copies.
;
; A record in the ROM (data/stills.rs) has:
P_ROWS = 0              ; word: its rows
P_LIST = 2              ; [16] what HDMA does, if there is text below it
P_COLOURS = 18          ; [512] the 256 colours
ALL_ROWS = 28

; The stage that is loaded is the picture whose record is at T3 and T4, or none if they are
; 0. The screen is off, and nothing of the stage is in video memory yet. T0 to T2 stay.
set_picture:
    ldx.w PICTURE
    lda.b T4
    beq @none
    lda [T3]
@none:
    sta.w PICTURE
    bne @some
    cpx #$0000
    bne @some
    rts                 ; from a stage to a stage
@some:
    stx.b T5
    sep #$20
    .a8
    lda #$80
    sta.l $002115
    rep #$20
    .a16
    lda.w PICTURE
    cmp #ALL_ROWS
    beq @front_done
    jsr.w send_front
@front_done:
    lda.w PICTURE
    jeq @stage
    lda.b T5
    bne @kept           ; by the picture before
    lda.w HDMA_ON
    sta.w PICTURE_KEEPS
; if spans
    lda.l $004372
    sta.w PICTURE_SPANS
; end if
@kept:
    ldx #$8001          ; channel 7, and 0 for DMA
    lda.w PICTURE
    cmp #ALL_ROWS
    bne @hdma
    ldx #$0001
@hdma:
    stx.w HDMA_ON
    lda #$0504          ; direct: four bytes to four registers from $2105 on
    sta.l $004370
    lda.b T3
    clc
    adc #P_LIST
    sta.l $004372
    adc #P_COLOURS-P_LIST
    sta.l $004302
    lda.b T4
    sta.l $004304
    lda #$2200          ; one register, to $2122
    sta.l $004300
    lda #512
    sta.l $004305
    sep #$20
    .a8
    lda.b T4
    sta.l $004374
    lda #$00
    sta.l $002121
    sta.l $00212E       ; no window hides anything
    sta.l $002130
    sta.l $00210D
    sta.l $00210D
; if letter layer
    sta.l $002111
    sta.l $002111
; end if
    lda #$01
    sta.l $00420B
    lda #$FF            ; line 1 is the first one shown
    sta.l $00210E
    sta.l $00210E
; if letter layer
    sta.l $002112
    sta.l $002112
; end if
    lda #$3F
    sta.l $002131
    lda #$03
    sta.l $002105
    lda #SNES_STILL_MAP >> 8
    sta.l $002107
; if no letter layer
    lda #$01
; end if
; if letter layer
    lda #$05
; end if
    sta.l $00212C
    rep #$20
    .a16
    rts

@stage:                 ; as boot.s has it
    lda #$4800
    sta.l $002116
    ldx #MAP
    ldy #4096
    lda #$007E
    jsr.w send_copy
    lda.w PICTURE_KEEPS
    sta.w HDMA_ON
; if spans
    jsr.w spans_init
    lda.w PICTURE_SPANS
    sta.l $004372
; end if
    sep #$20
    .a8
; if no letter layer
    lda #$01
; end if
; if letter layer
    lda #$09
; end if
    sta.l $002105
    lda #$41
    sta.l $002107
    lda #$49
    sta.l $002108
; if no letter layer
    lda #$13
; end if
; if letter layer
    lda #$17
; end if
    sta.l $00212C
    rep #$20
    .a16
    rts

; The front layer's map, and what letters need: a picture that filled the screen may have
; been there.
send_front:
    lda #$4000
    sta.l $002116
    ldx #MAP+4096
    ldy #4096
    lda #$007E
    jsr.w send_copy
; if letter layer
    lda #$5800
    sta.l $002116
    ldx #LETTER_MAP
    ldy #4096
    lda #$007F
    jsr.w send_copy
    lda #$5000          ; the blank tile
    sta.l $002116
    lda #0
    ldx #8
@blank:
    sta.l $002118
    dex
    bne @blank
; end if
    ldy #LETTER_SIZE
    beq @no_letters
    lda #LETTER_VRAM
    sta.l $002116
    ldx #LETTER_RAM
    lda #$007F
    jsr.w send_copy
@no_letters:
    rts

; Y bytes from X in bank A go on in video memory, with the screen off.
send_copy:
    sta.l $004304
    txa
    sta.l $004302
    tya
    sta.l $004305
    lda #$1801          ; two registers, to $2118
    sta.l $004300
    sep #$20
    .a8
    lda #$01
    sta.l $00420B
    rep #$20
    .a16
    rts

; Before the blank: of what changed on the playfields, only rows of the front layer go up
; below a picture.
hide_back:
    lda.w PICTURE
    beq @all
    cmp #ALL_ROWS
    beq @all            ; nothing goes up at all
    lda.w CELLS_END
    beq @marked
    jsr.w drop_list
@marked:
    stz.b DIRTY
    stz.b DIRTY+2
@all:
    rts

; In the blank, data bank 0: in place of colours, scroll, lines and spans.
show_picture:
    sep #$20
    .a8
    lda.l $7E0000+HDMA_ON+1
    sta $420C
    rep #$20
    .a16
    rts
; end if

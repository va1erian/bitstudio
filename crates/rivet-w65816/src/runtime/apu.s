; The sound processor. It plays sounds and songs by its own clock, with the program
; in driver.s: the console sends that and all recordings when it starts, and later
; only says what to play.
;
; rt_sound_init uploads them through the IPL ROM (fullsnes, "SNES APU Main CPU
; Communication Port"). Every wait is bounded.

rt_sound_init:
    stz.w SND_DEAD
    stz.b SND_SEQ
    ldx #$0000          ; timeout: 65536 polls
@ready:
    lda.l $002140
    cmp #$BBAA
    beq @hello
    dex
    bne @ready
    jra @dead
@hello:
    lda #SPC_BASE
    sta.l $002142       ; load address
    sep #$20
    .a8
    lda #$01
    sta.l $002141
    lda #$CC
    sta.l $002140
    jsr.w apu_echo
    jcs @dead8
    ldx #$0000
@byte:
    lda.l spc_blob,x
    sta.l $002141
    txa
    sta.l $002140
    jsr.w apu_echo
    jcs @dead8
    inx
    cpx #SPC_LEN
    bne @byte
    rep #$20
    .a16
    lda #SPC_ENTRY
    sta.l $002142       ; entry address
    sep #$20
    .a8
    lda #$00
    sta.l $002141
    txa
    inc                 ; the index after next, never 0
    bne @kick
    inc
@kick:
    sta.l $002140
    jsr.w apu_echo
    jcs @dead8
    ldy #$0000
@driver:
    lda.l $002141
    cmp #$5A            ; the driver says hello
    beq @up
    dey
    bne @driver
    jra @dead8
@up:
    rep #$30
    .a16
    rtl
@dead8:
    rep #$30
    .a16
@dead:
    lda #$0001
    sta.w SND_DEAD
    rtl

; Waits until port 0 echoes A. Carry set on timeout. 8-bit A.
    .a8
apu_echo:
    ldy #$0000
@wait:
    cmp.l $002140
    beq @seen
    dey
    bne @wait
    sec
    rts
@seen:
    clc
    rts
    .a16

; Plays the sound HAL0 beside the song.
rt_effect:
    lda.b HAL0
    asl
    tax
    lda.l effect_places,x
    ldx #KIND_EFFECT
    bra command

; Plays the song HAL0 instead of what there is, or ends that if HAL0 is 0.
rt_song:
    lda.b HAL0
    asl
    tax
    lda.l song_places,x
    ldx #KIND_SONG
    bra command

; Turns voices down, as HAL0 says: see `HalOp::Volume`.
rt_volume:
    lda.b HAL0
    ldx #KIND_VOLUME

; Sends the command X with the word A. The driver has taken the one before long
; ago, unless two come in a row: then this waits, for a millisecond or two if the
; driver is just busy with the notes. If it takes much longer, there is no hope.
command:
    ldy.w SND_DEAD
    bne @done
    pha
    sep #$20
    .a8
    lda.b SND_SEQ
    ldy #8000
@wait:
    cmp.l $002140
    beq @ready
    dey
    bne @wait
    rep #$20
    .a16
    pla
    lda #$0001
    sta.w SND_DEAD
@done:
    rtl
@ready:
    rep #$20
    .a16
    pla
    sta.l $002142
    sep #$20
    .a8
    txa
    sta.l $002141
    inc.b SND_SEQ
    lda.b SND_SEQ
    sta.l $002140
    rep #$20
    .a16
    rtl

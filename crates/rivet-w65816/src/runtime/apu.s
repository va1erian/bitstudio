; Boot: uploads the sound driver through the IPL ROM (fullsnes, "SNES APU Main
; CPU Communication Port") and sets the DSP up. Every wait is bounded.

rt_sound_init:
    ldx #$0030
@clear:
    stz.w VOICE_WANT,x
    stz.w VOICE_HAS,x
    stz.w VOICE_ZONE,x
    stz.w VOICE_NEW,x
    dex
    dex
    bpl @clear
    stz.w SND_NON
    stz.w SND_HEAD
    stz.w SND_TAIL
    stz.w SND_DEAD
    stz.b SND_SEQ
    lda #$0020
    sta.w SND_FLG

    ldx #$0000          ; timeout: 65536 polls
@ready:
    lda.l $002140
    cmp #$BBAA
    beq @hello
    dex
    bne @ready
    jra @dead
@hello:
    lda #$0200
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
    lda #$0200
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
    ldx #$0000
@dsp:
    lda.l dsp_init,x
    jsr.w snd_push
    inx
    inx
    cpx #DSP_INIT_LEN
    bne @dsp
    jsr.w sound_send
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

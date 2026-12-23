; Voices: DSP voice n is voice n. The program writes what it wants; EndFrame
; turns the differences into a queue of DSP register writes and sends as many as
; the sound processor takes. KON and KOF are written once per frame.

rt_voice:
    lda.b HAL0
    cmp #6
    bcs @ignore
    asl
    asl
    asl
    tax
    lda.b HAL1
    sta.w VOICE_WANT,x
    lda.b HAL2
    sta.w VOICE_WANT+2,x
    lda.b HAL3
    and #$000F
    sta.w VOICE_WANT+4,x
@ignore:
    rtl

; A = value << 8 | register. Keeps X.
snd_push:
    phx
    ldx.w SND_TAIL
    sta.w SND_QUEUE,x
    txa
    inc
    inc
    and #$00FF
    sta.w SND_TAIL
    plx
    rts

; A = an 8-bit value for voice register T5 of the voice based at T4.
push_voice:
    xba
    ora.b T4
    ora.b T5
    jmp snd_push

sound_flush:
    lda.w SND_DEAD
    beq @alive
    rts
@alive:
    stz.b T0            ; KON
    stz.b T1            ; KOF
    lda #$0001
    sta.b T3            ; this voice's bit
    stz.b T4            ; this voice's registers
    ldx #$0000
@voice:
    lda.w SND_HEAD      ; room for this voice and the closing writes
    sec
    sbc.w SND_TAIL
    dec
    dec
    and #$00FF
    cmp #24
    jcc @next
    lda.w VOICE_WANT+4,x
    bne @sounds
    lda.w VOICE_HAS+4,x
    jeq @next
    stz.w VOICE_HAS+4,x
    lda.b T3
    tsb.b T1
    jra @next
@sounds:
    stz.b T6            ; nonzero to key the voice on
    lda.w VOICE_HAS+4,x
    bne @wave
    inc.b T6
@wave:
    lda.w VOICE_WANT,x
    cmp #4
    bne @tone
    ; The noise rate is shared and three table entries make an octave: a
    ; quarter of the note number, plus 13 so that the noise is clocked near 32
    ; times the pitch, as on the PC.
    lda.w VOICE_WANT+2,x
    lsr
    lsr
    lsr
    lsr
    lsr
    lsr
    clc
    adc #13
    cmp #32
    bcc @rate
    lda #31
@rate:
    ora #$0020          ; echo writes stay off
    cmp.w SND_FLG
    beq @noise
    sta.w SND_FLG
    xba
    ora #$006C
    jsr.w snd_push
@noise:
    lda #4
@tone:
    sta.b T2            ; the wave
    lda.w VOICE_WANT+2,x
    cmp #2048
    bcc @in_range
    lda #2047
@in_range:
    asl
    phx
    tax
    lda.l pitch_table,x
    plx
    pha                 ; the pitch; the top bit marks the short samples
    cmp #$8000
    bcc @sample
    lda.b T2
    cmp #4
    beq @sample         ; noise has no pitch
    ora #$0008
    sta.b T2
@sample:
    lda.b T2
    cmp.w VOICE_HAS,x
    beq @pitch
    eor.w VOICE_HAS,x
    and #$0007          ; only a new wave keys the voice on again
    beq @same_wave
    inc.b T6
@same_wave:
    lda.b T2
    sta.w VOICE_HAS,x
    and #$0008          ; the short samples follow the four long ones
    lsr
    sta.b T5
    lda.b T2
    and #$0003          ; noise plays over the square sample
    ora.b T5
    ldy #$0004
    sty.b T5
    jsr.w push_voice
@pitch:
    pla
    cmp.w VOICE_HAS+2,x
    beq @volume
    sta.w VOICE_HAS+2,x
    ldy #$0002
    sty.b T5
    and #$00FF
    jsr.w push_voice
    lda.w VOICE_HAS+2,x
    xba
    and #$003F
    ldy #$0003
    sty.b T5
    jsr.w push_voice
@volume:
    lda.w VOICE_WANT+4,x
    cmp.w VOICE_HAS+4,x
    beq @key
    sta.w VOICE_HAS+4,x
    phx
    asl
    tax
    lda.l volume_table,x
    plx
    stz.b T5
    pha
    jsr.w push_voice
    pla
    ldy #$0001
    sty.b T5
    jsr.w push_voice
@key:
    lda.b T6
    jeq @next
    lda.b T3
    tsb.b T0
@next:
    asl.b T3
    lda.b T4
    clc
    adc #$0010
    sta.b T4
    txa
    clc
    adc #8
    tax
    cpx #48
    jne @voice

    ; KOF stays set until the voice is keyed on again, and is cleared first.
    lda.b T0
    eor #$FFFF
    sta.b T2
    lda.w SND_KOF
    ora.b T1
    and.b T2
    cmp.w SND_KOF
    beq @noise_bits
    sta.w SND_KOF
    xba
    ora #$005C
    jsr.w snd_push
@noise_bits:
    stz.b T2
    lda #$0001
    sta.b T3
    ldx #$0000
@scan:
    lda.w VOICE_HAS,x
    cmp #4
    bne @not_noise
    lda.b T3
    tsb.b T2
@not_noise:
    asl.b T3
    txa
    clc
    adc #8
    tax
    cpx #48
    bne @scan
    lda.b T2
    cmp.w SND_NON
    beq @keys
    sta.w SND_NON
    xba
    ora #$003D
    jsr.w snd_push
@keys:
    lda.b T0
    beq sound_send
    xba
    ora #$004C
    jsr.w snd_push

; Sends queued writes until the queue is empty or the processor does not
; answer in time; what is left goes next frame.
sound_send:
    lda.w SND_HEAD
    cmp.w SND_TAIL
    beq @done
    ldy #600
    sep #$20
    .a8
@wait:
    lda.l $002140
    cmp.b SND_SEQ
    beq @ready
    dey
    bne @wait
    rep #$20
    .a16
@done:
    rts
@ready:
    rep #$20
    .a16
    ldx.w SND_HEAD
    lda.w SND_QUEUE,x
    sta.l $002141       ; register to port 1, value to port 2
    sep #$20
    .a8
    lda.b SND_SEQ
    inc
    sta.b SND_SEQ
    sta.l $002140
    rep #$20
    .a16
    lda.w SND_HEAD
    inc
    inc
    and #$00FF
    sta.w SND_HEAD
    bra sound_send

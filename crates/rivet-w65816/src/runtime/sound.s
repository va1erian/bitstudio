; Voices: DSP voice n is voice n. The program writes what it wants; EndFrame
; turns the differences into a queue of DSP register writes and sends as many as
; the sound processor takes. KON is written once per frame. KOF never is: it
; ends every note in 8 ms, so a note let go falls by its GAIN register instead.
;
; A wave has four samples in a row in the directory, for four ranges of pitch.
; Writing another sample number while a note sounds has the DSP go there when
; the sample in play ends (fullsnes, "SNES APU DSP BRR Samples"; jgenesis
; snes-core/src/apu/dsp.rs, `decode_brr_group`), which every sample does after
; one wave. So a note walks through a wavetable.

; An instrument record, 16 bytes.
I_ADSR   = 0            ; ADSR1, ADSR2
I_GAIN   = 2            ; the GAIN of a note let go
I_SAMPLE = 4            ; the first sample of its first wave
I_LAST   = 6            ; 4 * its last wave
I_REPEAT = 8            ; 4 * the wave after that
I_SWEEP  = 10           ; frames per wave
I_DROP   = 12           ; how far its waves are below the note, as a pitch
I_NOISE  = 14           ; nonzero for noise

rt_voice:
    lda.b HAL0
    cmp #6
    bcs @ignore
    asl
    asl
    asl
    tax
    lda.b HAL3
    and #$000F
    beq @volume
    ldy.w VOICE_WANT+4,x
    bne @held
    inc.w VOICE_WANT+6,x
@held:
    pha
    lda.b HAL1
    sta.w VOICE_WANT,x
    lda.b HAL2
    sta.w VOICE_WANT+2,x
    inc.w VOICE_NEW,x
    pla
@volume:
    sta.w VOICE_WANT+4,x
@ignore:
    rtl

; Queues a write, and sends the oldest one if the sound processor is waiting: it
; works on that while the next is made. A = value << 8 | register. Keeps X.
snd_push:
    phx
    ldx.w SND_TAIL
    sta.w SND_QUEUE,x
    txa
    inc
    inc
    and #$00FF
    sta.w SND_TAIL
    sep #$20
    .a8
    lda.l $002140
    cmp.b SND_SEQ
    bne @busy
    jsr.w send_one
@busy:
    rep #$20
    .a16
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
    lda.w VOICE_WANT,x
    asl
    asl
    asl
    asl
    sta.b T1            ; its instrument
    lda.w VOICE_WANT+4,x
    bne @sounds
    stz.w VOICE_WANT+6,x
    lda.w VOICE_HAS+4,x
    jeq @next
    jsr.w voice_release
    jmp @next
@sounds:
    lda.w VOICE_WANT+6,x
    beq @held
    jsr.w voice_strike
    bra @changed
@held:
    lda.w VOICE_NEW,x
    bne @changed
    dec.w VOICE_WAVE+2,x
    jpl @next           ; the same wave goes on
    inc.w VOICE_WAVE+2,x
@changed:
    stz.w VOICE_NEW,x
    jsr.w voice_wave    ; T2 = the first sample of the wave
    jsr.w voice_pitch
    jsr.w voice_volume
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

    lda.b T0
    jeq sound_send
    ; Which voices play noise, now that one was struck.
    stz.b T2
    lda #$0001
    sta.b T3
    ldx #$0000
@scan:
    lda.w VOICE_HAS+6,x
    beq @not_noise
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
    xba
    ora #$004C
    jsr.w snd_push
    jra sound_send

; The routines for one voice: X = its record, T1 = its instrument.

voice_release:
    stz.w VOICE_HAS+4,x
    lda #$0001
    sta.w VOICE_WAVE+6,x
    ldy #$0005
    sty.b T5
    lda #$0000          ; ADSR off: GAIN takes over
    jmp.w push_voice

voice_strike:
    stz.w VOICE_WANT+6,x
    stz.w VOICE_HAS+4,x ; the level depends on the instrument too
    stz.w VOICE_WAVE,x
    lda.b T3
    tsb.b T0
    phx
    ldx.b T1
    lda.l instrument_data+I_NOISE,x
    tay
    lda.l instrument_data+I_SWEEP,x
    plx
    sta.w VOICE_WAVE+2,x
    tya
    sta.w VOICE_HAS+6,x
    lda.b T1
    inc
    cmp.w VOICE_WAVE+4,x
    beq @envelope       ; the sound processor still has the rest
    sta.w VOICE_WAVE+4,x
    phx
    ldx.b T1
    lda.l instrument_data+I_ADSR+1,x
    tay
    lda.l instrument_data+I_GAIN,x
    plx
    phy
    ldy #$0007
    sty.b T5
    jsr.w push_voice
    pla
    and #$00FF
    ldy #$0006
    sty.b T5
    jsr.w push_voice
    bra @adsr
@envelope:
    lda.w VOICE_WAVE+6,x
    beq @done
@adsr:
    stz.w VOICE_WAVE+6,x
    phx
    ldx.b T1
    lda.l instrument_data+I_ADSR,x
    plx
    and #$00FF
    ldy #$0005
    sty.b T5
    jmp.w push_voice
@done:
    rts

; T2 = the first sample of the wave the voice has come to.
voice_wave:
    lda.w VOICE_WAVE,x
    ldy.w VOICE_WAVE+2,x
    phx
    ldx.b T1
    sta.b T2
    dey
    bpl @stay           ; this wave is not over
    cmp.l instrument_data+I_LAST,x
    bne @onward
    lda.l instrument_data+I_REPEAT,x
    bra @arrived
@onward:
    clc
    adc #4
@arrived:
    sta.b T2
    lda.l instrument_data+I_SWEEP,x
    tay
    dey
@stay:
    lda.b T2
    pha
    clc
    adc.l instrument_data+I_SAMPLE,x
    sta.b T2
    pla
    plx
    sta.w VOICE_WAVE,x
    tya
    sta.w VOICE_WAVE+2,x
    rts

; Writes the sample and the pitch register, or the noise rate, if they changed.
voice_pitch:
    lda.w VOICE_HAS+6,x
    bne noise_pitch
    lda.w VOICE_WANT+2,x
    cmp #2048
    bcc @in_range
    lda #2047
@in_range:
    phx
    ldx.b T1
    sec
    sbc.l instrument_data+I_DROP,x
    bcs @not_below
    lda #0
@not_below:
    asl
    tax
    lda.l pitch_table,x
    plx
    pha                 ; the pitch; the top two bits choose the sample
    asl
    rol
    rol
    and #$0003
    ora.b T2
    cmp.w VOICE_HAS,x
    beq @same_sample
    sta.w VOICE_HAS,x
    ldy #$0004
    sty.b T5
    jsr.w push_voice
@same_sample:
    pla
    cmp.w VOICE_HAS+2,x
    beq @done
    pha
    eor.w VOICE_HAS+2,x
    tay
    pla
    sta.w VOICE_HAS+2,x
    phy
    ldy #$0002
    sty.b T5
    and #$00FF
    jsr.w push_voice
    pla
    and #$3F00
    beq @done           ; a small step leaves the high half alone
    lda.w VOICE_HAS+2,x
    xba
    and #$003F
    ldy #$0003
    sty.b T5
    jmp.w push_voice
@done:
    rts

; The noise rate is shared and three table entries make an octave: a quarter of
; the note number, plus 13 so that the noise is clocked near 32 times the pitch,
; as on the PC.
noise_pitch:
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
    beq @done
    sta.w SND_FLG
    xba
    ora #$006C
    jmp.w snd_push
@done:
    rts

voice_volume:
    lda.w VOICE_WANT+4,x
    cmp.w VOICE_HAS+4,x
    beq @done
    sta.w VOICE_HAS+4,x
    phx
    asl
    tax
    lda.l volume_table,x
    plx
    ldy.w VOICE_HAS+6,x
    beq @level
    lsr                 ; noise swings between the extremes, unlike the waves:
    lsr                 ; a quarter is as loud beside them as on the others
@level:
    stz.b T5
    pha
    jsr.w push_voice
    pla
    ldy #$0001
    sty.b T5
    jmp.w push_voice
@done:
    rts

; Sends queued writes until the queue is empty or the processor does not
; answer in time; what is left goes next frame.
sound_send:
    lda.w SND_HEAD
    cmp.w SND_TAIL
    beq @done
    ldy #600
    sep #$20
    .a8
    lda.b SND_SEQ
@wait:
    cmp.l $002140
    beq @ready
    dey
    bne @wait
    rep #$20
    .a16
@done:
    rts
@ready:
    jsr.w send_one
    bra sound_send

; Sends the oldest queued write to the processor, which waits for it. Changes A,
; which becomes 16 bits wide, and X.
send_one:
    rep #$20
    .a16
    ldx.w SND_HEAD
    lda.w SND_QUEUE,x
    sta.l $002141       ; register to port 1, value to port 2
    sep #$20
    .a8
    inc.b SND_SEQ
    lda.b SND_SEQ
    sta.l $002140
    rep #$20
    .a16
    txa
    inc
    inc
    and #$00FF
    sta.w SND_HEAD
    rts

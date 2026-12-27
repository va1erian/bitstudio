; (voice, instrument, pitch, volume)
;
; The upper half of the volume byte is how many steps quieter the game wants it.
; The first volume above 0 keys a note on and 0 keys it off; how it sounds and
; ends in between is up to the envelopes of its operators.
hal_voice:
    movem.l a2-a3,-(sp)                 ; in two, as in `call_at_blank`
    movem.l d3-d7,-(sp)
    move.w (rt_args).w,d3
    cmpi.w #6,d3
    bcc .done
    move.w d3,d0
    lsl.w #3,d0
    lea (rt_voices).w,a2
    adda.w d0,a2
    move.w (rt_args+4).w,d6             ; pitch
    move.w (rt_args+6).w,d7             ; volume, and how much quieter above it
    andi.w #$FF,d7
    beq .release
    cmpi.w #16,d7
    bcs .as_written
    move.w d7,d0                        ; from here on, 0 is a note held in silence
    lsr.w #4,d0
    andi.w #15,d7
    sub.w d0,d7
    bcc .as_written
    moveq #0,d7
.as_written:
    move.w (rt_args+2).w,d5             ; instrument
    moveq #0,d0
    move.w d5,d0
    lsl.l #5,d0
    lea instrument_data,a3
    adda.l d0,a3
; if samples
    cmpi.b #2,I_NOISE(a3)
    bcs .no_sample
    jsr sample_note
    bra .done
.no_sample:
; end if
    tst.b I_NOISE(a3)
    bne .noise
    tst.b V_NOISE(a2)
    beq .fm
    clr.b V_NOISE(a2)                   ; leaving noise
    jsr noise_update
.fm:
    tst.b V_KEYED(a2)
    beq .strike
    cmp.w V_PITCH(a2),d6
    beq .same_pitch
    move.w d6,V_PITCH(a2)
    jsr write_pitch
.same_pitch:
    cmp.b V_VOL(a2),d7
    beq .done
    move.b d7,V_VOL(a2)
    jsr write_level
    bra .done
.strike:
    cmp.b V_PATCH(a2),d5
    beq .patched
    jsr write_patch
    move.b d5,V_PATCH(a2)
.patched:
    move.w d6,V_PITCH(a2)
    move.b d7,V_VOL(a2)
    jsr write_level
    jsr write_pitch
    move.b #1,V_KEYED(a2)
    jsr key_code
    ori.w #$F0,d1                       ; all four operators on
    moveq #$28,d0
    moveq #0,d2
    jsr ym_write
    bra .done
.noise:
    jsr key_off
    move.b #1,V_NOISE(a2)
    move.b d7,V_VOL(a2)
    move.w d6,V_PITCH(a2)
    jsr noise_update
    bra .done
.release:
    clr.b V_VOL(a2)
; if samples
    jsr sample_release
; end if
    jsr key_off
    tst.b V_NOISE(a2)
    beq .done
    clr.b V_NOISE(a2)
    jsr noise_update
.done:
    movem.l (sp)+,d3-d7
    movem.l (sp)+,a2-a3
    rts

; Lets go of the note channel d3 holds, if any.
key_off:
    tst.b V_KEYED(a2)
    beq .done
    clr.b V_KEYED(a2)
    jsr key_code
    moveq #$28,d0
    moveq #0,d2
    jsr ym_write
.done:
    rts

; Sets channel d3 to instrument a3. Drums change it at every stroke, so what the
; one before it has the same is not written again.
write_patch:
    movem.l d5-d6/a4,-(sp)
    lea instrument_data,a4
    moveq #0,d0
    move.b V_PATCH(a2),d0
    lsl.w #5,d0
    adda.w d0,a4
    jsr ym_channel
    move.w #$B0,d0
    add.w d4,d0
    move.b I_CONNECT(a3),d1
    jsr ym_write
    lea I_OPERATORS(a3),a1
    moveq #$30,d6
    add.w d4,d6
    moveq #OPERATOR_REGISTERS-1,d5
    lea I_OPERATORS(a4),a4
.register:
    move.b (a1)+,d1
    cmp.b (a4)+,d1
    bne .write
    cmpi.b #$FF,V_PATCH(a2)             ; there was none
    beq .write
    moveq #-4,d0
    and.w d5,d0
    cmpi.w #OPERATOR_REGISTERS-8,d0     ; levels depend on the volume too
    bne .same
.write:
    move.w d6,d0
    jsr ym_write
.same:
    addq.w #4,d6
    dbra d5,.register
    movem.l (sp)+,d5-d6/a4
    rts

; Total levels ($40 .. $4C) of the operators of channel d3 that are heard, for
; volume d7 and instrument a3.
write_level:
    movem.l d3/d5-d7,-(sp)
    jsr ym_channel
    lea volume_level,a1
    moveq #0,d6
    move.b (a1,d7.w),d6
    moveq #0,d7
    move.b I_CARRIERS(a3),d7
    lea I_LEVELS(a3),a1
    moveq #$40,d5
    add.w d4,d5
    moveq #3,d3
.operator:
    moveq #0,d1
    move.b (a1)+,d1
    lsr.w #1,d7
    bcc .next
    add.w d6,d1
    cmpi.w #127,d1
    bls .fits
    moveq #127,d1
.fits:
    move.w d5,d0
    jsr ym_write
.next:
    addq.w #4,d5
    dbra d3,.operator
    movem.l (sp)+,d3/d5-d7
    rts

; Frequency of pitch d6 (MIDI note * 16) for channel d3. The table holds one
; octave of F-numbers for block 4.
write_pitch:
    jsr ym_channel
    moveq #0,d0
    move.w d6,d0
    cmpi.w #LAST_PITCH,d0
    bls .in_range
    move.w #LAST_PITCH,d0
.in_range:
    ; Octave, and position in it. Nothing can interrupt a division, and it would hold
    ; up the colour of a line (hal_lines).
    moveq #-1,d1
.octave:
    addq.w #1,d1
    subi.w #192,d0
    bcc .octave
    addi.w #192,d0
    add.w d0,d0
    lea pitch_table,a1
    move.w (a1,d0.w),d0
    subq.w #1,d1                        ; block
    bpl .not_below
    lsr.w #1,d0
    moveq #0,d1
.not_below:
    cmpi.w #7,d1
    bls .block
    add.w d0,d0                         ; the octave above the last block
    moveq #7,d1
.block:
    lsl.w #8,d1
    lsl.w #3,d1
    or.w d0,d1                          ; block : F-number
    move.w d1,-(sp)
    lsr.w #8,d1                         ; high byte first
    move.w #$A4,d0
    add.w d4,d0
    jsr ym_write
    move.w (sp)+,d1
    move.w #$A0,d0
    add.w d4,d0
    jmp ym_write

; The PSG's noise follows the loudest voice that asks for noise.
noise_update:
    lea (rt_voices).w,a0
    moveq #0,d0                         ; volume
    moveq #0,d1                         ; pitch
    moveq #5,d2
.voice:
    tst.b V_NOISE(a0)
    beq .next
    cmp.b V_VOL(a0),d0
    bhi .next
    move.b V_VOL(a0),d0
    move.w V_PITCH(a0),d1
.next:
    addq.l #8,a0
    dbra d2,.voice
    moveq #15,d2
    sub.w d0,d2                         ; attenuation, 2 dB a step
    ori.w #$F0,d2
    tst.w d0
    beq .attenuate
    cmpi.w #127*16,d1
    bls .in_range
    move.w #127*16,d1
.in_range:
    lsr.w #4,d1                         ; whole notes are fine enough
    add.w d1,d1
    lea noise_period,a0
    move.w (a0,d1.w),d1                 ; for the third tone, the noise's clock
    move.w d1,d0
    andi.w #15,d0
    ori.w #$C0,d0
    move.b d0,(PSG_PORT).l
    lsr.w #4,d1
    move.b d1,(PSG_PORT).l
.attenuate:
    cmp.b (rt_noise_att).w,d2
    beq .done
    move.b d2,(rt_noise_att).w
    move.b d2,(PSG_PORT).l
.done:
    rts

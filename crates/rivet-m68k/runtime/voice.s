; (voice, wave, pitch, volume)
hal_voice:
    movem.l d3-d7/a2,-(sp)
    move.w (rt_args).w,d3
    cmpi.w #6,d3
    bcc .done
    move.w d3,d0
    lsl.w #3,d0
    lea (rt_voices).w,a2
    adda.w d0,a2
    move.w (rt_args+2).w,d5             ; wave
    cmpi.w #4,d5
    bls .wave
    moveq #4,d5
.wave:
    move.w (rt_args+4).w,d6             ; pitch
    move.w (rt_args+6).w,d7             ; volume
    andi.w #15,d7
    cmp.b V_WAVE(a2),d5
    bne .changed
    cmp.b V_VOL(a2),d7
    bne .changed
    cmp.w V_PITCH(a2),d6
    beq .done
.changed:
    move.b V_WAVE(a2),-(sp)             ; old wave (high byte of the word)
    move.b d5,V_WAVE(a2)
    cmpi.b #4,d5
    beq .noise
    cmpi.b #4,(sp)
    bne .fm
.noise:
    move.b d7,V_VOL(a2)
    move.w d6,V_PITCH(a2)
    movem.l d3/d5-d7,-(sp)
    jsr noise_update
    movem.l (sp)+,d3/d5-d7
    addq.l #2,sp
    cmpi.w #4,d5
    beq .silent_fm
    bra .fm_new                         ; leaving noise: write everything
.fm:
    addq.l #2,sp
    tst.w d7
    beq .silent
    tst.b V_KEYED(a2)
    beq .fm_new
    cmp.w V_PITCH(a2),d6
    beq .same_pitch
    move.w d6,V_PITCH(a2)
    jsr write_pitch
.same_pitch:
    cmp.b V_PATCH(a2),d5
    bne .new_patch
    cmp.b V_VOL(a2),d7
    beq .done
    bra .level
.new_patch:
    jsr write_patch
.level:
    move.b d7,V_VOL(a2)
    jsr write_level
    bra .done
.silent:
    move.b d7,V_VOL(a2)
    move.w d6,V_PITCH(a2)
.silent_fm:
    tst.b V_KEYED(a2)
    beq .done
    clr.b V_KEYED(a2)
    jsr key_code                        ; all operators off
    moveq #$28,d0
    moveq #0,d2
    jsr ym_write
    moveq #0,d7
    jsr write_level                     ; full attenuation
    bra .done
.fm_new:
    move.b d7,V_VOL(a2)
    move.w d6,V_PITCH(a2)
    tst.w d7
    beq .silent_fm
    jsr write_pitch                     ; may write the patch as well
    cmp.b V_PATCH(a2),d5
    beq .patched
    jsr write_patch
.patched:
    jsr write_level
    tst.b V_KEYED(a2)
    bne .done
    move.b #1,V_KEYED(a2)
    jsr key_code
    ori.w #$F0,d1                       ; all four operators on
    moveq #$28,d0
    moveq #0,d2
    jsr ym_write
.done:
    movem.l (sp)+,d3-d7/a2
    rts

; d0 = 4 * the entry of wave d5 in the patch tables, whose second half is for
; notes from HIGH_NOTE on.
patch_entry:
    move.w d5,d0
    tst.b V_HIGH(a2)
    beq .low
    addq.w #4,d0
.low:
    lsl.w #2,d0
    rts

; The timbre of wave d5: how the operators are connected, how strongly the two
; modulators ($40 and $44) act, and the multiples ($30) of all four.
write_patch:
    move.b d5,V_PATCH(a2)
    movem.l d5-d7,-(sp)
    jsr ym_channel
    jsr patch_entry
    move.w d0,d5
    lsr.w #2,d0
    lea patch_connection,a1
    move.b (a1,d0.w),d1
    move.w #$B0,d0
    add.w d4,d0
    jsr ym_write
    lea patch_level,a1
    adda.w d5,a1
    moveq #$40,d6
    add.w d4,d6
    moveq #1,d7
.modulator:
    move.b (a1)+,d1
    move.w d6,d0
    jsr ym_write
    addq.w #4,d6
    dbra d7,.modulator
; Multiples are doubled for each octave that the block number cannot express,
; from C8 on. A harmonic past the largest multiple, 15, is
; inaudible there and joins the fundamental.
    lea patch_multiple,a1
    adda.w d5,a1
    moveq #$30,d6
    add.w d4,d6
    moveq #0,d5
    move.b V_HIGH(a2),d5
    beq .doubled
    subq.w #1,d5
.doubled:
    moveq #3,d7
.operator:
    moveq #0,d1
    move.b (a1)+,d1
    lsl.w d5,d1
    cmpi.w #15,d1
    bls .fits
    moveq #1,d1
    lsl.w d5,d1
.fits:
    move.w d6,d0
    jsr ym_write
    addq.w #4,d6
    dbra d7,.operator
    tst.b V_KEYED(a2)
    beq .quiet
    ; Both pairs have to start together, or their sum is another wave: key off
    ; and on again.
    jsr key_code
    moveq #$28,d0
    moveq #0,d2
    jsr ym_write
    ori.w #$F0,d1
    jsr ym_write
.quiet:
    movem.l (sp)+,d5-d7
    rts

; Total level of the two carriers ($48 and $4C) of channel d3 for volume
; d7, wave d5.
write_level:
    movem.l d5-d7,-(sp)
    jsr ym_channel
    moveq #127,d6                       ; silent
    tst.w d7
    beq .silent
    lea volume_level,a1
    moveq #0,d6
    move.b (a1,d7.w),d6
.silent:
    jsr patch_entry
    lea patch_level+2,a1
    adda.w d0,a1
    moveq #$48,d5
    add.w d4,d5
    moveq #1,d7
.operator:
    moveq #0,d1
    move.b (a1)+,d1
    add.w d6,d1
    cmpi.w #127,d1
    bls .ok
    moveq #127,d1
.ok:
    move.w d5,d0
    jsr ym_write
    addq.w #4,d5
    dbra d7,.operator
    movem.l (sp)+,d5-d7
    rts

; Frequency of pitch d6 (MIDI note * 16) for channel d3, wave d5, volume d7;
; and the timbre, if the note came to or left the top octaves. The table
; holds one octave of F-numbers for block 4.
write_pitch:
    jsr ym_channel
    moveq #0,d0
    move.w d6,d0
    divu.w #192,d0                      ; octave, and position in it
    move.w d0,d1
    swap d0
    add.w d0,d0
    lea pitch_table,a1
    move.w (a1,d0.w),d0
    subq.w #1,d1                        ; block
    bpl .low
    lsr.w #1,d0
    moveq #0,d1
.low:
    moveq #0,d2
    cmpi.w #HIGH_NOTE*16,d6
    bcs .block
    moveq #1,d2
    cmpi.w #7,d1
    bls .block
    move.w d1,d2
    subq.w #6,d2
    moveq #7,d1                         ; the last block
    cmpi.w #4,d2
    bls .block
    moveq #4,d2
.block:
    lsl.w #8,d1
    lsl.w #3,d1
    or.w d1,d0                          ; block : F-number
    move.w d0,-(sp)
    cmp.b V_HIGH(a2),d2
    beq .same_height
    move.b d2,V_HIGH(a2)
    jsr write_patch
    jsr write_level
.same_height:
    jsr ym_channel
    move.w (sp),d1
    lsr.w #8,d1                         ; high byte first
    move.w #$A4,d0
    add.w d4,d0
    jsr ym_write
    move.w (sp)+,d1
    move.w #$A0,d0
    add.w d4,d0
    jsr ym_write
    rts

; The PSG's noise follows the loudest voice that asks for noise.
noise_update:
    lea (rt_voices).w,a0
    moveq #0,d0                         ; volume
    moveq #0,d1                         ; pitch
    moveq #5,d2
.voice:
    cmpi.b #4,V_WAVE(a0)
    bne .next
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
    move.w #$E4,d0                      ; white noise, highest rate
    cmpi.w #96*16,d1
    bcc .control
    addq.w #1,d0
    cmpi.w #60*16,d1
    bcc .control
    addq.w #1,d0
.control:
    cmp.b (rt_noise_ctl).w,d0           ; writing restarts the noise
    beq .attenuate
    move.b d0,(rt_noise_ctl).w
    move.b d0,(PSG_PORT).l
.attenuate:
    cmp.b (rt_noise_att).w,d2
    beq .done
    move.b d2,(rt_noise_att).w
    move.b d2,(PSG_PORT).l
.done:
    rts

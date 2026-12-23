; Six voices on the YM2612's FM channels, noise on the PSG. Register numbers
; are those of the YM2612 manual, as decoded by jgenesis
; genesis-components/src/ym2612.rs.

; Writes d1.b to register d0.b of the part whose port offset is d2.w.
ym_write:
    lea (YM_PORT).l,a0
.busy:
    btst #7,(a0)
    bne .busy
    move.b d0,(a0,d2.w)
    nop
.busy2:
    btst #7,(a0)
    bne .busy2
    move.b d1,1(a0,d2.w)
    rts

; d3 = channel 0-5 to d2 = part offset and d4 = channel within the part.
ym_channel:
    moveq #0,d2
    move.w d3,d4
    cmpi.w #3,d4
    bcs .first
    subq.w #3,d4
    moveq #2,d2
.first:
    rts

; d1 = key register value for channel d3 (bits 0-2).
key_code:
    move.w d3,d1
    cmpi.w #3,d1
    bcs .first
    addq.w #1,d1
.first:
    rts

sound_init:
    movem.l d3-d7,-(sp)
    jsr sound_off
    moveq #0,d2
    moveq #$22,d0                       ; LFO off
    moveq #0,d1
    jsr ym_write
    moveq #$27,d0                       ; channel 3 normal, timers off
    jsr ym_write
    moveq #$2B,d0                       ; DAC off
    jsr ym_write
    moveq #0,d3
.channel:
    jsr ym_channel
    lea channel_setup(pc),a1
    moveq #channel_setup_count-1,d5
.register:
    moveq #0,d0
    move.b (a1)+,d0
    add.w d4,d0
    move.b (a1)+,d1
    jsr ym_write
    dbra d5,.register
    move.w d3,d0
    lsl.w #3,d0
    lea (rt_voices).w,a1
    move.b #$FF,(a1,d0.w)               ; no wave yet
    move.b #$FF,V_PATCH(a1,d0.w)
    clr.b V_SHIFT(a1,d0.w)
    addq.w #1,d3
    cmpi.w #6,d3
    bne .channel
    move.b #$FF,(rt_noise_att).w
    movem.l (sp)+,d3-d7
    rts

; Register and value for each channel: algorithm 7 (four carriers), both
; speakers, instant attack, no decay, fast release.
channel_setup:
    dc.b $B0,$07, $B4,$C0
    dc.b $40,$7F, $44,$7F, $48,$7F, $4C,$7F
    dc.b $50,$1F, $54,$1F, $58,$1F, $5C,$1F
    dc.b $60,$00, $64,$00, $68,$00, $6C,$00
    dc.b $70,$00, $74,$00, $78,$00, $7C,$00
    dc.b $80,$0F, $84,$0F, $88,$0F, $8C,$0F
    dc.b $90,$00, $94,$00, $98,$00, $9C,$00
channel_setup_count equ (*-channel_setup)>>1
    even

; Everything quiet.
sound_off:
    movem.l d3-d4,-(sp)
    move.b #$9F,(PSG_PORT).l
    move.b #$BF,(PSG_PORT).l
    move.b #$DF,(PSG_PORT).l
    move.b #$FF,(PSG_PORT).l
    moveq #0,d3
.channel:
    jsr key_code
    moveq #$28,d0
    moveq #0,d2
    jsr ym_write
    addq.w #1,d3
    cmpi.w #6,d3
    bne .channel
    movem.l (sp)+,d3-d4
    rts

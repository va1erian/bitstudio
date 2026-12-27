; Samples, which the Z80 plays; see z80.s. There is one at a time at any pitch, and one
; drum, which is a sample that is only struck at one note (`Sample::is_drum`): a new
; one takes the place of the last of its kind, whatever voice that is of. Beside them
; the 68000 has to have the bus of the Z80 to tell it anything, for as short as possible.

; Stops the Z80, until 0 is written there. It may have to finish an instruction.
take_z80:
    move.w #$100,(Z80_BUSREQ).l
    btst #0,(Z80_BUSREQ).l
    bne take_z80
    rts

; Called when a blank begins, before anything is copied from the ROM: the Z80 may still
; have to finish a slot, 400 of its cycles, before it leaves the ROM alone. It would
; stop until the copy is done.
; The vertical interrupt calls this in the middle of the program's work, so all of d0
; is kept: `moveq` writes all 32 bits, and a word restored would leave the upper half
; of whatever the program had there cleared.
z80_looks_away:
    move.l d0,-(sp)
    moveq #47,d0                        ; 860 cycles from the interrupt on, at least
.wait:
    dbra d0,.wait
    move.l (sp)+,d0
    rts

; Loads the Z80's memory and starts it. The bus is taken.
start_z80:
    lea (Z80_RAM).l,a0
    lea (z80_memory).l,a1
    movea.l (a1),a1
    move.w #$1FFF,d0
.byte:
    move.b (a1)+,(a0)+
    dbra d0,.byte
    move.b #BLANK,(Z_BLANK_SLOTS).l
    move.w #0,(Z80_RESET).l             ; the YM2612 too: it needs 192 cycles
    moveq #24,d0                        ; (jgenesis genesis-core/src/bus.rs)
.reset:
    dbra d0,.reset
    move.w #0,(Z80_BUSREQ).l
    move.w #$100,(Z80_RESET).l
    rts

; The slots of a blank, 336 Z80 cycles each and a line 228: 38 lines (jgenesis
; genesis-components/src/vdp.rs). A PAL blank has 89, but no more is ever copied there:
; `upload_rows` ends with line 256, and all else has a fixed size.
BLANK       equ 27

; Has the Z80 write d1.b to register d0.b of the part whose port offset is d2.w. The
; samples are late by as long as this has the bus, so all else is done before.
ym_write:
    move.w d3,-(sp)
    lea (Z_QUEUE).l,a0
    moveq #0,d3
    move.b (rt_ym_head).w,d3
    adda.w d3,a0
    addq.b #1,d3
    move.b d3,(rt_ym_head).w
.again:
    move.w #$100,(Z80_BUSREQ).l
.wait:
    btst #0,(Z80_BUSREQ).l
    bne .wait
    cmp.b (Z_Q_TAIL).l,d3
    beq .full
    move.b d2,(a0)
    move.b d0,$100(a0)
    move.b d1,$200(a0)
    move.b d3,(Z_Q_HEAD).l
    move.w #0,(Z80_BUSREQ).l
    move.w (sp)+,d3
    rts
.full:
    move.w #0,(Z80_BUSREQ).l
    bra .again

; Plays instrument a3 on voice a2, d3, with pitch d6 and volume d7.
sample_note:
    cmpi.b #3,I_NOISE(a3)
    beq drum_note
    tst.b V_SAMPLE(a2)
    beq .strike
    cmp.w (rt_sample_owner).w,d3
    bne .done                           ; another voice has taken its place
    cmp.w V_PITCH(a2),d6
    bne .change
    cmp.b V_VOL(a2),d7
    beq .done
.change:
    jsr sample_step
    jsr take_z80
    jsr .settings
    move.b #1,(Z_M_TUNE).l
    move.w #0,(Z80_BUSREQ).l
.done:
    rts
.strike:
    move.b #2,V_SAMPLE(a2)
    lea (rt_sample_owner).w,a0
    tst.w d7
    beq unheard
    move.w d3,(a0)
    jsr sample_step
    lea I_NOTE(a3),a1
    lea (Z_M_BANK).l,a0
    jsr take_z80
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    jsr .settings
    move.b #0,(Z_M_RELEASE).l
    move.b #1,(Z_M_STRIKE).l
    move.w #0,(Z80_BUSREQ).l
    rts
.settings:
    move.b d0,(Z_M_FRACTION).l
    lsr.w #8,d0
    move.b d0,(Z_M_FRACTION+1).l
    swap d0
    move.b d0,(Z_M_STEP).l
    move.b d1,(Z_M_PAGE).l
    rts

; The same for a drum, which has no pitch.
drum_note:
    move.w d7,d1
    addi.w #VOLUME_PAGE,d1
    tst.b V_SAMPLE(a2)
    beq .strike
    cmp.w (rt_drum_owner).w,d3
    bne .done
    cmp.b V_VOL(a2),d7
    beq .done
    move.b d7,V_VOL(a2)
    jsr take_z80
    move.b d1,(Z_B_PAGE).l
    move.b #1,(Z_B_TUNE).l
    move.w #0,(Z80_BUSREQ).l
.done:
    rts
.strike:
    move.b #3,V_SAMPLE(a2)
    lea (rt_drum_owner).w,a0
    tst.b d7
    beq unheard
    move.w d3,(a0)
    move.b d7,V_VOL(a2)
    lea I_NOTE(a3),a1
    lea (Z_B_BANK).l,a0
    jsr take_z80
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b (a1)+,(a0)+
    move.b d1,(Z_B_PAGE).l
    move.b #0,(Z_B_RELEASE).l
    move.b #1,(Z_B_STRIKE).l
    move.w #0,(Z80_BUSREQ).l
    rts

; A note that the game has turned down to nothing leaves the Z80 alone: it would take
; the sample or drum from a voice that is heard. The voice is as one whose place another
; took, and has its recording again from its next note. a0 = the owner of the kind.
unheard:
    clr.b V_VOL(a2)
    cmp.w (a0),d3
    bne .done
    move.w #-1,(a0)                     ; what it let go is not to come back
.done:
    rts

; Notes pitch d6 and volume d7 of voice a2, and gives d0 = the step of instrument a3
; in bytes, 16.16, and d1 = the page of the volume.
sample_step:
    move.w d6,V_PITCH(a2)
    move.b d7,V_VOL(a2)
    move.w d6,d0
    add.w I_OFFSET(a3),d0
    bpl .not_below
    moveq #0,d0
.not_below:
    cmpi.w #STEP_END,d0
    bcs .in_range
    move.w #STEP_END-1,d0
.in_range:
    ; Octave, and position in it: no division, as in `write_pitch`.
    moveq #23,d1                        ; 22 less the octave
.octave:
    subq.w #1,d1
    subi.w #192,d0
    bcc .octave
    addi.w #192,d0
    add.w d0,d0
    lea step_table,a1
    move.w (a1,d0.w),d0
    mulu.w I_FINE(a3),d0
    lsr.l d1,d0
    move.w d7,d1
    addi.w #VOLUME_PAGE,d1
    rts

; Lets go of the sample or drum of voice a2, d3, if it has one.
sample_release:
    lea (rt_sample_owner).w,a0
    lea (Z_M_RELEASE).l,a1
    cmpi.b #2,V_SAMPLE(a2)
    beq .has_one
    bcs .done
    lea (rt_drum_owner).w,a0
    lea (Z_B_RELEASE).l,a1
.has_one:
    clr.b V_SAMPLE(a2)
    cmp.w (a0),d3
    bne .done
    jsr take_z80
    move.b #1,(a1)
    move.w #0,(Z80_BUSREQ).l
.done:
    rts

; Ends both at once.
sample_off:
    jsr take_z80
    move.b #VOLUME_PAGE,(Z_M_PAGE).l
    move.b #1,(Z_M_TUNE).l
    move.b #VOLUME_PAGE,(Z_B_PAGE).l
    move.b #1,(Z_B_TUNE).l
    move.w #0,(Z80_BUSREQ).l
    rts

; Where the memory of the Z80 is in the ROM: filled in when all else is there.
z80_memory:
    dc.l 0

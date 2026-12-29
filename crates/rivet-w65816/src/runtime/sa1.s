; A cartridge with an SA-1 (cartridge.rs). That runs the program and the routines it calls;
; the console's processor does what touches the console, as the SA-1 reaches none of that.
;
; Both see WORK and FAR, the RAM of the cartridge, and PAGE, the first 256 bytes of the
; SA-1's internal RAM, which is the direct page of both. So a routine works on either.
;
; The console's processor waits for a job. The SA-1 asks for one with `ask` and waits until
; it is done, so the two never work on the same thing. Only the interrupts of the
; console go on meanwhile, and they keep away from the program:
; - Their direct page is at 0, in the console's own RAM. Their scratch words are there, and
;   PADS, which only they and `present` use.
; - They send the canvas, so its variables change in jobs (`ask_canvas_left`,
;   `ask_show_canvas`) or while CANVAS_FREE is 0 and `present` is over.
;
; Registers: fullsnes, "SNES Cart SA-1 I/O Map"; jgenesis
; snes-coprocessors/src/sa1/registers.rs.
JOB = $003100           ; the routine to do, in the runtime's bank, or 0
JOB_RESULT = $003102    ; what it had in A
SA1_STACK = $07FF       ; down to $0104, behind these
WAIT_RAM = $7E2000      ; where `wait_for_job` runs

; Before the console's RAM is used, with the SA-1 at rest: A is 8 bits wide, data bank 0.
sa1_setup:
    .a8
    lda #$20
    sta $2200           ; the SA-1 stays in reset
    stz $2201           ; it does not interrupt: `wait_for_job` looks
    ldx #(sa1_entry | $8000) & $FFFF
    stx $2203           ; where it begins, in bank 0
    stz $2220           ; the four MB of ROM in a row from $C0 on
    lda #$01
    sta $2221
    lda #$02
    sta $2222
    lda #$03
    sta $2223
    lda #$80
    sta $2226           ; the console may write to the cartridge's RAM
    lda #$FF
    sta $2229           ; and to all of the internal one
    ldx #$07FE
@internal:
    stz $3000,x
    stz $3001,x
    dex
    dex
    bpl @internal
    ; The 128 KiB of the cartridge, from work RAM, which has just been cleared.
    stz $2181
    stz $2182
    stz $2183
    ldx #$8080          ; from $2180 to one byte after the other
    stx $4300
    ldx #$0000
    stx $4302
    lda #^WORK
    sta $4304
    stz $4305
    stz $4306           ; 65536 bytes
    lda #$01
    sta $420B
    lda #^FAR
    sta $4304
    lda #$01
    sta $420B
    rts
    .a16

; Lets the SA-1 begin, and does what it asks for from then on.
sa1_start:
    ldx #wait_for_job_end-wait_for_job-2 ; an even number of bytes
@copy:
    lda.l wait_for_job,x
    sta.l WAIT_RAM,x
    dex
    dex
    bpl @copy
    sep #$20
    .a8
    lda #$00
    sta.l $002200       ; out of reset
    jml.l WAIT_RAM

; This runs in the console's RAM: the SA-1 would have to wait whenever both want the ROM.
wait_for_job:
    lda.l $002300       ; bit 7: the SA-1 calls
    bpl wait_for_job
    jml.l do_job
wait_for_job_end:

do_job:
    lda #$80
    sta.l $002202       ; the call is taken
    rep #$20
    .a16
    phk
    pea #(@done-1) & $FFFF
    phk
    lda.l JOB
    dec
    pha
    rtl                 ; into the job, whose RTL leads here
@done:
    sta.l JOB_RESULT
    lda #0
    sta.l JOB
    sep #$20
    .a8
    jml.l WAIT_RAM
    .a16

; The SA-1 begins here, in emulation mode.
sa1_main:
    sei
    clc
    xce
    rep #$30
    ldx #SA1_STACK
    txs
    lda #$0000          ; it sees its internal RAM there, too
    tcd
    sep #$20
    .a8
    lda #$FF
    sta.l $00222A       ; it may write to all of its internal RAM
    lda #$80
    sta.l $002227       ; and to the cartridge's
    lda #$00
    sta.l $00220A       ; no interrupts
    sta.l $002250
    lda #^WORK
    pha
    plb
    rep #$30
    .a16
    jml.l entry_point

; On the SA-1: has the other processor do the routine at A in the runtime's bank, which
; ends with RTL, and gives what that had in A.
ask:
    sta.l JOB
    jsr.w call_console
@wait:
    lda.l JOB
    bne @wait
    lda.l JOB_RESULT
    rts

call_console:
    sep #$20
    .a8
    lda #$80
    sta.l $002209
    rep #$20
    .a16
    rts

ask_stage:
    lda #rt_stage & $FFFF
    jsr.w ask
    rtl
ask_effect:
    lda #rt_effect & $FFFF
    jsr.w ask
    rtl
ask_song:
    lda #rt_song & $FFFF
    jsr.w ask
    rtl
ask_volume:
    lda #rt_volume & $FFFF
    jsr.w ask
    rtl
ask_show_canvas:
    lda #rt_show_canvas & $FFFF
    jsr.w ask
    rtl
ask_canvas_left:
    lda #rt_canvas_left & $FFFF
    jsr.w ask
    rtl

; Either processor went astray. The SA-1 cannot show that, so it has the other one do so;
; on that one this does nothing.
sa1_crashed:
    rep #$30
    lda #crash_entry & $FFFF
    sta.l JOB
    jmp call_console

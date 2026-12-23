; (player) -> d0
hal_pad:
    move.w (rt_args).w,d0
    andi.w #1,d0
    add.w d0,d0
    lea (rt_pads).w,a0
    move.w (a0,d0.w),d0
    rts

; Three-button pads (jgenesis genesis-core/src/input.rs): with TH high the
; port reads C B right left down up, with TH low start A 0 0 down up; a held
; button reads 0.
read_pads:
    lea (IO_DATA1).l,a0
    jsr read_pad
    move.w d0,(rt_pads).w
    lea (IO_DATA2).l,a0
    jsr read_pad
    move.w d0,(rt_pads+2).w
    rts

read_pad:
    move.b #$40,(a0)
    nop
    nop
    move.b (a0),d0
    move.b #$00,(a0)
    nop
    nop
    move.b (a0),d1
    move.b #$40,(a0)
    not.b d0
    not.b d1
    move.w d0,d2
    andi.w #$000F,d2                    ; directions
    andi.w #$0030,d0
    add.w d0,d0                         ; B = 32, C = 64
    or.w d2,d0
    move.w d1,d2
    andi.w #$0010,d2                    ; A = 16
    or.w d2,d0
    andi.w #$0020,d1
    lsl.w #2,d1                         ; start = 128
    or.w d1,d0
    rts

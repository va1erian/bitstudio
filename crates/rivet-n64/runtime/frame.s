; The picture: two buffers of 320x240 with 16 bits for each pixel. One is shown while the
; drawing chip fills the other with what the game did in the frame before.

VI = $A4400000          ; what the registers of the picture on the television are counted from
VI_MODE = 0
VI_FROM = 4
VI_LINE = 16            ; the line that is shown now
SCREEN_BYTES = 320*240*2

section bss
back:   ds 4            ; the buffer that is drawn into
shown:  ds 4            ; which of `blanks` the picture has been there since
section text

; The registers of the picture from the second on: 60 pictures a second without halves, the
; signals of NTSC, and each pixel as wide and each line as high as two. The one for the
; current line only forgets an interrupt.
video:
    dw      SCREEN_1, 320, 2, 0, $03E52239, $0000020D, $00000C15
    dw      $0C150C15, $006C02EC, $002501FF, $000E0204, $00000200, $00000400
video_end:
VIDEO_MODE = $3202      ; 16 bits for each pixel, smoothed to the width of the television

start_video:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    li      t0, VI+VI_FROM
    la      t1, video
    la      t2, video_end
.register:
    lw      t3, 0(t1)
    sw      t3, 0(t0)
    addiu   t1, t1, 4
    addiu   t0, t0, 4
    bne     t1, t2, .register
    li      t0, VI
    li      t1, VIDEO_MODE
    sw      t1, VI_MODE(t0)
    li      t1, SCREEN_2
    sw      t1, back
    jal     start_orders
    jal     draw_frame
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

; HalOp::EndFrame: shows what is drawn, reads the pads, and returns how many frames of
; the television have passed.
hal_end_frame:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     order_mixed
    jal     ask_pads
    jal     show_frame
    sw      v0, 4(sp)
    li      t1, SCREEN_1+SCREEN_2
    lw      t2, back
    subu    t2, t1, t2
    sw      t2, back
    jal     draw_frame
    jal     read_pads
    lw      v0, 4(sp)
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

; Waits until the frame has lasted for BLANKS vertical blanks, and shows what is drawn.
; Returns how many blanks there were.
show_frame:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     wait_drawn
    ; One that has passed already is too late to change the buffers.
    lw      a1, blanks
.wait:
    la      a0, blanks
    jal     wait_change
    move    a1, v0
    lw      t3, shown
    subu    t1, v0, t3
    sltiu   t4, t1, BLANKS
    bnez    t4, .wait
    sw      v0, shown
    move    v0, t1
    li      t0, VI
    lw      t3, back
    sw      t3, VI_FROM(t0)
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

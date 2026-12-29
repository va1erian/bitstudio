; The picture: two buffers of 320x240 with 16 bits for each pixel. One is shown while the
; drawing chip fills the other with what the game did in the frame before.

VI = $A4400000          ; what the registers of the picture on the television are counted from
VI_MODE = 0
VI_FROM = 4
VI_LINE = 16            ; the line that is shown now
SCREEN_BYTES = 320*240*2

section bss
back:   ds 4            ; the buffer that is drawn into
shown:  ds 4            ; which of `blanks` the picture has been there since,
lasted: ds 4            ; and how many of them the one before it was there
ready:  ds 4            ; the buffer that a blank is to show, or 0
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

; Has what is drawn shown at the first blank from now on at which the frame has lasted for
; BLANKS of them. Returns how many there were.
show_frame:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     wait_drawn
    lw      a1, back
    sw      a1, ready
    la      a0, ready
    jal     wait_change
    lw      v0, lasted
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

; Does so. Only called at a blank, and first of all: the register may only be written before
; the picture begins (libdragon, `include/vi.h`), and the sounds can take longer than that.
; a0 is the number of the blank. Changes t0 to t2.
show_ready:
    lw      t1, ready
    beqz    t1, .none
    lw      t2, shown
    subu    t2, a0, t2
    sltiu   t0, t2, BLANKS
    bnez    t0, .none
    li      t0, VI
    sw      t1, VI_FROM(t0)
    sw      zero, ready
    sw      a0, shown
    sw      t2, lasted
.none:
    jr      ra

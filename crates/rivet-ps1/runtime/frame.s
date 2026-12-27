; The picture: two buffers of 320x240, one above the other. One is shown while the chip
; draws into the other. What it draws is what the game did in the frame before.

BUFFER = 240            ; the lines of a buffer, and so where the second begins
FRAME_LINES = 263       ; of a frame of the television, seen or not

section bss
back:   ds 4            ; the first line of the buffer that is drawn into
section text

; Waits until everything is drawn. Changes v0 and v1, sets t0 to IO.
wait_gpu:
    li      t0, IO
    lui     v1, RUNNING
.list:
    lw      v0, DRAW_RUN(t0)
    and     v0, v0, v1
    bnez    v0, .list
    lui     v1, $0400               ; bit 26: ready for a command
.wait:
    lw      v0, GP1(t0)
    and     v0, v0, v1
    beqz    v0, .wait
    jr      ra

start_video:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t0, IO
    li      t1, $08000800           ; channels 2 and 6
    sw      t1, DMA_ON(t0)
    sw      zero, GP1(t0)           ; all off
    li      t1, $08000001           ; 320x240 for NTSC with 15 bits a pixel
    sw      t1, GP1(t0)
    li      t1, $06C60260           ; the part of a line that is seen, in video cycles
    sw      t1, GP1(t0)
    li      t1, $07040010           ; the lines that are seen: $10 to $100
    sw      t1, GP1(t0)
    jal     wait_gpu
    li      t1, $02000000           ; both buffers black
    sw      t1, GP0(t0)
    sw      zero, GP0(t0)
    li      t1, 2*BUFFER<<16|320
    sw      t1, GP0(t0)
    la      a0, uploads
    la      a1, uploads_end
    jal     wait_gpu
.upload:
    lw      t1, 0(a0)
    sw      t1, GP0(t0)
    addiu   a0, a0, 4
    bne     a0, a1, .upload
    li      t1, $04000002           ; lists go to the chip from now on
    sw      t1, GP1(t0)
    li      t1, $0100               ; timer 1 counts lines
    sw      t1, LINES_MODE(t0)
    la      a0, lists
    jal     begin_list
    jal     next_frame
    li      t1, $03000000           ; the picture on
    sw      t1, GP1(t0)
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; HalOp::EndFrame: shows what is drawn, reads the pads, and returns how many frames of
; the television have passed.
hal_end_frame:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     next_frame
    sw      v0, 4(sp)
    jal     read_pads
    lw      v0, 4(sp)
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

; Waits until the frame has lasted for BLANKS vertical blanks, changes the buffers and
; has the list drawn. Returns how many blanks there were. Sets t0 to IO.
next_frame:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     wait_gpu
.blank:
    ; One that has passed already is too late to change the buffers.
    li      t1, -2                  ; writing a 0 forgets an interrupt
    sw      t1, I_STAT(t0)
.wait:
    lw      t1, I_STAT(t0)
    andi    t1, t1, 1
    beqz    t1, .wait
    ; The lines to whole frames, to the nearest: 131 is half of one. The timer has enough
    ; for 249 of them.
    lw      t2, LINES(t0)
    andi    t2, t2, $FFFF
    addiu   t2, t2, 131
    li      t1, FRAME_LINES
    divu    t2, t1
    mflo    v0
    sltiu   at, v0, BLANKS
    bnez    at, .blank
    sw      zero, LINES(t0)
    sw      v0, 4(sp)

    lw      t3, back
    sll     t1, t3, 10
    lui     t4, $0500               ; shows the buffer from this line on
    or      t1, t1, t4
    sw      t1, GP1(t0)
    li      t1, BUFFER
    subu    t3, t1, t3
    sw      t3, back

    ; The other one is where things are drawn from now on: the mode, the first and the last
    ; pixel, and what all places are counted from.
    li      t1, DRAWING
    sw      t1, GP0(t0)
    sll     t1, t3, 10
    lui     t4, $E300
    or      t1, t1, t4
    sw      t1, GP0(t0)
    addiu   t1, t3, BUFFER-1
    sll     t1, t1, 10
    li      t4, $E4000000|319
    or      t1, t1, t4
    sw      t1, GP0(t0)
    sll     t1, t3, 11
    lui     t4, $E500
    or      t1, t1, t4
    sw      t1, GP0(t0)
    lw      t1, clear
    lui     t4, $0200               ; the backdrop everywhere
    or      t1, t1, t4
    sw      t1, GP0(t0)
    sll     t1, t3, 16
    sw      t1, GP0(t0)
    li      t1, BUFFER<<16|320
    sw      t1, GP0(t0)
    jal     turn_lists
    lw      v0, 4(sp)
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

; The picture: two buffers of 320x240, one above the other. One is shown while the chip
; draws into the other. What it draws is what the game did in the frame before.

BUFFER = 240            ; the lines of a buffer, and so where the second begins

section bss
back:   ds 4            ; the first line of the buffer that is drawn into
shown:  ds 4            ; which of `blanks` the picture has been there since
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

; Sets the chip up and gives it the textures. No variable is known here yet.
load_pictures:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t0, IO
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
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

start_video:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t0, IO
    li      t1, $04000002           ; lists go to the chip from now on
    sw      t1, GP1(t0)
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

; Waits until the frame has lasted for BLANKS vertical blanks, and shows what is drawn.
; Returns how many blanks there were. Sets t0 to IO.
show_frame:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    jal     wait_gpu
    ; One that has passed already is too late to change the buffers.
    lw      t1, blanks
    lw      t3, shown
.wait:
    lw      t2, blanks
    subu    v0, t2, t3
    beq     t1, t2, .wait
    sltiu   t4, v0, BLANKS
    bnez    t4, .wait
    sw      t2, shown
    lw      t3, back
    sll     t1, t3, 10
    lui     t4, $0500               ; shows the buffer from this line on
    or      t1, t1, t4
    sw      t1, GP1(t0)
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Shows what is drawn, and has the list drawn into the other buffer. Returns how many blanks
; there were. Sets t0 to IO.
next_frame:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     show_frame
    sw      v0, 4(sp)
    lw      t3, back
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

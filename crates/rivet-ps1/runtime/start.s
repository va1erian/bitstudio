; Where the program begins. docs/ps1-hardware.md has the sources of what is known here
; about the console.

IO = $1F800000          ; what the registers below are counted from
SIO_DATA = $1040
SIO_STAT = $1044
SIO_MODE = $1048
SIO_CTRL = $104A
SIO_BAUD = $104E
I_STAT = $1070
I_MASK = $1074
LINES = $1110           ; timer 1, which counts lines
LINES_MODE = $1114
DMA_ON = $10F0
DRAW_FROM = $10A0       ; channel 2, to the drawing chip
DRAW_COUNT = $10A4
DRAW_RUN = $10A8
TABLE_FROM = $10E0      ; channel 6, which makes empty tables
TABLE_COUNT = $10E4
TABLE_RUN = $10E8
RUNNING = $0100         ; the upper half of a channel's state
GP0 = $1810
GP1 = $1814             ; read, it is GPUSTAT

start:
    li      t0, IO
    sw      zero, I_MASK(t0)        ; nothing here is for interrupts
    li      sp, STACK
    la      gp, __gp
    la      a0, __bss
    la      a1, __end
    beq     a0, a1, .cleared
.clear:
    sw      zero, 0(a0)
    addiu   a0, a0, 4
    bne     a0, a1, .clear
.cleared:
    jal     start_meshes
    jal     start_video
    jal     start_pads
    jal     game_entry
.end:
    j       .end                    ; a game never returns

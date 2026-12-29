; Where the program begins, once the start code of the cartridge has put it into the memory,
; made the rest of that zero and emptied the caches. docs/n64-hardware.md has the sources of
; what is known here about the console.

UNCACHED = $2000        ; in the upper half of an address, it leaves the caches out
FLOATS = $34000400      ; the unit for floats is on with 32 registers, and the chips may interrupt
READY = 1               ; added to that, they do
FLUSH = $01000000       ; numbers too small to be normal are 0 to the unit for floats

start:
    li      t0, FLOATS
    mtc0    t0, 12
    nop
    nop
    nop
    li      t0, FLUSH
    ctc1    t0, 31
    li      sp, STACK
    la      gp, __gp
    jal     start_video
    jal     start_pads
    jal     start_saves
    jal     start_sound
    jal     start_blanks
    jal     start_stages
    jal     game_entry
.end:
    j       .end                    ; a game never returns

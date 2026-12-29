; HalOp::Log: prints a0 as a decimal number on a line. It goes to an IS-Viewer, a device for
; developers in the place of the cartridge, which emulators show. Without one, nothing comes.
;
; The bus of the cartridge takes words only, and one at a time.

VIEWER = $B3FF0000
KNOWN = $52697665       ; any number, to see whether there is memory in its place
LENGTH = $14            ; writing there has so many characters printed
TEXT = $20
PI_STATE = $A4600010
AT_WORK = 3
LINE = 12               ; the characters of the longest: a sign, 10 digits and its end

hal_log:
    li      t0, VIEWER
    li      t5, PI_STATE
    li      t1, KNOWN
    sw      t1, 0(t0)
.answer:
    lw      t2, 0(t5)
    andi    t2, t2, AT_WORK
    bnez    t2, .answer
    lw      t2, 0(t0)
    bne     t1, t2, .none
    addiu   sp, sp, -16
    ; From the last character to the first, up to the end of its room.
    addiu   t1, sp, LINE-1
    li      t2, 10
    sb      t2, 0(t1)
    move    t3, a0
    bgez    a0, .digit
    subu    t3, zero, a0            ; as an unsigned number, this is right for all
.digit:
    divu    t3, t2
    mfhi    t4
    mflo    t3
    addiu   t4, t4, 48
    addiu   t1, t1, -1
    sb      t4, 0(t1)
    bnez    t3, .digit
    bgez    a0, .positive
    li      t4, 45                  ; -
    addiu   t1, t1, -1
    sb      t4, 0(t1)
.positive:
    addiu   t2, sp, LINE
    subu    t6, t2, t1              ; the length
    ; Then in words from the first on, the last of which can have more than the line.
    li      t2, 0
.word:
    li      t3, 4
    li      t4, 0
.byte:
    lbu     t7, 0(t1)
    sll     t4, t4, 8
    or      t4, t4, t7
    addiu   t1, t1, 1
    addiu   t3, t3, -1
    bnez    t3, .byte
    addu    t7, t0, t2
    sw      t4, TEXT(t7)
.written:
    lw      t3, 0(t5)
    andi    t3, t3, AT_WORK
    bnez    t3, .written
    addiu   t2, t2, 4
    sltu    t3, t2, t6
    bnez    t3, .word
    sw      t6, LENGTH(t0)
.printed:
    lw      t3, 0(t5)
    andi    t3, t3, AT_WORK
    bnez    t3, .printed
    addiu   sp, sp, 16
.none:
    jr      ra

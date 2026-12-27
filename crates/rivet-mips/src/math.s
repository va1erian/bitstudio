; t8 = (t8 << 16) / t9 as fixed-point numbers: towards zero, the low 32 bits, and 0
; if t9 is 0. Changes at, v0, v1 and t9, and nothing else, so that it can be called
; in the middle of an expression.
__fix_div:
    beqz    t9, .none
    xor     v0, t8, t9              ; bit 31 is the sign of the result
    bgez    t8, .dividend
    subu    t8, zero, t8
.dividend:
    bgez    t9, .divisor
    subu    t9, zero, t9
.divisor:
    divu    t8, t9                  ; the whole part, and what is left of it
    mfhi    v1
    mflo    t8
    srl     at, v1, 16
    bnez    at, .bits
    sll     v1, v1, 16              ; mostly there is room for 16 more bits
    divu    v1, t9
    sll     t8, t8, 16
    mflo    at
    addu    t8, t8, at
    j       .sign
.bits:
    srl     v0, v0, 31              ; else bit by bit, counted in the bits below the sign
    sll     v0, v0, 31
    ori     v0, v0, 16
.bit:
    sll     v1, v1, 1               ; this fits: v1 < t9 <= $80000000
    sll     t8, t8, 1
    sltu    at, v1, t9
    bnez    at, .next
    subu    v1, v1, t9
    addiu   t8, t8, 1
.next:
    addiu   v0, v0, -1
    andi    at, v0, 31
    bnez    at, .bit
.sign:
    bgez    v0, .done
    subu    t8, zero, t8
.done:
    jr      ra
.none:
    move    t8, zero
    jr      ra

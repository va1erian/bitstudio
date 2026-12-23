; 32-bit arithmetic. Operands in d0 and d1, result in d0. These may change
; d0-d2 and a0/a1; other registers are kept.

; The low 32 bits of the product, from three 16x16 multiplications.
__mul32:
    move.l d0,d2
    swap d2
    mulu.w d1,d2                        ; a.hi * b.lo
    movea.l d2,a0
    move.l d1,d2
    swap d2
    mulu.w d0,d2                        ; b.hi * a.lo
    add.l a0,d2
    swap d2
    clr.w d2
    mulu.w d1,d0                        ; a.lo * b.lo
    add.l d2,d0
    rts

; d0 * d1.w with d1.w signed or unsigned: two multiplications.
__mul32s16:
    tst.w d1
    bpl __mul32u16
    neg.l d0                            ; (-a) * (-b)
    neg.w d1
__mul32u16:
    move.l d0,d2
    swap d2
    mulu.w d1,d2
    mulu.w d1,d0
    swap d2
    clr.w d2
    add.l d2,d0
    rts

; (a * b) >> 16 over 64 bits:
; a.hi*b.hi << 16 + a.hi*b.lo + a.lo*b.hi + (a.lo*b.lo >> 16), high halves
; signed. A signed half is corrected after an unsigned multiplication.
__fixmul:
    movem.l d3-d4,-(sp)
    move.w d0,d2
    mulu.w d1,d2
    clr.w d2
    swap d2
    move.l d0,d3
    swap d3
    mulu.w d1,d3                        ; a.hi * b.lo
    add.l d3,d2
    tst.l d0
    bpl .a_positive
    move.w d1,d3
    swap d3
    clr.w d3
    sub.l d3,d2
.a_positive:
    move.l d1,d3
    swap d3
    move.w d3,d4
    mulu.w d0,d3                        ; a.lo * b.hi
    add.l d3,d2
    tst.l d1
    bpl .b_positive
    move.w d0,d3
    swap d3
    clr.w d3
    sub.l d3,d2
.b_positive:
    swap d0
    mulu.w d4,d0                        ; only its low half matters
    swap d0
    clr.w d0
    add.l d2,d0
    movem.l (sp)+,d3-d4
    rts

; FixMul when 0 < d1 < $10000.
__fixmul_frac:
    move.w d0,d2
    mulu.w d1,d2
    clr.w d2
    swap d2
    swap d0
    tst.w d0
    bmi .negative
    mulu.w d1,d0
    add.l d2,d0
    rts
.negative:
    mulu.w d1,d0
    swap d1
    sub.l d1,d0
    add.l d2,d0
    rts

; Restoring division: shifts d3+1 bits of d0 into the remainder d2, leaving
; the quotient bits in d0. Divisor in d1, above d2.
shift_divide:
    add.l d0,d0
    addx.l d2,d2
    bcs .fits
    cmp.l d1,d2
    bcs .next
.fits:
    sub.l d1,d2
    addq.l #1,d0
.next:
    dbra d3,shift_divide
    rts

; Unsigned d0 / d1 (d1 not 0): quotient in d0, remainder in d1.
udivmod:
    cmpi.l #$10000,d1
    bcc .long
    moveq #0,d2
    swap d0
    move.w d0,d2
    divu.w d1,d2                        ; high word of the quotient
    move.w d2,d0
    swap d0                             ; d0 = q.hi : n.lo
    move.w d0,d2
    divu.w d1,d2
    move.w d2,d0
    clr.w d2
    swap d2
    move.l d2,d1
    rts
.long:
    move.l d3,-(sp)
    moveq #0,d2
    swap d0
    move.w d0,d2                        ; the top half is below the divisor
    clr.w d0
    moveq #15,d3
    jsr shift_divide
    move.l d2,d1
    move.l (sp)+,d3
    rts

__divs32:
    tst.l d1
    beq divide_zero
    move.l d0,d2
    eor.l d1,d2
    movea.l d2,a0                       ; sign of the quotient
    tst.l d0
    bpl .n
    neg.l d0
.n:
    tst.l d1
    bpl .d
    neg.l d1
.d:
    jsr udivmod
    move.l a0,d1
    bpl .positive
    neg.l d0
.positive:
    rts

__rems32:
    tst.l d1
    beq divide_zero
    movea.l d0,a0                       ; the remainder has the dividend's sign
    tst.l d0
    bpl .n
    neg.l d0
.n:
    tst.l d1
    bpl .d
    neg.l d1
.d:
    jsr udivmod
    move.l d1,d0
    move.l a0,d1
    bpl .positive
    neg.l d0
.positive:
    rts

divide_zero:
    moveq #0,d0
    rts

; (a << 16) / b, truncating, wrapped to 32 bits.
__fixdiv:
    tst.l d1
    beq divide_zero
    move.l d0,d2
    eor.l d1,d2
    movea.l d2,a0
    tst.l d0
    bpl .n
    neg.l d0
.n:
    tst.l d1
    bpl .d
    neg.l d1
.d:
    cmpi.l #$10000,d1
    bcc .long
    ; Three 16-bit digits: the high, the low and a zero.
    moveq #0,d2
    swap d0
    move.w d0,d2
    divu.w d1,d2                        ; bits 32-47 fall off
    swap d0
    move.w d0,d2
    divu.w d1,d2
    move.w d2,d0
    swap d0                             ; quotient bits 16-31
    clr.w d2
    divu.w d1,d2
    move.w d2,d0
    bra .sign
.long:
    move.l d3,-(sp)
    moveq #0,d2
    swap d0
    move.w d0,d2
    clr.w d0                            ; the remaining 32 bits of a << 16
    moveq #31,d3
    jsr shift_divide
    move.l (sp)+,d3
.sign:
    move.l a0,d1
    bpl .positive
    neg.l d0
.positive:
    rts

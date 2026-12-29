; What math.s leaves out on the SA-1, which has an arithmetic unit of its own (fullsnes,
; "SNES Cart SA-1 Arithmetic Maths"; jgenesis `perform_arithmetic_op` in
; snes-coprocessors/src/sa1/registers.rs). It multiplies two signed words, or divides a
; signed one by one without a sign, in 5 cycles from the high byte of the second on. The
; four cycles of a long load before it reads, and a NOP, are 6.
ARITHMETIC = $002250    ; 0 to multiply, as it always is but in `divide`, 1 to divide
OPERAND_A = $002251     ; stays there after a multiplication
OPERAND_B = $002253
RESULT = $002306        ; the product; or the quotient, and then the remainder

; A * X, low 16 bits.
rt_mul16:
    sta.l OPERAND_A
    txa
    sta.l OPERAND_B
    nop
    lda.l RESULT
    rtl

; A / X and A % X: quotient in A, remainder in X; 0 and 0 when X is 0. Y stays.
div16:
    cpx #0
    bne @nonzero
    lda #0
    rts
@nonzero:
    cmp #$8000
    bcc divide
    ; Without its lowest bit it has no sign; then that comes down as in a long division.
    stx.b MS+2
    pha
    lsr
    jsr.w divide
    asl
    sta.b MS
    pla
    lsr
    txa
    rol
    bcs @fits
    cmp.b MS+2
    bcc @rest
@fits:
    sbc.b MS+2
    inc.b MS
@rest:
    tax
    lda.b MS
    rts

; The same for A below $8000 and X above 0.
divide:
    pha
    lda #1              ; the byte above goes to OPERAND_A, which is written next
    sta.l ARITHMETIC
    pla
    sta.l OPERAND_A
    txa
    sta.l OPERAND_B
    nop
    lda.l RESULT+2
    tax
    lda.l RESULT
    pha
    lda #0
    sta.l ARITHMETIC
    pla
    rts

; MR = the whole 32-bit product of the words MA and MB, unsigned. A sign that is none
; made the product too small by the other factor, 16 bits up.
rt_mul_uu:
    jsr.w wide
    rtl

; The same with MA signed.
rt_mul_su:
    jsr.w signed_a
    rtl

; The same with both signed.
rt_mul_ss:
    jsr.w signed
    rtl

wide:
    jsr.w signed_a
    lda.b MA
    bpl @done
    lda.b MR+2
    clc
    adc.b MB
    sta.b MR+2
@done:
    rts

signed_a:
    jsr.w signed
    lda.b MB
    bpl @done
    lda.b MR+2
    clc
    adc.b MA
    sta.b MR+2
@done:
    rts

signed:
    lda.b MA
    sta.l OPERAND_A
    lda.b MB
    sta.l OPERAND_B
    nop
    lda.l RESULT
    sta.b MR
    lda.l RESULT+2
    sta.b MR+2
    rts

; MR = the low 32 bits of MA * MB.
rt_mul32:
    jsr.w wide          ; which leaves the low word of MA in the unit
    lda.b MB+2
    beq @no_high_b
    sta.l OPERAND_B
    clc
    lda.l RESULT
    adc.b MR+2
    sta.b MR+2
@no_high_b:
    lda.b MA+2
    beq @done
    sta.l OPERAND_A
    lda.b MB
    sta.l OPERAND_B
    clc
    lda.l RESULT
    adc.b MR+2
    sta.b MR+2
@done:
    rtl

; MR = bits 16-47 of the signed product MA * MB, rounding down. Four products of words
; add up to that; only the lowest one has bits below it, which nothing is added to.
rt_fixmul:
    jsr.w wide
    lda.b MR+2
    sta.b MR
    stz.b MR+2
    lda.b MB+2
    beq @no_high_b
    sta.l OPERAND_B
    clc
    lda.l RESULT
    adc.b MR
    sta.b MR
    lda.l RESULT+2
    adc.b MR+2
    bit.b MA            ; the low words have no sign
    bpl @add_b
    clc
    adc.b MB+2
@add_b:
    sta.b MR+2
@no_high_b:
    lda.b MA+2
    beq @done
    sta.l OPERAND_A
    lda.b MB
    sta.l OPERAND_B
    clc
    lda.l RESULT
    adc.b MR
    sta.b MR
    lda.l RESULT+2
    adc.b MR+2
    bit.b MB
    bpl @add_a
    clc
    adc.b MA+2
@add_a:
    sta.b MR+2
    lda.b MB+2
    beq @done
    sta.l OPERAND_B
    clc
    lda.l RESULT
    adc.b MR+2
    sta.b MR+2
@done:
    rtl

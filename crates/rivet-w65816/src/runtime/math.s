; Multiplication and division. The data bank is $7E here, so the hardware
; registers ($4202-$4217, fullsnes "SNES Maths Multiply/Divide") are long.
; Multiplication takes 8 CPU cycles and division 16 (snes-core memory.rs). What is
; left out with an SA-1 is in sa1_math.s.
MA = $10                ; 32-bit operands and result
MB = $14
MR = $18
MS = $1C                ; scratch
MP = $20                ; 64-bit product; dividend for division
MREM = $26
MSA = $2C               ; signs
MSB = $2E

; if no sa1
; A * X, low 16 bits.
rt_mul16:
    sta.b MS
    stx.b MS+2
    sep #$20
    .a8
    lda.b MS
    sta.l $004202
    lda.b MS+2
    sta.l $004203
    nop
    nop
    nop
    rep #$20
    .a16
    lda.l $004216
    sta.b MP
    sep #$20
    .a8
    lda.b MS+3          ; low * high' only reaches the upper byte
    beq @low_b
    sta.l $004203
    nop
    nop
    nop
    lda.l $004216
    clc
    adc.b MP+1
    sta.b MP+1
@low_b:
    lda.b MS+1
    beq @done
    sta.l $004202
    lda.b MS+2
    sta.l $004203
    nop
    nop
    nop
    lda.l $004216
    clc
    adc.b MP+1
    sta.b MP+1
@done:
    rep #$20
    .a16
    lda.b MP
    rtl

; A / X and A % X: quotient in A, remainder in X; 0 and 0 when X is 0.
div16:
    stx.b MS+2
    cpx #0
    bne @nonzero
    lda #0
    rts
@nonzero:
    cpx #256
    bcs @software
    sta.l $004204
    sep #$20
    .a8
    txa
    sta.l $004206
    nop
    nop
    nop
    nop
    nop
    nop
    nop
    rep #$20
    .a16
    lda.l $004216
    tax
    lda.l $004214
    rts
@software:
    sta.b MS            ; dividend, becoming the quotient
    lda #0
    ldy #16
@bit:
    asl.b MS
    rol a
    bcs @fits
    cmp.b MS+2
    bcc @next
@fits:
    sbc.b MS+2
    inc.b MS
@next:
    dey
    bne @bit
    tax
    lda.b MS
    rts
; end if

rt_udiv16:
    jsr.w div16
    rtl

rt_urem16:
    jsr.w div16
    txa
    rtl

; Divides the magnitudes of A and X, remembering both signs.
sdiv16:
    sta.b MSA
    stx.b MSB
    cpx #$8000
    bcc @divisor
    txa
    eor #$FFFF
    inc
    tax
@divisor:
    lda.b MSA
    bpl @go
    eor #$FFFF
    inc
@go:
    jmp div16

rt_sdiv16:
    jsr.w sdiv16
    tay
    lda.b MSA
    eor.b MSB
    bpl @positive
    tya
    eor #$FFFF
    inc
    rtl
@positive:
    tya
    rtl

rt_srem16:
    jsr.w sdiv16
    lda.b MSA
    bpl @positive
    txa
    eor #$FFFF
    inc
    rtl
@positive:
    txa
    rtl

; if no sa1
; MR = the whole 32-bit product of the words MA and MB, unsigned.
rt_mul_uu:
    jsr.w wide
    rtl

; The same with MA signed.
rt_mul_su:
    jsr.w wide
    lda.b MA
    bpl @done
    lda.b MR+2
    sec
    sbc.b MB
    sta.b MR+2
@done:
    rtl

; The same with both signed.
rt_mul_ss:
    jsr.w wide
    lda.b MB
    bpl @b_positive
    lda.b MR+2
    sec
    sbc.b MA
    sta.b MR+2
@b_positive:
    lda.b MA
    bpl @done
    lda.b MR+2
    sec
    sbc.b MB
    sta.b MR+2
@done:
    rtl

; Four hardware multiplications, fewer when a high byte is zero.
wide:
    stz.b MR+2
    sep #$20
    .a8
    lda.b MA
    sta.l $004202
    lda.b MB
    sta.l $004203
    nop
    nop
    rep #$20
    .a16
    lda.l $004216
    sta.b MR
    sep #$20
    .a8
    lda.b MB+1
    beq @low_b
    sta.l $004203
    nop
    nop
    rep #$20
    .a16
    lda.l $004216
    clc
    adc.b MR+1          ; bytes 1 and 2; byte 3 is still 0
    sta.b MR+1
    sep #$20
    .a8
@low_b:
    lda.b MA+1
    beq @done
    sta.l $004202
    lda.b MB
    sta.l $004203
    nop
    nop
    rep #$20
    .a16
    lda.l $004216
    clc
    adc.b MR+1
    sta.b MR+1
    sep #$20
    .a8
    lda.b MR+3
    adc #0
    sta.b MR+3
    lda.b MB+1
    beq @done
    sta.l $004203
    nop
    nop
    rep #$20
    .a16
    lda.l $004216
    clc
    adc.b MR+2
    sta.b MR+2
    rts
    .a8
@done:
    rep #$20
    .a16
    rts

; MR = the low 32 bits of MA * MB.
rt_mul32:
    lda.b MA+2
    ora.b MB+2
    bne @long
    jsr.w wide
    rtl
@long:
    jsr.w product32
    lda.b MP
    sta.b MR
    lda.b MP+2
    sta.b MR+2
    rtl

; MR = bits 16-47 of the signed product MA * MB, rounding down: the product of
; the magnitudes, which have more zero bytes, negated when the signs differ.
rt_fixmul:
    lda.b MA+2
    sta.b MSA
    eor.b MB+2
    sta.b MSB
    lda.b MSA
    bpl @a_positive
    jsr.w negate_a
@a_positive:
    lda.b MB+2
    bpl @b_positive
    jsr.w negate_b
@b_positive:
    lda.b MA+2
    ora.b MB+2
    cmp #256
    bcs @long
    jsr.w product_small
    bra @sign
@long:
    jsr.w product48
@sign:
    lda.b MSB
    bpl @done
    sec
    lda #0
    sbc.b MP
    lda #0
    sbc.b MP+2
    sta.b MP+2
    lda #0
    sbc.b MP+4
    sta.b MP+4
@done:
    lda.b MP+2
    sta.b MR
    lda.b MP+4
    sta.b MR+2
    rtl
; end if

; Negates the 32-bit value at MA.
negate_a:
    sec
    lda #0
    sbc.b MA
    sta.b MA
    lda #0
    sbc.b MA+2
    sta.b MA+2
    rts

negate_b:
    sec
    lda #0
    sbc.b MB
    sta.b MB
    lda #0
    sbc.b MB+2
    sta.b MB+2
    rts

; Replaces MA and MB by their magnitudes, remembering the signs, and loads the
; dividend as MA << 16.
magnitudes:
    lda.b MA+2
    sta.b MSA
    bpl @a
    jsr.w negate_a
@a:
    lda.b MB+2
    sta.b MSB
    bpl @b
    jsr.w negate_b
@b:
    stz.b MP
    lda.b MA
    sta.b MP+2
    lda.b MA+2
    sta.b MP+4
    stz.b MREM
    stz.b MREM+2
    rts

; Y bits of long division of MP (48 bits) by MB: the quotient replaces the
; dividend's low bits and the remainder is in MREM.
divide_bits:
    asl.b MP
    rol.b MP+2
    rol.b MP+4
    rol.b MREM
    rol.b MREM+2
    bcs @fits
    lda.b MREM+2
    cmp.b MB+2
    bcc @next
    bne @fits
    lda.b MREM
    cmp.b MB
    bcc @next
@fits:
    lda.b MREM
    sec
    sbc.b MB
    sta.b MREM
    lda.b MREM+2
    sbc.b MB+2
    sta.b MREM+2
    inc.b MP
@next:
    dey
    bne divide_bits
    rts

; MR = 0, returning to the routine's caller.
zero_result:
    stz.b MR
    stz.b MR+2
    rtl

rt_fixdiv:
    lda.b MB
    ora.b MB+2
    beq zero_result
    jsr.w magnitudes
    ldy #48
    jsr.w divide_bits
    bra quotient

rt_div32:
    lda.b MB
    ora.b MB+2
    beq zero_result
    jsr.w magnitudes
    jsr.w divide32
quotient:
    lda.b MP
    sta.b MR
    lda.b MP+2
    sta.b MR+2
    lda.b MSA
    eor.b MSB
    bpl @done
    sec
    lda #0
    sbc.b MR
    sta.b MR
    lda #0
    sbc.b MR+2
    sta.b MR+2
@done:
    rtl

rt_rem32:
    lda.b MB
    ora.b MB+2
    beq zero_result
    jsr.w magnitudes
    jsr.w divide32
    lda.b MREM
    sta.b MR
    lda.b MREM+2
    sta.b MR+2
    lda.b MSA
    bpl @done
    sec
    lda #0
    sbc.b MR
    sta.b MR
    lda #0
    sbc.b MR+2
    sta.b MR+2
@done:
    rtl

; 32 by 32 division of the magnitudes, short when both fit in 16 bits.
divide32:
    lda.b MA+2
    ora.b MB+2
    bne @long
    lda.b MA
    ldx.b MB
    jsr.w div16
    sta.b MP
    stz.b MP+2
    stx.b MREM
    rts
@long:
    ldy #32
    jmp divide_bits

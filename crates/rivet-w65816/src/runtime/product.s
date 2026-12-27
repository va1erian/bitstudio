; MP = MA * MB for factors below 1 << 24, which numbers in a game are most of the time.
; It takes about a quarter less time than `product48`: with the data bank at the registers and
; 8-bit index registers for the factors, A stays 16 bits wide. What stands between a
; multiplication and the reading of its result fills the 8 cycles that it takes (see
; math.s). Where no carry is looked at, the product so far is too small for one.
product_small:
    phb
    pea #$0000
    plb
    plb                 ; data bank 0, which has the direct page too
    sep #$10
    .i8
    stz.b MP
    stz.b MP+2
    stz.b MP+4
    ldx.b MA
    beq @second
    stx.w $4202
    ldy.b MB
    sty.w $4203
    ldy.b MB+1
    nop
    lda.w $4216
    sta.b MP
    sty.w $4203
    ldy.b MB+2
    clc
    lda.w $4216
    adc.b MP+1
    sta.b MP+1
    cpy #0
    beq @second
    sty.w $4203
    nop
    nop
    clc
    lda.w $4216
    adc.b MP+2
    sta.b MP+2
@second:
    ldx.b MA+1
    beq @third
    stx.w $4202
    ldy.b MB
    sty.w $4203
    ldy.b MB+1
    clc
    lda.w $4216
    adc.b MP+1
    sta.b MP+1
    bcc @second_middle
    inc.b MP+3
@second_middle:
    sty.w $4203
    ldy.b MB+2
    clc
    lda.w $4216
    adc.b MP+2
    sta.b MP+2
    bcc @second_high
    inc.b MP+4
@second_high:
    cpy #0
    beq @third
    sty.w $4203
    nop
    nop
    clc
    lda.w $4216
    adc.b MP+3
    sta.b MP+3
@third:
    ldx.b MA+2
    beq @done
    stx.w $4202
    ldy.b MB
    sty.w $4203
    ldy.b MB+1
    clc
    lda.w $4216
    adc.b MP+2
    sta.b MP+2
    bcc @third_middle
    inc.b MP+4
@third_middle:
    sty.w $4203
    ldy.b MB+2
    clc
    lda.w $4216
    adc.b MP+3
    sta.b MP+3
    bcc @third_high
    inc.b MP+5
@third_high:
    cpy #0
    beq @done
    sty.w $4203
    nop
    nop
    clc
    lda.w $4216
    adc.b MP+4
    sta.b MP+4
@done:
    rep #$10
    .i16
    plb
    rts

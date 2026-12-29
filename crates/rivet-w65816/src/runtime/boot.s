; Reset, interrupt handlers and machine setup.

; The line where a late turn is interrupted for the pads. The automatic read of them
; begins up to 96 dots into line 225 and takes 4224 master cycles, 3.1 lines (fullsnes,
; "SNES Controllers Automatic Reading"): waiting for it would take them from the program.
PADS_LINE = 229

reset:                  ; entered in bank 0, emulation mode
    sei
    clc
    xce
    jml.l boot          ; continue in the fast bank

boot:
    rep #$30
    ldx #$1FFF
    txs
    lda #PAGE
    tcd
    sep #$20
    .a8
    pha
    plb                 ; data bank 0 for the registers
    lda #$8F
    sta $2100           ; forced blank
    stz $4200
    stz $420B
    stz $420C
; if no sa1
    lda #$01
    sta $420D           ; FastROM
; end if
; if sa1
    stz $420D           ; its ROM is not that fast for the console
; end if
    ldx #$0032
@ppu:
    stz $2101,x
    dex
    bpl @ppu
    stz $2102
    ; The fixed colour of $2132 is added to all layers, the backdrop and the sprites with
    ; palettes 4 to 7; it leaves the others alone (fullsnes, "SNES PPU Color-Math").
    lda #$3F
    sta $2131

    ; Clear the 128 KiB of work RAM through its port with a fixed source.
    stz $2181
    stz $2182
    stz $2183
    ldx #$8008          ; fixed source, one register, to $2180
    stx $4300
    ldx #zero_byte & $FFFF
    stx $4302
    lda #^zero_byte
    sta $4304
    stz $4305
    stz $4306           ; 65536 bytes
    lda #$01
    sta $420B
    sta $420B           ; and the second half
; if sa1
    jsr.w sa1_setup
; end if

    ; Clear video memory.
    lda #$80
    sta $2115
    ldx #$0000
    stx $2116
    ldx #$1809          ; fixed source, two registers, to $2118
    stx $4300
    ldx #zero_byte & $FFFF
    stx $4302
    stz $4305
    stz $4306
    lda #$01
    sta $420B

    ; Video mode 1, 64x32 maps at $4000 (BG1) and $4800 (BG2), sprites 8x8 and
    ; 16x16 with tiles at $6000; BG1, BG2 and sprites shown.
; if no letter layer
    lda #$01
; end if
; if letter layer
    lda #$09            ; what is over sprites in BG3 is over everything
; end if
    sta $2105
    lda #$41
    sta $2107
    lda #$49
    sta $2108
    stz $210B
    lda #$03
    sta $2101
; if no letter layer
    lda #$13
; end if
; if letter layer
    lda #$59            ; BG3 for letters: its map at $5800, its tiles at $5000
    sta $2109
    lda #$05
    sta $210C
    lda #$17
; end if
    sta $212C

    lda #^WORK
    pha
    plb
    rep #$30
    .a16
; if streams
    jsr.w streams_init
; end if
    jsl load_stage      ; HAL0 is clear: the first stage
    ; The sprite list with everything below the screen.
    ldx #$0000
    lda #$E000
@hide:
    sta.w OAM,x
    inx
    inx
    inx
    inx
    cpx #512
    bne @hide
    lda #512
    sta.b OAM_SHOWN
    lda #$000F
    sta.b BRIGHT
    lda #$03FF          ; the first visible line is map line 0
    sta.b SCROLL+2
    sta.b SCROLL+6
    lda #$0001
    sta.b CG_DIRTY
    lda #64             ; the front layer goes first
    sta.w ROW_NEXT
; if letter layer
    lda #$1000
    sta.w LETTERS_NONE
; end if
    jsl init_globals
    jsl rt_sound_init
; if hdma
    lda #$0001
    sta.w HDMA_ON
; end if
; if lines
    jsr.w lines_init
; end if
; if spans
    jsr.w spans_init
; end if

    sep #$20
    .a8
    lda #$81
    sta.l $004200       ; NMI and automatic pad reading
    rep #$30
    .a16
    lda #PADS_LINE
    sta.l $004209
    lda.b FRAME         ; the program gets its first frame whole, however long
@wait:                  ; sending the instruments took
    cmp.b FRAME
    beq @wait
    lda.b FRAME
    sta.b LAST_FRAME
    cli
; if sa1
    jmp sa1_start
; end if
; if no sa1
    jml.l entry_point
; end if

nmi_entry:
    jml.l nmi
nmi:
    rep #$30
    pha
; if no sa1
    inc.b FRAME         ; the direct page is always 0
; end if
; if sa1
    lda.l PAGE+FRAME    ; it can be at 0 or PAGE
    inc
    sta.l PAGE+FRAME
; end if
    sep #$20
    .a8
    lda.l $004210       ; acknowledge
    lda.l WORK+PADS_MINE
    bne @pads_mine
    lda #$A1
    sta.l $004200       ; the interrupt at PADS_LINE, too
@pads_mine:
    rep #$30
    .a16
    lda.l WORK+CANVAS_FREE
    beq @done
; if sa1
    phd                 ; the SA-1 may be using the scratch words in PAGE
    pea #$0000
    pld
; end if
    jsr.w send_canvas_meanwhile
; if sa1
    pld
; end if
@done:
    pla
    rti

; At PADS_LINE of a blank in a turn that goes on.
irq_entry:
    jml.l irq
irq:
    rep #$30
    pha
    sep #$20
    .a8
    lda #$81
    sta.l $004200       ; only once
    lda.l $004211       ; acknowledge
    rep #$30
    .a16
; if sa1
    phd
    pea #$0000
    pld
; end if
    jsr.w collect_pads
; if sa1
    pld
; end if
    pla
    rti

; BRK and COP mean the program went astray: stop on a red screen.
crash_entry:
    sei
; if sa1
    jsr.w sa1_crashed
; end if
    sep #$20
    .a8
    lda #$00
    sta.l $004200
; if hdma
    sta.l $00420C
; end if
    lda #$80
    sta.l $002100
    lda #$00
    sta.l $00212C
; if spans
    sta.l $002131       ; or a part of it would be half as bright
; end if
    sta.l $002121
    lda #$1F
    sta.l $002122
    lda #$00
    sta.l $002122
    lda #$0F
    sta.l $002100
    stp
    .a16

zero_byte:
    .byte 0

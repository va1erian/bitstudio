; Reset, interrupt handlers and machine setup.
reset:                  ; entered in bank 0, emulation mode
    sei
    clc
    xce
    jml.l boot          ; continue in the fast bank

boot:
    rep #$30
    ldx #$1FFF
    txs
    lda #$0000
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
    lda #$01
    sta $420D           ; FastROM
    ldx #$0032
@ppu:
    stz $2101,x
    dex
    bpl @ppu
    stz $2102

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

    ; Tiles.
    ldx #$0000
    stx $2116
    lda #$01
    sta $4300           ; increasing source, two registers
    ldx #tiles & $FFFF
    stx $4302
    lda #^tiles
    sta $4304
    ldx #TILES_LEN
    stx $4305
    beq @no_tiles
    lda #$01
    sta $420B
@no_tiles:
    ldx #$6000
    stx $2116
    ldx #sprite_tiles & $FFFF
    stx $4302
    lda #^sprite_tiles
    sta $4304
    ldx #SPRITE_TILES_LEN
    stx $4305
    beq @no_sprites
    lda #$01
    sta $420B
@no_sprites:

    ; Video mode 1, 64x32 maps at $4000 (BG1) and $4800 (BG2), sprites 8x8 and
    ; 16x16 with tiles at $6000; BG1, BG2 and sprites shown.
    lda #$01
    sta $2105
    lda #$41
    sta $2107
    lda #$49
    sta $2108
    stz $210B
    lda #$03
    sta $2101
    lda #$13
    sta $212C

    lda #$7E
    pha
    plb
    rep #$30
    .a16
    ; The palette, and the sprite list with everything below the screen.
    ldx #palette_data & $FFFF
    ldy #CGSHADOW
    lda #127
    mvn ^palette_data,$7E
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
    jsl init_globals
    jsl rt_sound_init
; if lines
    jsr.w lines_init
; end if

    sep #$20
    .a8
    lda #$81
    sta.l $004200       ; NMI and automatic pad reading
    rep #$30
    .a16
    lda.b FRAME
    sta.b LAST_FRAME
    jml.l entry_point

nmi_entry:
    jml.l nmi
nmi:
    rep #$30
    pha
    inc.b FRAME         ; the direct page is always 0
    sep #$20
    .a8
    lda.l $004210       ; acknowledge
    rep #$30
    .a16
    pla
    rti

irq_entry:
    rti

; BRK and COP mean the program went astray: stop on a red screen.
crash_entry:
    sei
    sep #$20
    .a8
    lda #$00
    sta.l $004200
; if lines
    sta.l $00420C
; end if
    lda #$80
    sta.l $002100
    lda #$00
    sta.l $00212C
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

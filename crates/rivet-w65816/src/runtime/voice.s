; What the DSP is told of a voice: the second part of the driver, right behind
; driver.s, which has the names. X = the voice.

; Gives the voice the volume and the pitch of its note, of STYLE.
tell:
    mov a,LEVEL+x
    bne heard           ; any quarter of a step is heard as one
    jmp !release
heard:
    call !loudness
    mov a,PITCH_L+x
    mov PITCH,a
    mov a,PITCH_H+x
    mov PITCH+1,a

    mov y,#S_VIBRATO
    mov a,[STYLE]+y
    beq steady
    mov AMOUNT,a
    mov a,AGE+x
    mov y,a
    inc a
    cmp a,#SWING_AT+10
    bne aged
    mov a,#SWING_AT     ; it goes round
aged:
    mov AGE+x,a
    cmp y,#SWING_AT
    bcc steady
    cmp y,#SWING_AT+6
    bcs lower
    mov a,!swings-SWING_AT+y
    mov y,AMOUNT
    mul ya
    clrc
    adc a,#8            ; the nearest sixteenth
    xcn a
    and a,#$0F
    mov y,#0
    addw ya,PITCH
    movw PITCH,ya
    bra steady
lower:
    mov a,!swings-SWING_AT+y
    mov y,AMOUNT
    mul ya
    clrc
    adc a,#7            ; the same for what is below 0
    xcn a
    and a,#$0F
    mov AMOUNT,a
    mov AMOUNT+1,#0
    movw ya,PITCH
    subw ya,AMOUNT
    movw PITCH,ya

steady:
    mov y,#Z_NOISE
    mov a,[ZONE]+y
    bne noise_rate
    mov a,PITCH+1
    cmp a,#$08
    bcc playable
    mov PITCH,#$FF
    mov PITCH+1,#$07
playable:
    mov y,#Z_OFFSET
    mov a,[ZONE]+y
    mov AMOUNT,a
    inc y
    mov a,[ZONE]+y
    mov y,a
    mov a,AMOUNT
    addw ya,PITCH
    movw PITCH,ya
    mov a,PITCH+1
    bpl not_below
    mov PITCH,#0
    mov PITCH+1,#0
not_below:
    mov a,PITCH+1
    cmp a,#>PITCH_END
    bcc in_range
    bne too_high
    mov a,PITCH
    cmp a,#<PITCH_END
    bcc in_range
too_high:
    mov PITCH,#<PITCH_END-1
    mov PITCH+1,#>PITCH_END-1
in_range:
    ; The table has the highest octave. Others are halves of it.
    push x
    mov x,#192
    movw ya,PITCH
    div ya,x
    pop x
    eor a,#7
    mov COUNT,a
    mov a,!pitches_low+y
    mov PITCH,a
    mov a,!pitches_high+y
    mov PITCH+1,a
    mov a,COUNT
    beq tuned
halve:
    lsr PITCH+1
    ror PITCH
    dbnz COUNT,halve
    mov a,PITCH
    adc a,#0            ; round it
    mov PITCH,a
    mov a,PITCH+1
    adc a,#0
    mov PITCH+1,a
tuned:
    mov y,#2
    mov a,PITCH
    call !write
    inc y
    mov a,PITCH+1

; Writes A to register Y of the voice. Keeps all three.
write:
    push a
    mov a,x
    xcn a
    mov DSP_AT,a
    mov a,y
    or a,DSP_AT
    mov DSP_AT,a
    pop a
    mov DSP,a
    ret

; The rate is shared by all voices, and three entries of the DSP's table make an
; octave: a quarter of the note number, plus 13 so that the noise is clocked near 32
; times the pitch, as on the PC.
noise_rate:
    mov a,PITCH+1
    cmp a,#$08
    bcs fastest
    mov a,PITCH
    asl a
    rol PITCH+1
    asl a
    rol PITCH+1
    mov a,PITCH+1
    clrc
    adc a,#13
    cmp a,#32
    bcc rate_known
fastest:
    mov a,#31
rate_known:
    or a,#$20           ; echo writes stay off
    mov DSP_AT,#$6C     ; FLG
    mov DSP,a
    ret

; Gives voice X the volume of its note, less what the game has turned it down by, and
; leaves its zone in ZONE. The note goes on even where nothing is left.
loudness:
    mov a,ZONE_L+x
    mov ZONE,a
    mov a,ZONE_H+x
    mov ZONE+1,a
    mov a,LEVEL+x
    clrc
    adc a,#3
    lsr a
    lsr a
    setc
    sbc a,QUIET+x
    bcs not_silent
    mov a,#0
not_silent:
    mov y,#Z_NOISE
    or a,[ZONE]+y
    mov y,a
    mov a,!volumes+y
    mov y,#0            ; left, and right
    call !write
    inc y
    jmp !write

; The controllers, on the serial port. A pad is asked with five bytes, of which it
; answers the last four: what it is, $5A, and its 16 buttons, 0 being held. After each
; byte but the last it pulls a wire, and where it does not there is no pad.

ON = $1003              ; sending, the pads chosen, and the wire as an interrupt
FORGET = $10            ; in SIO_CTRL: the interrupt of the port itself
SECOND = $2000          ; in SIO_CTRL: the second port
WIRE = $80              ; in I_STAT
; A pad has 100 microseconds after a byte of 32, 4500 cycles of the processor together. A
; turn of a loop below takes at least 7.
PATIENCE = 700

section bss
pads:   ds 8            ; the buttons held on each, as HalOp::Pad returns them
sticks: ds 8            ; where the left stick of each is, as HalOp::Stick returns it
section text

start_pads:
    li      t0, IO
    li      t1, $40                 ; all off
    sh      t1, SIO_CTRL(t0)
    li      t1, $0D                 ; 8 bits without parity
    sh      t1, SIO_MODE(t0)
    li      t1, $88                 ; 250 kHz
    sh      t1, SIO_BAUD(t0)
    sh      zero, SIO_CTRL(t0)
    jr      ra

; HalOp::Pad: a0 is 0 or 1.
hal_pad:
    andi    a0, a0, 1
    sll     a0, a0, 2
    la      t0, pads
    addu    t0, t0, a0
    lw      v0, 0(t0)
    jr      ra

; HalOp::Stick: a0 is 0 or 1.
hal_stick:
    andi    a0, a0, 1
    sll     a0, a0, 2
    la      t0, sticks
    addu    t0, t0, a0
    lw      v0, 0(t0)
    jr      ra

read_pads:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t5, PATIENCE
    li      a2, ON
    jal     read_pad
    sw      v0, pads
    sw      v1, sticks
    li      a2, ON|SECOND
    jal     read_pad
    sw      v0, pads+4
    sw      v1, sticks+4
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Returns the buttons of the pad that a2 chooses in v0, 0 without one, and its left stick in
; v1, 0 without one. Changes a1 and a3 too.
read_pad:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t0, IO
    sh      a2, SIO_CTRL(t0)
    li      t1, 500                 ; a pad needs some time to notice
    li      a1, 0                   ; the stick
.notice:
    addiu   t1, t1, -1
    bnez    t1, .notice
    li      a0, 1
    jal     ask
    beqz    v1, .none
    li      a0, $42                 ; what is held?
    jal     ask
    beqz    v1, .none
    li      t1, $41                 ; a pad
    beq     v0, t1, .pad
    li      t1, $73                 ; one with sticks
    bne     v0, t1, .none
    li      a1, 1
.pad:
    li      a0, 0
    jal     ask
    beqz    v1, .none
    li      a0, 0
    jal     ask
    beqz    v1, .none
    move    a3, v0
    li      a0, 0
    beqz    a1, .last
    ; Then the right stick and the left one, each its x and its y. What stops halfway is no pad.
    jal     ask
    beqz    v1, .none
    sll     v0, v0, 8
    or      a3, a3, v0
    li      a0, 0
    jal     ask
    beqz    v1, .none
    li      a0, 0
    jal     ask
    beqz    v1, .none
    li      a0, 0
    jal     ask
    beqz    v1, .none
    ; 0 is the left and $80 the middle, and -128 has no opposite.
    addiu   a1, v0, -$80
    bne     v0, zero, .side
    li      a1, -$7F
.side:
    andi    a1, a1, $FF
    li      a0, 0
    jal     send
    ; 0 is above.
    li      t1, $80
    subu    t1, t1, v0
    bne     v0, zero, .height
    li      t1, $7F
.height:
    andi    t1, t1, $FF
    sll     t1, t1, 8
    or      a1, a1, t1
    j       .buttons
.last:
    jal     send
    sll     v0, v0, 8
    or      a3, a3, v0
.buttons:
    ; The buttons that Rivet has, from the last one.
    li      v0, 0
    la      t1, buttons
    la      t2, buttons_end
.button:
    addiu   t2, t2, -4
    sll     v0, v0, 1
    lw      t3, 0(t2)
    and     t3, t3, a3
    bnez    t3, .released
    ori     v0, v0, 1
.released:
    bne     t1, t2, .button
    j       .done
.none:
    li      v0, 0
    li      a1, 0
.done:
    move    v1, a1
    sh      zero, SIO_CTRL(t0)      ; what a pad has not said yet is not wanted
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Where each is in what a pad says: up, down, left, right, A (cross), B (circle), C (square),
; start, Y (triangle), L (L1), R (R1) and select.
buttons:
    dw      1<<4, 1<<6, 1<<7, 1<<5, 1<<14, 1<<13, 1<<15, 1<<3
    dw      1<<12, 1<<10, 1<<11, 1<<0
buttons_end:

; Sends a0 and waits for the wire, for t5 turns of a loop at most. Returns the answer in v0
; and in v1 whether the pad, or the memory card, pulled it. Changes t1 and t2.
ask:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    jal     send
    move    t2, t5
.wait:
    lw      v1, I_STAT(t0)
    andi    v1, v1, WIRE
    bnez    v1, .came
    addiu   t2, t2, -1
    bnez    t2, .wait
    j       .done
.came:
    li      t2, PATIENCE            ; it has to let go before the next byte
.held:
    lw      t1, SIO_STAT(t0)
    andi    t1, t1, $80
    beqz    t1, .done
    addiu   t2, t2, -1
    bnez    t2, .held
.done:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Sends a0 and returns what came at the same time in v0. Changes t1 and t2.
send:
    ori     t1, a2, FORGET
    sh      t1, SIO_CTRL(t0)
    li      t1, -1-WIRE
    sw      t1, I_STAT(t0)
    sb      a0, SIO_DATA(t0)
    li      t2, PATIENCE
.wait:
    lw      t1, SIO_STAT(t0)
    andi    t1, t1, 2               ; something has come
    bnez    t1, .there
    addiu   t2, t2, -1
    bnez    t2, .wait
.there:
    lbu     v0, SIO_DATA(t0)
    jr      ra

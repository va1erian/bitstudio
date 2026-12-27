; HalOp::Log: prints a0 as a decimal number on a line. This is the only call of the
; BIOS: emulators and development consoles show what it prints.
;
; A function of the BIOS may change the first 16 bytes of the stack.

PUTCHAR = $3C           ; the function's number, for the address $A0

hal_log:
    addiu   sp, sp, -40             ; 16 for the BIOS, 12 digits, s0, s1 and ra
    sw      s0, 28(sp)
    sw      s1, 32(sp)
    sw      ra, 36(sp)
    move    s0, a0
    bgez    a0, .positive
    subu    s0, zero, a0            ; as an unsigned number, this is right for all
    li      a0, 45                  ; -
    jal     print
.positive:
    addiu   s1, sp, 16
    li      t1, 10
.digit:                             ; from the last to the first
    divu    s0, t1
    mfhi    t2
    mflo    s0
    addiu   t2, t2, 48
    sb      t2, 0(s1)
    addiu   s1, s1, 1
    bnez    s0, .digit
.print:
    addiu   s1, s1, -1
    lbu     a0, 0(s1)
    jal     print
    addiu   t1, sp, 16
    bne     s1, t1, .print
    li      a0, 10                  ; the end of the line
    jal     print
    lw      s0, 28(sp)
    lw      s1, 32(sp)
    lw      ra, 36(sp)
    addiu   sp, sp, 40
    jr      ra

; Prints the character a0. The BIOS returns to whoever called this.
print:
    li      t1, PUTCHAR
    li      t2, $A0
    jr      t2

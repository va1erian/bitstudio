; The vertical blank interrupts whatever the program does, for the sounds. It counts here
; too, for all that wait for one.
;
; Only `hal_mesh` is not interrupted. All work of the second processor is done there: a
; command for it would be done twice if an interrupt came with it (psx-spx
; cpuspecifications.md, "Interrupts vs GTE Commands").

VECTOR = $80000080      ; where the processor goes then (psx-spx cpuspecifications.md)
FLUSH = $44             ; the function of the BIOS that forgets instructions, for $A0
OPEN = $40000401        ; the state of the processor: the second one is on, and blanks interrupt
KEPT = 88               ; the bytes of what is put back

section bss
blanks: ds 4            ; how many there were
section text

start_blanks:
    addiu   sp, sp, -20             ; 16 for the BIOS
    sw      ra, 16(sp)
    li      t0, VECTOR
    la      t1, vector
    lw      t2, 0(t1)
    lw      t3, 4(t1)
    lw      t4, 8(t1)
    lw      t5, 12(t1)
    sw      t2, 0(t0)
    sw      t3, 4(t0)
    sw      t4, 8(t0)
    sw      t5, 12(t0)
    jal     flush
    li      t0, IO
    sw      zero, I_STAT(t0)
    li      t1, 1
    sw      t1, I_MASK(t0)
    lw      ra, 16(sp)
    addiu   sp, sp, 20
    ; Goes on in `allow_blanks`.

; Has nothing wait any longer. Changes t0.
allow_blanks:
    li      t0, OPEN
    mtc0    t0, 12
    jr      ra

flush:
    li      t1, FLUSH
    li      t2, $A0
    jr      t2

vector:
    la      k0, interrupted
    jr      k0

; What the compiled code keeps for its callers is not put back here: it does so itself.
interrupted:
    addiu   sp, sp, -KEPT
    sw      at, 0(sp)
    sw      v0, 4(sp)
    sw      v1, 8(sp)
    sw      a0, 12(sp)
    sw      a1, 16(sp)
    sw      a2, 20(sp)
    sw      a3, 24(sp)
    sw      t0, 28(sp)
    sw      t1, 32(sp)
    sw      t2, 36(sp)
    sw      t3, 40(sp)
    sw      t4, 44(sp)
    sw      t5, 48(sp)
    sw      t6, 52(sp)
    sw      t7, 56(sp)
    sw      t8, 60(sp)
    sw      t9, 64(sp)
    sw      gp, 68(sp)
    sw      ra, 72(sp)
    mfhi    t0
    mflo    t1
    sw      t0, 76(sp)
    sw      t1, 80(sp)
    mfc0    t0, 13
    mfc0    t1, 14
    andi    t0, t0, $7C
.wrong:
    bnez    t0, .wrong              ; no interrupt: the program did what it may not
    sw      t1, 84(sp)
    li      t0, IO
    li      t1, -2                  ; writing a 0 forgets an interrupt
    sw      t1, I_STAT(t0)
    la      gp, __gp
    lw      a0, blanks
    addiu   a0, a0, 1
    sw      a0, blanks
    andi    a0, a0, $FFFF
    jal     game_at_blank
    jal     strike_voices
    lw      t0, 76(sp)
    lw      t1, 80(sp)
    mthi    t0
    mtlo    t1
    lw      at, 0(sp)
    lw      v0, 4(sp)
    lw      v1, 8(sp)
    lw      a0, 12(sp)
    lw      a1, 16(sp)
    lw      a2, 20(sp)
    lw      a3, 24(sp)
    lw      t0, 28(sp)
    lw      t1, 32(sp)
    lw      t2, 36(sp)
    lw      t3, 40(sp)
    lw      t4, 44(sp)
    lw      t5, 48(sp)
    lw      t6, 52(sp)
    lw      t7, 56(sp)
    lw      t8, 60(sp)
    lw      t9, 64(sp)
    lw      gp, 68(sp)
    lw      ra, 72(sp)
    lw      k0, 84(sp)
    addiu   sp, sp, KEPT
    rfe                             ; runs behind the jump, or something else could come
    jr      k0                      ; between them and take k0

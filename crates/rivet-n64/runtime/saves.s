; What outlasts the program: memory with a battery in the cartridge, of which the first
; SAVE_BYTES are used. Only programs that save have this.
;
; The bus of the cartridge takes words only, and one at a time.

SAVES = $A8000000
SAVE_TIMES = $A4600024  ; how fast that memory is, four words

; Before anything else is read there. It is as fast as the program itself, as the header of a
; cartridge has it: libdragon does the same (`src/libcart/cart.c`, `cart_init`).
start_saves:
    li      t0, SAVE_TIMES
    li      t1, $40
    sw      t1, 0(t0)
    li      t1, $12
    sw      t1, 4(t0)
    li      t1, 7
    sw      t1, 8(t0)
    li      t1, 3
    sw      t1, 12(t0)
    jr      ra

; HalOp::ReadSave: returns the byte at a0.
hal_read_save:
    li      t5, PI_STATE
.wait:
    lw      t1, 0(t5)
    andi    t1, t1, AT_WORK
    bnez    t1, .wait
    andi    a0, a0, SAVE_BYTES-1
    srl     t0, a0, 2
    sll     t0, t0, 2
    li      t1, SAVES
    addu    t0, t0, t1
    lw      v0, 0(t0)
    andi    t1, a0, 3
    sll     t1, t1, 3
    sllv    v0, v0, t1
    srl     v0, v0, 24
    jr      ra

; HalOp::WriteSave: puts a1 there.
hal_write_save:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     hal_read_save           ; leaves the address of the word in t0
    lw      t2, 0(t0)
    li      t3, 24
    subu    t3, t3, t1
    andi    a1, a1, $FF
    xor     v0, v0, a1              ; the bits that change
    sllv    v0, v0, t3
    xor     t2, t2, v0
    sw      t2, 0(t0)
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    jr      ra

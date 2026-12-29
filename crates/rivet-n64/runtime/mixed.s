; What is mixed with what is behind it is drawn last, from the farthest to the nearest. Each
; such batch waits in a list for its depth.

WAITING_BYTES = 16      ; the list, the line of the batch, and the order for its state
ITS_ORDERS = 32         ; the most that it needs of those later, if it is not added
FIRST_ADDED = 4         ; from this kind on something is added (`modes.rs`)
DIMMED = $8000          ; in the order for a batch: it only takes light away

section data
farthest: dw -1         ; the lists that have something
nearest:  dw DEPTHS
section bss
waiting: ds DEPTHS*4
section text

; Has the batch whose line is at a0 drawn once all is known that is behind it. a1 is how deep
; it is.
put_mixed:
    lw      t0, 24(a0)
    slti    at, t0, FIRST_ADDED
    lw      t2, orders_end
    addiu   t2, t2, -WAITING_BYTES-ITS_ORDERS
    bnez    at, .once
    addiu   t2, t2, -ITS_ORDERS     ; it is drawn twice
.once:
    lw      t0, last_state
    lw      t1, next_order
    addiu   t0, t0, -WAITING_BYTES
    addiu   t1, t1, STATE_ROOM
    sltu    at, t1, t2
    beqz    at, .full
    sw      t0, last_state
    sw      t2, orders_end
    bgez    a1, .deep
    li      a1, 0
.deep:
    srl     a1, a1, DEPTH_SHIFT
    lw      t1, behind
    addu    a1, a1, t1
    sltiu   at, a1, DEPTHS
    bnez    at, .inside
    li      a1, DEPTHS-1
.inside:
    lw      t1, farthest
    slt     at, t1, a1
    beqz    at, .not_farther
    sw      a1, farthest
.not_farther:
    lw      t1, nearest
    slt     at, a1, t1
    beqz    at, .not_nearer
    sw      a1, nearest
.not_nearer:
    sll     a1, a1, 2
    la      t1, waiting
    addu    a1, a1, t1
    lw      t1, 0(a1)
    lw      t2, state
    lw      t3, state+4
    sw      t1, 0(t0)
    sw      a0, 4(t0)
    sw      t2, 8(t0)
    sw      t3, 12(t0)
    sw      t0, 0(a1)
.full:
    jr      ra

; Writes the orders for all that waits.
order_mixed:
    addiu   sp, sp, -24
    sw      s0, 0(sp)
    sw      s1, 4(sp)
    sw      s2, 8(sp)
    sw      s3, 12(sp)
    sw      ra, 16(sp)
    lw      t0, last_state          ; what was kept for them is theirs now
    sw      t0, orders_end
    lw      s0, farthest
    lw      s1, nearest
    li      s3, 0                   ; the state that the RSP has
    slt     at, s0, s1
    bnez    at, .done
.depth:
    sll     t0, s0, 2
    la      t1, waiting
    addu    t0, t0, t1
    lw      s2, 0(t0)
    beqz    s2, .next
    sw      zero, 0(t0)
.batch:
    lw      t0, 8(s2)
    lw      t1, 12(s2)
    beq     t1, s3, .same
    move    s3, t1
    sw      t0, state
    sw      t1, state+4
    jal     order_state
.same:
    lw      a0, 4(s2)
    lw      t0, 24(a0)
    slti    at, t0, FIRST_ADDED
    bnez    at, .once
    li      a1, DIMMED
    jal     order_batch
.once:
    li      a1, 0
    jal     order_batch
    lw      s2, 0(s2)
    bnez    s2, .batch
.next:
    addiu   s0, s0, -1
    slt     at, s0, s1
    beqz    at, .depth
    li      t0, -1
    sw      t0, farthest
    li      t0, DEPTHS
    sw      t0, nearest
.done:
    lw      s0, 0(sp)
    lw      s1, 4(sp)
    lw      s2, 8(sp)
    lw      s3, 12(sp)
    lw      ra, 16(sp)
    addiu   sp, sp, 24
    jr      ra

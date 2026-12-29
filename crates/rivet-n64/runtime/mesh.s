; Meshes. All that is done here is to leave out what cannot be seen, by spheres, and to write
; down what a mesh is drawn with: the RSP does the rest.

MESH_BYTES = 16         ; as `mesh/mod.rs` has them
LINE_BYTES = 32
MODE_BYTES = 24         ; the commands for a kind of batch, as `modes.rs` has them
FOG_MODES = 8*MODE_BYTES
STATE_ROOM = 256        ; there has to be so much for a mesh, and
STATE_BYTES = 112       ; so many bytes are without lamps
LAMP_BYTES = 16
ORDERS_LEFT = 64        ; there has to be more than that for a batch, and for the end of the orders
SIDES = 160             ; from the middle of the picture to its edges
ENDS = 120

section bss
turn:   ds 36           ; the turn as nine words, row by row,
place:  ds 12           ; the place in 16.16,
stretch: ds 4           ; and by how much spheres may be larger for it, 0 to 3 bits
; For the mesh that is drawn.
tint:   ds 4
behind: ds 4
mirrored: ds 4
state:  ds 8            ; the order for what it is drawn with, or zeros
section text

; HalOp::Transform: the turn row by row, and the place at 20(sp).
hal_transform:
    la      t0, turn
    sll     a0, a0, 16
    sra     a0, a0, 16
    sw      a0, 0(t0)
    sll     a1, a1, 16
    sra     a1, a1, 16
    sw      a1, 4(t0)
    sll     a2, a2, 16
    sra     a2, a2, 16
    sw      a2, 8(t0)
    sll     a3, a3, 16
    sra     a3, a3, 16
    sw      a3, 12(t0)
    lh      t1, 2(sp)
    lh      t2, 6(sp)
    lh      t3, 10(sp)
    lh      t4, 14(sp)
    lh      t5, 18(sp)
    lw      t6, 20(sp)
    lw      t7, 24(sp)
    lw      t8, 28(sp)
    sw      t1, 16(t0)
    sw      t2, 20(t0)
    sw      t3, 24(t0)
    sw      t4, 28(t0)
    sw      t5, 32(t0)
    sw      t6, 36(t0)
    sw      t7, 40(t0)
    sw      t8, 44(t0)
    ; The longest column says how much larger a mesh is seen than it is.
    mult    a0, a0
    mflo    a0
    mult    a3, a3
    mflo    a3
    mult    t3, t3
    mflo    t3
    addu    a0, a0, a3
    addu    a0, a0, t3
    mult    a1, a1
    mflo    a1
    mult    t1, t1
    mflo    t1
    mult    t4, t4
    mflo    t4
    addu    a1, a1, t1
    addu    a1, a1, t4
    mult    a2, a2
    mflo    a2
    mult    t2, t2
    mflo    t2
    mult    t5, t5
    mflo    t5
    addu    a2, a2, t2
    addu    a2, a2, t5
    sltu    at, a0, a1
    beqz    at, .second
    move    a0, a1
.second:
    sltu    at, a0, a2
    beqz    at, .third
    move    a0, a2
.third:
    li      v0, 0
    li      t1, $1080000            ; 1, and what turns are off
    sltu    at, a0, t1
    bnez    at, .known
    li      v0, 1
    sll     t1, t1, 2
    sltu    at, a0, t1
    bnez    at, .known
    li      v0, 2
    sll     t1, t1, 2
    sltu    at, a0, t1
    bnez    at, .known
    li      v0, 3                   ; the largest board (`__board` in the prelude)
.known:
    sw      v0, stretch
    jr      ra

; Whether something of the sphere at t0 is seen: v1 is 0 if not. t9 is then how deep its middle
; is, in parts of a unit. Changes at, v0, v1 and t1 to t8.
sees:
    la      t8, turn
    lh      t1, 0(t0)
    lh      t2, 2(t0)
    lh      t3, 4(t0)
    lw      t4, 24(t8)
    lw      t5, 28(t8)
    lw      t6, 32(t8)
    mult    t1, t4
    mflo    t4
    mult    t2, t5
    mflo    t5
    mult    t3, t6
    mflo    t6
    addu    t4, t4, t5
    addu    t4, t4, t6
    sra     t4, t4, 12
    lw      t9, 44(t8)
    lhu     t7, 6(t0)
    lw      t5, stretch
    sra     t9, t9, 8
    addu    t9, t9, t4
    sllv    t7, t7, t5
    li      v1, 0
    addu    t4, t9, t7
    lw      t5, near
    subu    t6, t9, t7
    slt     at, t4, t5
    bnez    at, .done
    lw      t5, fog_to
    slt     at, t6, t5
    beqz    at, .done
    ; To the side, in 16ths of that: |x| lens - SIDES z is beyond the edge by as much as the
    ; way to it is longer than 1.
    lw      t4, 0(t8)
    lw      t5, 4(t8)
    lw      t6, 8(t8)
    mult    t1, t4
    mflo    t4
    mult    t2, t5
    mflo    t5
    mult    t3, t6
    mflo    t6
    addu    t4, t4, t5
    addu    t4, t4, t6
    sra     t4, t4, 12
    lw      t5, 36(t8)
    sra     t5, t5, 8
    addu    t4, t4, t5
    sra     t5, t4, 31
    xor     t4, t4, t5
    subu    t4, t4, t5
    srl     t4, t4, 4
    lw      t5, lens
    sra     v0, t9, 4
    mult    t4, t5
    mflo    t4
    li      t6, SIDES
    mult    v0, t6
    mflo    t6
    subu    t4, t4, t6
    lw      t5, side_length
    srl     t7, t7, 4
    addiu   t7, t7, 2
    mult    t7, t5
    mflo    t5
    slt     at, t5, t4
    bnez    at, .done
    ; And above and below.
    lw      t4, 12(t8)
    lw      t5, 16(t8)
    lw      t6, 20(t8)
    mult    t1, t4
    mflo    t4
    mult    t2, t5
    mflo    t5
    mult    t3, t6
    mflo    t6
    addu    t4, t4, t5
    addu    t4, t4, t6
    sra     t4, t4, 12
    lw      t5, 40(t8)
    sra     t5, t5, 8
    addu    t4, t4, t5
    sra     t5, t4, 31
    xor     t4, t4, t5
    subu    t4, t4, t5
    srl     t4, t4, 4
    lw      t5, lens
    mult    t4, t5
    mflo    t4
    li      t6, ENDS
    mult    v0, t6
    mflo    t6
    subu    t4, t4, t6
    lw      t5, end_length
    mult    t7, t5
    mflo    t5
    slt     at, t5, t4
    bnez    at, .done
    li      v1, 1
.done:
    jr      ra

; HalOp::Mesh: a0 is its number, a1 the tint, a2 by how many depths it is farther than it is,
; and a3 whether its turn mirrors it.
hal_mesh:
    addiu   sp, sp, -40
    sw      s0, 0(sp)
    sw      s1, 4(sp)
    sw      s2, 8(sp)
    sw      s3, 12(sp)
    sw      s4, 16(sp)
    sw      s5, 20(sp)
    sw      ra, 24(sp)
    andi    a0, a0, $FFFF
    sll     a0, a0, 4
    la      t0, meshes
    addu    t0, t0, a0
    sw      a1, tint
    andi    a2, a2, $FFFF
    sw      a2, behind
    andi    a3, a3, 1
    sw      a3, mirrored
    sw      zero, state
    sw      zero, state+4
    lhu     s1, 8(t0)               ; how many batches cover what is behind them,
    lhu     s2, 10(t0)              ; and how many do not
    lw      s0, 12(t0)
    addu    t1, s1, s2
    sltiu   at, t1, 2
    bnez    at, .batches            ; the only one has the same sphere
    jal     sees
    beqz    v1, .done
.batches:
    beqz    s1, .mixed
.batch:
    move    t0, s0
    jal     sees
    beqz    v1, .next
    lw      t0, state
    bnez    t0, .drawn_with
    jal     write_state
    beqz    v0, .done
    jal     order_state
.drawn_with:
    move    a0, s0
    li      a1, 0
    jal     order_batch
    beqz    v0, .done
.next:
    addiu   s0, s0, LINE_BYTES
    addiu   s1, s1, -1
    bnez    s1, .batch
.mixed:
    beqz    s2, .done
    ; What is mixed comes a little nearer, so that it is not lost where it lies on something.
    lw      t0, near
    srl     t0, t0, 1
    sltiu   at, t0, 65
    bnez    at, .close
    li      t0, 64
.close:
    sll     t0, t0, 12
    subu    s3, zero, t0
    sw      zero, state
.mixed_batch:
    move    t0, s0
    jal     sees
    beqz    v1, .mixed_next
    move    s4, t9
    lw      t0, state
    bnez    t0, .put
    jal     write_state
    beqz    v0, .done
    sw      s3, 40(v0)
.put:
    move    a0, s0
    move    a1, s4
    jal     put_mixed
.mixed_next:
    addiu   s0, s0, LINE_BYTES
    addiu   s2, s2, -1
    bnez    s2, .mixed_batch
.done:
    sw      zero, lamp_count        ; those were for this mesh alone
    sw      zero, glows
    lw      s0, 0(sp)
    lw      s1, 4(sp)
    lw      s2, 8(sp)
    lw      s3, 12(sp)
    lw      s4, 16(sp)
    lw      s5, 20(sp)
    lw      ra, 24(sp)
    addiu   sp, sp, 40
    jr      ra

; Has the RSP bring what `state` says, if there is room for it. If not, there is none either
; for the batches that need it.
order_state:
    lw      t0, next_order
    lw      t1, orders_end
    addiu   t2, t0, ORDERS_LEFT
    sltu    at, t2, t1
    beqz    at, .full
    lw      t1, state
    lw      t2, state+4
    sw      t1, 0(t0)
    sw      t2, 4(t0)
    addiu   t0, t0, 8
    sw      t0, next_order
.full:
    jr      ra

; Has the RSP draw the batch whose line is at a0, or if a1 is DIMMED take the light away that
; it will add. v0 is 0 if there is no room for both.
order_batch:
    lw      t0, next_order
    lw      t1, orders_end
    addiu   t2, t0, ORDERS_LEFT
    sltu    v0, t2, t1
    beqz    v0, .done
    lw      t1, 24(a0)
    srl     t2, a1, 14
    addu    t1, t1, t2              ; the kinds for that come two after the others
    lw      t2, fog_mode
    sll     t3, t1, 4
    sll     t1, t1, 3
    addu    t1, t1, t3              ; times MODE_BYTES
    addu    t1, t1, t2
    lw      t2, last_mode
    beq     t1, t2, .same_mode
    sw      t1, last_mode
    lui     t2, ORDER_COMMANDS
    ori     t2, t2, MODE_BYTES
    sw      t2, 0(t0)
    sw      t1, 4(t0)
    addiu   t0, t0, 8
.same_mode:
    lw      t1, 8(a0)
    lw      t2, 12(a0)
    beqz    t1, .same_load
    lw      t3, last_load
    beq     t2, t3, .same_load
    sw      t2, last_load
    sw      t1, 0(t0)
    sw      t2, 4(t0)
    addiu   t0, t0, 8
.same_load:
    beqz    a1, .seen
    lw      t1, 8(a0)
    beqz    t1, .seen
    ; How bright its colours are takes their place, so that it is loaded again after this.
    sw      zero, last_load
    lui     t1, ORDER_COMMANDS
    ori     t1, t1, BRIGHTNESS_BYTES
    addiu   t2, t2, LOAD_BYTES
    sw      t1, 0(t0)
    sw      t2, 4(t0)
    addiu   t0, t0, 8
.seen:
    lw      t1, 16(a0)
    lw      t2, 20(a0)
    or      t1, t1, a1
    sw      t1, 0(t0)
    sw      t2, 4(t0)
    addiu   t0, t0, 8
    sw      t0, next_order
.done:
    jr      ra

; What the RSP is told to do in a frame: orders of two words, from the first on, and from the
; end down what the meshes are drawn with. The RSP has its program from the start on
; (`microcode/orders.rsp`), and takes them once the frame has ended, while the game does the
; next one.

SP = $A4040000          ; what the registers of the RSP are counted from
SP_HERE = 0
SP_THERE = 4
SP_READ = 8
SP_STATE = 16
SP_BUSY = 24
SP_PROGRAM = $A4080000  ; where it goes on
SP_DATA = $A4000000     ; its memory for data, and that for instructions behind it
SP_CODE_AT = $1000
SP_RUN = $5             ; in SP_STATE: it is no longer halted, and forgets that it was

ORDER_STATE = $1000
ORDER_COMMANDS = $3000
ORDER_LIST = $4000      ; the upper halves of orders

section bss
next_order: ds 4        ; where the next one goes,
last_state: ds 4        ; and the last thing from the other end
orders_end: ds 4        ; what the orders may go up to: less, as what is mixed gets its own last
last_mode:  ds 4        ; what the drawing chip was told last, as addresses
last_load:  ds 4
frame:  ds 4            ; the memory of this frame
    align   16
frames: ds FRAME_BYTES*2
; Commands that the RSP makes, and the depth of each pixel come after no cache.
    align   16
made:   ds BUFFER_BYTES
section text

start_orders:
    li      t0, SP
    li      t1, SP_CODE_AT
    la      t2, rsp_code
    la      t3, rsp_code_end
    subu    t3, t3, t2
    addiu   t3, t3, -1
    sw      t1, SP_HERE(t0)
    sw      t2, SP_THERE(t0)
    sw      t3, SP_READ(t0)
.code:
    lw      t1, SP_BUSY(t0)
    bnez    t1, .code
    la      t2, rsp_data
    la      t3, rsp_data_end
    subu    t3, t3, t2
    addiu   t3, t3, -1
    sw      zero, SP_HERE(t0)
    sw      t2, SP_THERE(t0)
    sw      t3, SP_READ(t0)
.data:
    lw      t1, SP_BUSY(t0)
    bnez    t1, .data
    li      t0, SP_DATA+BEGIN
    la      t1, made
    sw      t1, 4(t0)
    la      t0, frames
    sw      t0, frame
    j       begin_orders

; Begins the orders of a frame in the memory `frame`. The first one is for how a picture
; begins.
begin_orders:
    lw      t0, frame
    lui     t1, ORDER_COMMANDS
    ori     t1, t1, HEAD_BYTES
    la      t2, head
    sw      t1, 0(t0)
    sw      t2, 4(t0)
    addiu   t0, t0, 8
    sw      t0, next_order
    li      t1, ORDERS_BYTES-8
    addu    t0, t0, t1
    sw      t0, last_state
    sw      t0, orders_end
    sw      zero, last_mode
    sw      zero, last_load
    j       begin_over

; Ends the orders of the frame, and gives them to the RSP. All before is drawn.
end_orders:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    lw      t0, next_order
    lui     t1, ORDER_LIST
    lw      t2, over_next
    sll     t3, t2, 3
    srl     t3, t3, 3
    or      t1, t1, t3
    sw      t1, 0(t0)
    lw      t2, frame
    li      t3, ORDERS_BYTES
    addu    t2, t2, t3
    sw      t2, 4(t0)
    sw      zero, 8(t0)
    addiu   a1, t0, 16
    lw      a0, frame
    jal     write_back
    lw      a0, last_state
    lw      a1, over_next
    jal     write_back
    lw      t0, frame
    li      t1, SP_DATA+BEGIN
    sw      t0, 0(t1)
    li      t1, SP_PROGRAM
    sw      zero, 0(t1)
    li      t1, SP
    li      t2, SP_RUN
    sw      t2, SP_STATE(t1)
    ; The other memory is for the next frame.
    la      t1, frames
    li      t2, FRAME_BYTES
    addu    t2, t2, t1
    addu    t1, t1, t2
    subu    t1, t1, t0
    sw      t1, frame
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    j       begin_orders

; Puts what the cache has from a0 to a1 into the memory, where the other chips look for it.
write_back:
    li      t0, -16
    and     a0, a0, t0
.line:
    cache   25, 0(a0)
    addiu   a0, a0, 16
    sltu    t1, a0, a1
    bnez    t1, .line
    jr      ra

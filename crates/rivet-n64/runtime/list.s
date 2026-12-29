; How a picture begins, and when it is drawn.

DP = $A4100000          ; what the registers of the drawing chip are counted from
DP_STATE = 12
FROM_MEMORY = $15       ; in DP_STATE: commands from the memory, and nothing stops it

section data
    align   16
; The commands that each picture begins with: all depths are as far as they can be, and the
; whole buffer has the colour of the backdrop. Only seen past the cache.
head:
    dw      $27000000, 0
    dw      $2D000000, 320<<14|240<<2
    dw      $2F300000, 0            ; fills
    dw      $3F10013F, DEPTH_AT     ; the buffer, 320 wide
    dw      $37000000, $FFFCFFFC
    dw      $36000000|319<<14|239<<2, 0
    dw      $27000000, 0
    dw      $3F10013F, 0
    dw      $37000000, 0
    dw      $36000000|319<<14|239<<2, 0
    dw      $27000000, 0
    dw      $3E000000, DEPTH_AT
    dw      $38000000, $80          ; the fog, and a half
    dw      $39000000, 1            ; black, and the least that a pixel of a texture is seen for
    dw      $3B000000, $FFFFFFFF    ; what is not clear at all, to double how clear things are
HEAD_BYTES = 120
SCREEN_WORD = 60        ; what is written there for each picture
COLOR_WORD = 68
FOG_WORD = 100
    align   16
backdrop: dw 0
section text

; HalOp::Backdrop: a0 is the colour behind everything.
hal_backdrop:
    sw      a0, backdrop
    jr      ra

; Has the orders of the frame drawn into `back`. All before is drawn.
draw_frame:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    jal     end_over
    jal     paint_all
    la      t0, head
    lui     t1, UNCACHED
    or      t0, t0, t1
    lw      t1, back
    sw      t1, SCREEN_WORD(t0)
    lw      t1, backdrop
    andi    t2, t1, 31
    srl     t3, t1, 5
    andi    t3, t3, 31
    srl     t4, t1, 10
    andi    t4, t4, 31
    sll     t5, t2, 11
    sll     t6, t3, 6
    or      t5, t5, t6
    sll     t6, t4, 1
    or      t5, t5, t6
    ori     t5, t5, 1
    sll     t6, t5, 16
    or      t5, t5, t6
    sw      t5, COLOR_WORD(t0)
    sll     t2, t2, 27
    sll     t3, t3, 19
    sll     t4, t4, 11
    or      t2, t2, t3
    or      t2, t2, t4
    ori     t2, t2, $80
    sw      t2, FOG_WORD(t0)
    li      t1, 1
    sw      t1, drawing
    li      t0, DP
    li      t1, FROM_MEMORY
    sw      t1, DP_STATE(t0)
    lw      ra, 0(sp)
    addiu   sp, sp, 8
    j       end_orders

; Waits until the last picture is drawn.
wait_drawn:
    la      a0, drawing
    li      a1, 1
    j       wait_change

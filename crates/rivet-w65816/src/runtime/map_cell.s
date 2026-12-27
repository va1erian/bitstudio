; One cell of a line of a map (maps.s), at offset Y of the shadow maps, and the way to the
; next one. maps.rs puts it into the loops: with other labels in place of each `~`, and
; what each way does in its own manner (`Way`).
    lda.b LINE_CELL
; read block
    inc
    beq @show~          ; an empty cell is blank
    clc
    adc.b LINE_SHEET
    bit.b LINE_PAINTED
    bpl @plain~
; read cell
    beq @show~
@over~:
    ora.b LINE_OVER
@show~:
    cmp.w MAP,y
    beq @same~          ; nothing to upload
    sta.w MAP,y
; note change
@same~:
; next
    dec.b LINE_RUN
    bne @on~
; at edge
@plain~:
    cmp #0
    bne @over~
    bra @show~
@on~:

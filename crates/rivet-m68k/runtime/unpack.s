; if packed
; Pictures that are packed in the cartridge (docs/architecture.md, "Stages").
; rivet-mir/src/pack.rs says how.
SHORTEST_REPEAT equ 3

; Unpacks the piece at a1 into pack_ram. a1: what is behind it; d1: its tiles.
; Changes d0, d2, d4 and a3 to a5.
unpack_piece:
    lea (pack_ram).l,a3
    moveq #0,d1
    move.b (a1)+,d1
    move.w d1,d0
    lsl.w #5,d0
    lea (a3,d0.w),a4                    ; where it ends
.part:
    moveq #0,d4
    move.b (a1)+,d4
    move.w d4,d0
    lsr.w #4,d0
    cmpi.w #15,d0
    bne .copies
    jsr .more
.copies:
    subq.w #1,d0
    bcs .copied
.copy:
    move.b (a1)+,(a3)+
    dbra d0,.copy
.copied:
    cmpa.l a4,a3
    bcc .done
    moveq #0,d2
    move.b (a1)+,d2                     ; how far up, less 1
    bpl .near
    lsl.w #8,d2
    move.b (a1)+,d2
    andi.w #$7FFF,d2
.near:
    lea -1(a3),a5
    suba.w d2,a5
    moveq #15,d0
    and.w d4,d0
    cmpi.w #15,d0
    bne .repeats
    jsr .more
.repeats:
    addq.w #SHORTEST_REPEAT-1,d0
.repeat:
    move.b (a5)+,(a3)+
    dbra d0,.repeat
    bra .part
.done:
    rts
; Adds the bytes that follow to d0, up to one below 255.
.more:
    moveq #0,d2
    move.b (a1)+,d2
    add.w d2,d0
    cmpi.w #255,d2
    beq .more
    rts
; end if

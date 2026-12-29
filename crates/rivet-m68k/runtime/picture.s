; Pictures that fill the screen (`Still` in rivet-mir), with shadow and highlight: only in
; programs that have some. The back plane and sprites are the picture's, all from the ROM.
; The rows of the front plane below it have text, if there are any.

; Mode register 4 with 40 cells: with shadow and highlight, or without (Genesis Software
; Manual, "VDP Registers", register 12).
VDP_SHADES   equ $8C89
VDP_NO_SHADES equ $8C81

; A fade reaches neither black where a pixel is lit up, nor white where it is in shadow.
; So sprites, which light up, are there from this brightness on, and all of it ends with
; this one: beyond them, the picture is nearer to what it should be without (measured with
; two pictures, as the mean of 4x4 pixels).
FIRST_LIT    equ 7
LAST_SHADED  equ 19

PLANE_WORDS  equ 64*32

; The stage that is loaded is a picture of d0 rows, or none if it is 0. The display is off,
; and nothing of the stage is in video memory yet. Keeps all registers.
set_picture:
    movem.l d0-d4/a0-a1,-(sp)
    move.w (rt_picture).w,d3
    move.w d0,(rt_picture).w
    or.w d0,d3
    beq .done                           ; from a stage to a stage
    ; The front plane as the program has it. Of one that was hidden, no changes went up.
    move.l #CMD_VRAM|((VRAM_PLANE_A&$3FFF)<<16)|(VRAM_PLANE_A>>14),d0
    move.l #SHADOW_FRONT&$00FFFFFF,d1
    move.w #PLANE_WORDS,d2
    jsr dma
    clr.l (rt_dirty_front).w
    clr.l (rt_dirty_back).w
    ; And the letters that it shows: the picture before may have been there.
    move.l #letter_command,d0
    move.l #letter_ram&$00FFFFFF,d1
    move.w #letter_count*16,d2
    beq .letters_done                   ; as a length, 0 would be the most there is
    jsr dma
.letters_done:
    lea (VDP_CTRL).l,a0
    move.w (rt_picture).w,d3
    beq .stage

    moveq #-1,d0
    lsl.l d3,d0
    move.l d0,(rt_rows_below).w
    clr.w (rt_row_next).w
    move.w #$8B00,(a0)                  ; no scroll by the line
    lea (VDP_DATA).l,a1
    moveq #0,d0
    move.l #CMD_VRAM|((VRAM_HSCROLL&$3FFF)<<16)|(VRAM_HSCROLL>>14),(a0)
    move.l d0,(a1)
    move.l #CMD_VSRAM,(a0)
    move.l d0,(a1)
    ; Nothing is before the picture.
    move.l #CMD_VRAM|((VRAM_PLANE_A&$3FFF)<<16)|(VRAM_PLANE_A>>14),(a0)
    lsl.w #5,d3                         ; a row is 32 longs
    subq.w #1,d3
.row:
    move.l d0,(a1)
    dbra d3,.row
    bra .done

.stage:
    move.w #VDP_NO_SHADES,(a0)
    move.l #CMD_VRAM|((VRAM_PLANE_B&$3FFF)<<16)|(VRAM_PLANE_B>>14),d0
    move.l #SHADOW_BACK&$00FFFFFF,d1
    move.w #PLANE_WORDS,d2
    jsr dma
; if lines
    ori.b #6,(rt_lines_new).w           ; line 0 of its table has the picture's scroll
; end if
.done:
    movem.l (sp)+,d0-d4/a0-a1
    rts

; Once all of a stage is in video memory: remembers what its first sprite begins with.
keep_first_sprite:
    move.l #((VRAM_SPRITES&$3FFF)<<16)|(VRAM_SPRITES>>14),(VDP_CTRL).l
    move.l (VDP_DATA).l,(rt_first_sprite).w
    rts

; Before the blank: of the rows that changed, only those below the picture go up.
hide_rows:
    tst.w (rt_picture).w
    beq .all
    move.l (rt_rows_below).w,d0
    and.l d0,(rt_dirty_front).w
    clr.l (rt_dirty_back).w
.all:
    rts

; In the blank: shadow and highlight as far as the brightness allows them.
light_picture:
    lea (VDP_CTRL).l,a0
    move.w (rt_fade).w,d0
    move.w #VDP_NO_SHADES,d1
    moveq #0,d2                         ; above the screen, and the last one
    cmpi.w #LAST_SHADED,d0
    bhi .send
    move.w #VDP_SHADES,d1
    cmpi.w #FIRST_LIT,d0
    bcs .send
    move.l (rt_first_sprite).w,d2
.send:
    move.w d1,(a0)
    move.l #CMD_VRAM|((VRAM_SPRITES&$3FFF)<<16)|(VRAM_SPRITES>>14),(a0)
    move.l d2,(VDP_DATA).l
    rts

; Faces that are not in the picture. Most of a room is not, and cutting a face costs a hundred
; times as much as finding this out. `rivet-raster` does the same in `face.rs`.

PICTURE_LAST = 239<<16|319      ; `y` and `x` of the last pixel

section text

; Whether the corners of a face at t2 to t5 are all beyond the same side of the picture: at is
; not 0 then. Leaves their depths, and what is odd about them, in t6, t7, v0 and v1. Changes t0.
look_beside:
    lw      v0, 0(t2)
    lw      v1, 0(t3)
    lw      t6, 0(t4)
    lw      t7, 0(t5)
    li      t0, PICTURE_LAST
    and     at, v0, v1              ; whose signs are left if all are above or to the left
    and     at, at, t6
    and     at, at, t7
    subu    v0, t0, v0              ; `x` borrows one from `y`, which only counts in the last
    subu    v1, t0, v1              ; line, for a corner that is beside the picture there
    subu    t6, t0, t6
    subu    t7, t0, t7
    and     v0, v0, v1
    and     v0, v0, t6
    and     v0, v0, t7
    or      at, at, v0
    li      t0, $80008000
    and     at, at, t0
    lw      t6, 4(t2)
    lw      t7, 4(t3)
    lw      v0, 4(t4)
    lw      v1, 4(t5)
    jr      ra

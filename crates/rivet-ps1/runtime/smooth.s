; Smooth light: meshes whose points look somewhere themselves. What falls on a point is
; added to that of lamps, so that the loops for lamps spread it over the faces. The faces
; look nowhere and get the shade alone. `rivet-raster` does the same in `scene.rs`.

; Works out how much light is at each point of the mesh at a0. gp is how much farther on
; that is than the point as it is seen, or 0 if no lamp has written there.
shine_points:
    lw      t1, 4(a0)               ; there are so many threes of points
    lw      t3, 0(a0)
    lw      t2, 12(a0)
    sll     t0, t1, 1
    addu    t1, t1, t0
    cfc2    t7, 13                  ; the shade is for the faces
    cfc2    t8, 14
    cfc2    t9, 15
    ctc2    zero, 13
    ctc2    zero, 14
    ctc2    zero, 15
    lwc2    0, 0(t2)
    lwc2    1, 4(t2)
    bnez    gp, .lamps
    la      gp, lit+8
    subu    gp, gp, t3
    addu    t3, t3, gp
; Each turn loads the next normal while the second processor works.
.point:
    addiu   t2, t2, 8
    addiu   t1, t1, -1
    ncs
    lw      v0, 0(t2)
    lw      v1, 4(t2)
    addiu   t3, t3, 8
    mfc2    t5, 9
    mfc2    t6, 10
    mfc2    at, 11
    mtc2    v0, 0
    mtc2    v1, 1
    sll     t6, t6, 16
    or      t5, t5, t6
    sw      t5, -8(t3)
    sw      at, -4(t3)
    bnez    t1, .point
.done:
    ctc2    t7, 13
    ctc2    t8, 14
    ctc2    t9, 15
    jr      ra

; The same where lamps have left some light, which this is added to.
.lamps:
    addu    t3, t3, gp
.more:
    addiu   t2, t2, 8
    addiu   t1, t1, -1
    ncs
    lw      v0, 0(t3)
    lw      v1, 4(t3)
    addiu   t3, t3, 8
    mfc2    t5, 9
    mfc2    t6, 10
    mfc2    at, 11
    lwc2    0, 0(t2)
    lwc2    1, 4(t2)
    sll     t6, t6, 16
    addu    v0, v0, t5
    addu    v0, v0, t6
    addu    v1, v1, at
    sw      v0, -8(t3)
    sw      v1, -4(t3)
    bnez    t1, .more
    j       .done

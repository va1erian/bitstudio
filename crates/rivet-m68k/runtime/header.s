; 68000 vectors (M68000 PRM, "Exception Vector Assignments") and the
; cartridge header at $100 (Genesis Software Manual, "ROM Header").
vectors:
    dc.l 0, start                       ; stack top (wraps to $FFFFFF), reset
    dc.l crash,crash,crash,crash,crash,crash,crash,crash,crash,crash
    dc.l crash,crash,crash,crash,crash,crash,crash,crash,crash,crash
    dc.l crash,crash,crash,crash,crash,crash
    dc.l line_interrupt                         ; level 4
    dc.l crash
    dc.l vblank                         ; level 6
    dc.l crash,crash,crash,crash,crash,crash,crash,crash,crash,crash,crash
    dc.l crash,crash,crash,crash,crash,crash,crash,crash,crash,crash,crash
    dc.l crash,crash,crash,crash,crash,crash,crash,crash,crash,crash,crash

; if saves
; The save memory of the cartridge: 8 KiB at $30:6000 (fullsnes, "SNES Memory Map":
; SRAM of HiROM cartridges, banks 3xh; jgenesis snes-core/src/memory/cartridge.rs,
; `hirom_map_address`).
SAVE_RAM = $306000      ; the cartridge's memory (save.s), and its last byte's number
SAVE_LAST = $1FFF

; (at) -> A
rt_read_save:
    lda.b HAL0
    and #SAVE_LAST
    tax
    lda.l SAVE_RAM,x
    and #$00FF
    rtl

; (at, value)
rt_write_save:
    lda.b HAL0
    and #SAVE_LAST
    tax
    sep #$20
    .a8
    lda.b HAL1
    sta.l SAVE_RAM,x
    rep #$20
    .a16
    rtl
; end if

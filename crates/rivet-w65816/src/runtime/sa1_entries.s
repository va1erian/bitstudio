; Bank 0 of a cartridge with an SA-1 shows the lower half of $C0, and the runtime is in the
; upper one: the vectors point here. The header follows.
.org $C07F80
sa1_reset:              ; the console begins in emulation mode
    sei
    clc
    xce
    jml.l boot
sa1_blank:
    jml.l nmi
sa1_interrupt:
    jml.l irq
sa1_crash:
    jml.l crash_entry
sa1_entry:
    jml.l sa1_main

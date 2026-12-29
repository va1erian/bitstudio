; Hardware ports (Genesis Software Manual; jgenesis genesis-core/src/bus.rs).
VDP_DATA    equ $00C00000
VDP_CTRL    equ $00C00004
; The line being drawn, in the high byte (Genesis Software Manual, "HV
; Counter"). With 224 lines on NTSC it counts 0..$EA and then $E5..$FF
; (jgenesis genesis-components/src/vdp.rs).
VDP_VCOUNTER equ $00C00008
; Where the beam is in it, halved: with 40 cells $00..$B6 and then $E4..$FF. The
; picture begins at $0D, and the horizontal interrupt comes at $A5 (the same file).
VDP_HCOUNTER equ $00C00009
PSG_PORT    equ $00C00011
YM_PORT     equ $00A04000
IO_VERSION  equ $00A10001
IO_DATA1    equ $00A10003
IO_DATA2    equ $00A10005
IO_CTRL1    equ $00A10009
IO_CTRL2    equ $00A1000B
Z80_RAM     equ $00A00000
Z80_BUSREQ  equ $00A11100
Z80_RESET   equ $00A11200
TMSS_PORT   equ $00A14000

; Every other byte from here on, and the number of the last (runtime/save.s).
SAVE_RAM    equ $00200001
SAVE_LAST   equ $1FFF

; Video memory map (docs/architecture.md, "Memory maps").
VRAM_PLANE_A equ $C000
VRAM_SPRITES equ $D800
VRAM_HSCROLL equ $DC00
VRAM_PLANE_B equ $E000

; Mode register 2 with the display on and off (Genesis Software Manual, "VDP
; Registers", register 1: display, V interrupt, DMA, mode 5).
VDP_SHOW     equ $8174
VDP_HIDE     equ $8134

; VDP command words: write VRAM, CRAM, VSRAM; bit 7 starts a DMA.
CMD_VRAM    equ $40000000
CMD_CRAM    equ $C0000000
CMD_VSRAM   equ $40000010

SHADOW_FRONT equ $00FF0000
SHADOW_BACK  equ $00FF1000

MAX_SPRITES  equ 80

; Runtime variables, at the bottom of the short-addressable half of RAM.
;
; Each is a word, unless its comment begins with how many bytes it has, in brackets. One
; whose address is loaded always says it.
; tests/variables.rs checks by that that no two of them share a byte.
rt_base      equ $FFFF8000
rt_args      equ rt_base+$000   ; [16] arguments of the hardware operations
rt_vcount    equ rt_base+$010   ; [4] vertical blanks since power on
rt_last      equ rt_base+$014   ; [4] rt_vcount at the last EndFrame
rt_pads      equ rt_base+$018   ; [4] two words
rt_hscroll   equ rt_base+$01C   ; [4] words: plane A, plane B
rt_vscroll   equ rt_base+$020   ; [4] words: plane A, plane B
rt_sprite_n  equ rt_base+$024
rt_fade      equ rt_base+$026
rt_pal_dirty equ rt_base+$028
rt_dirty_front equ rt_base+$02A ; [4] one bit per row
rt_dirty_back  equ rt_base+$02E ; [4]
rt_noise_att equ rt_base+$032   ; [1] last PSG noise attenuation written
rt_row_next  equ rt_base+$034   ; word: the row the next upload starts at
rt_last_drawn equ rt_base+$036  ; [4] image and frame hal_sprite looked up last, all
                        ; bits flipped, or 0 for none yet
rt_last_piece equ rt_base+$03A  ; [4] that one's only piece
rt_voices    equ rt_base+$040   ; [48] six records of 8 bytes
rt_palette   equ rt_base+$080   ; [128] 64 words
rt_faded     equ rt_base+$100   ; [128] 64 words
rt_sprites   equ rt_base+$180   ; [640] 80 entries of 8 bytes, up to +$400

rt_letters_from equ rt_base+$400 ; words: the tiles of letters to upload,
rt_letters_to  equ rt_base+$402 ; from the first up to before this one
rt_letters_late equ rt_base+$404 ; word: for how many blanks rows waited for them
                        ; $406 to $413 are those of lines.s
rt_canvas_waits equ rt_base+$414 ; word: tiles of the canvas still to send,
rt_canvas_there equ rt_base+$416 ; word: and whether all are there but not in cells
rt_canvas_set  equ rt_base+$418 ; word: the set of tiles they go to, by its first one
rt_canvas_layer equ rt_base+$41A ; words: where its corner goes
rt_canvas_x    equ rt_base+$41C
rt_canvas_y    equ rt_base+$41E
rt_canvas_top  equ rt_base+$420 ; words: the rows of the shape being given
rt_canvas_bottom equ rt_base+$422
rt_canvas_rows equ rt_base+$424 ; [4] rows of the last picture's cells still to send,
rt_canvas_dirty equ rt_base+$428 ; word: and the address of its layer's changed rows
rt_canvas_free equ rt_base+$42C ; word: 1 while a blank may send tiles by itself and looks
                        ; at the pads, -1 while it only looks, 0 in hal_end_frame
rt_uploads   equ rt_base+$42E   ; word, with `at_blank`: nonzero while this blank or the next is for uploads
rt_canvas_cut  equ rt_base+$42A ; word: whether the shape goes over the left or right edge
rt_sample_owner equ rt_base+$430 ; [2] the voice whose sample is played,
rt_drum_owner equ rt_base+$434 ; [2] and the one whose drum is
rt_ym_head equ rt_base+$432    ; [1] where the Z80's queue is filled
rt_last_look equ rt_base+$436  ; [4] what a sprite table entry has of rt_last_piece
                        ; between its place: size, no link, attributes

; Of streams.s: where the queue of frames to send goes on, the end of those that no room
rt_stream_next equ rt_base+$43A ; [4] on the screen is for, and the first of the others,
rt_stream_low equ rt_base+$43E  ; [4]
rt_stream_high equ rt_base+$442 ; [4]
rt_stream_cost equ rt_base+$446 ; word: what they all take of a blank, in tiles,
rt_stream_spent equ rt_base+$448 ; word: and what this blank has spent on them
rt_stream_now equ rt_base+$44A  ; word: the number of the frame being drawn
rt_stage   equ rt_base+$44C     ; word
rt_rows_late equ rt_base+$44E   ; word: nonzero if the last blank left changed rows behind
rt_canvas_starved equ rt_base+$450 ; word: nonzero if its frames left a canvas next to nothing
rt_presses equ rt_base+$452     ; [4] two words: what went down, and no turn has seen
rt_turn    equ rt_base+$456     ; [4] two words: what hal_pad gives in this turn

; Of picture.s: the rows of the picture that is shown, or 0,
rt_picture equ rt_base+$45A     ; word
rt_rows_below equ rt_base+$45C  ; [4] a bit for each row of the front plane below it,
rt_first_sprite equ rt_base+$460 ; [4] and y, size and link of its first sprite

; A voice record.
V_VOL   equ 0
V_KEYED equ 1                   ; nonzero while its FM channel holds a note
V_PITCH equ 2
V_PATCH equ 4                   ; the instrument its FM channel is set to, or $FF
V_NOISE equ 5                   ; nonzero while it asks for noise
V_SAMPLE equ 6                  ; what I_NOISE is of the sample whose note it holds, or 0

; An instrument, 32 bytes (`instruments` in src/tables.rs).
I_NOISE     equ 0               ; 1 for the PSG's noise, 2 for a sample, 3 for a drum
I_CARRIERS  equ 1               ; the operators that are heard, a bit each
I_CONNECT   equ 2               ; register $B0
I_OPERATORS equ 4               ; registers $30, $34 .. $8C
I_LEVELS    equ I_OPERATORS+4   ; of these, $40 .. $4C
OPERATOR_REGISTERS equ 24
; Of a sample (`src/samples/data.rs`):
I_NOTE      equ 1               ; what the Z80 has to know, 13 bytes from M_BANK on
                                ; or 7 from B_BANK on
I_OFFSET    equ 14              ; word: to a pitch, for that in `step_table`
I_FINE      equ 16              ; word: and to the step from there, of which 32768 is all
; Pitches there end at four bytes a sample.
STEP_END    equ 10*192

; G#8, the last note the chip can play: in the last block, its F-number is just
; below 2048.
LAST_PITCH  equ 116*16

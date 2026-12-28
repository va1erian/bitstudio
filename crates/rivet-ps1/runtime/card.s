; Saved games, on the memory card at the first port. The card is a disk of 1024 sectors of
; 128 bytes. The game has one file on it, a block of 64 sectors: two for the menu of the
; console, and then what `HalOp::ReadSave` and `HalOp::WriteSave` see. That is copied here
; sector by sector, when it is needed, and goes back when `HalOp::Card` says so.
;
; psx-spx `controllersandmemorycards.md` describes the bytes that a card is asked with
; ("Memory Card Read/Write Commands") and what is on it ("Memory Card Data Format").

READ = $52
WRITE = $57
; In what a card says first: it was put in, or switched on, and has not been written to.
NEW = 8
; The turns of a loop to wait for a card. After one byte it takes 31000 cycles.
CARD_PATIENCE = 8000
TRIES = 3

SECTORS = 60            ; of the file, for the game
COPIES = 10             ; the sectors of a copy of a slot, of which the first says whether it is good
FRONT = 2               ; those for the menu
WRITE_TEST = 63         ; a sector of the directory that is there to be written to

; What is here of a sector.
NOT_READ = 0
READ_IN = 1
CHANGED = 2

section bss
card_here:  ds 4        ; whether there is a card with the file or with room for it
card_known: ds 4        ; `NEW` if the card was looked at and can tell that it is another one
card_block: ds 4        ; the block of the file, or 0 if there is no room
card_file:  ds 4        ; whether the file is there, and not only the room
card_state: ds SECTORS
card_sector: ds 128     ; one of the directory
card_copy:  ds SECTORS*128
section text

; HalOp::ReadSave: a0 is where, less than SECTORS * 128.
hal_read_save:
    srl     t1, a0, 7
    la      t2, card_state
    addu    t2, t2, t1
    lbu     t3, 0(t2)
    beqz    t3, .read
.there:
    la      t0, card_copy
    addu    t0, t0, a0
    lbu     v0, 0(t0)
    jr      ra
.read:
    lw      t0, card_here
    beqz    t0, .none
    addiu   sp, sp, -12
    sw      ra, 0(sp)
    sw      a0, 4(sp)
    sw      t2, 8(sp)
    li      a0, READ
    move    a1, t1
    jal     move_saved
    lw      ra, 0(sp)
    lw      a0, 4(sp)
    lw      t2, 8(sp)
    addiu   sp, sp, 12
    beqz    v0, .none
    li      t3, READ_IN
    sb      t3, 0(t2)
    j       .there
.none:
    li      v0, 0
    jr      ra

; HalOp::WriteSave: the byte a1 to a0. A sector is not read for that: it belongs to one
; copy of a slot, and what the program does not write of it has no meaning.
hal_write_save:
    la      t0, card_copy
    addu    t0, t0, a0
    sb      a1, 0(t0)
    srl     t1, a0, 7
    la      t2, card_state
    addu    t2, t2, t1
    li      t3, CHANGED
    sb      t3, 0(t2)
    jr      ra

; HalOp::Card: a0 is 0 to look which card there is, or 1 to write what has changed.
hal_card:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    bnez    a0, .write
    lw      t1, card_known
    beqz    t1, .look
    li      t9, READ
    jal     call_card
    sh      zero, SIO_CTRL(t0)
    beqz    v1, .look
    lw      v0, card_here           ; the one from before, which may be full
    j       .done
.look:
    jal     look_at_card
    j       .done
.write:
    lw      t1, card_here
    beqz    t1, .bad
    jal     write_file
    j       .done
.bad:
    li      v0, 0
.done:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Finds the file, or a block for it. Returns whether there is one.
look_at_card:
    addiu   sp, sp, -16
    sw      ra, 0(sp)
    sw      s0, 4(sp)
    sw      s1, 8(sp)
    sw      zero, card_here
    sw      zero, card_known
    li      t9, READ
    jal     call_card
    sh      zero, SIO_CTRL(t0)
    beqz    v1, .none
    andi    v0, v0, NEW
    sw      v0, 12(sp)
    li      a1, 0
    jal     read_directory
    beqz    v0, .none
    lhu     t1, card_sector
    li      t2, $434D               ; "MC", or it is not formatted
    bne     t1, t2, .none

    li      s1, 0                   ; the first free block
    li      s0, 1
.entry:
    move    a1, s0
    jal     read_directory
    beqz    v0, .none
    lw      t1, card_sector
    li      t2, $51                 ; the first block of a file
    bne     t1, t2, .other
    la      t3, card_sector+10      ; the name, with the 0 behind it
    la      t4, card_entry+10
    li      t5, 21
.letter:
    lbu     t1, 0(t3)
    lbu     t2, 0(t4)
    bne     t1, t2, .next
    addiu   t3, t3, 1
    addiu   t4, t4, 1
    addiu   t5, t5, -1
    bnez    t5, .letter
    jal     forget_sectors
    li      t1, 1
    j       .found
.other:
    bnez    s1, .next
    li      t2, -4
    and     t1, t1, t2
    li      t2, $A0                 ; free: never used, or deleted
    bne     t1, t2, .next
    move    s1, s0
.next:
    addiu   s0, s0, 1
    slti    t1, s0, 16
    bnez    t1, .entry
    move    s0, s1                  ; 0 without any
    jal     clear_sectors
    li      t1, 0
.found:
    sw      s0, card_block
    sw      t1, card_file

    ; A card says that it is new until something is written. After that, it is known.
    lw      t1, 12(sp)
    beqz    t1, .known
    jal     write_test
    beqz    v0, .none
    li      t9, READ
    jal     call_card
    sh      zero, SIO_CTRL(t0)
    beqz    v1, .none
    andi    v0, v0, NEW
    bnez    v0, .here               ; one that never says so is looked at each time
.known:
    li      t1, NEW
    sw      t1, card_known
.here:
    sltu    v0, zero, s0
    sw      v0, card_here
    j       .done
.none:
    li      v0, 0
.done:
    lw      ra, 0(sp)
    lw      s0, 4(sp)
    lw      s1, 8(sp)
    addiu   sp, sp, 16
    jr      ra

; Has all of the file read again.
forget_sectors:
    la      t1, card_state
    li      t2, SECTORS
.sector:
    sb      zero, 0(t1)
    addiu   t1, t1, 1
    addiu   t2, t2, -1
    bnez    t2, .sector
    jr      ra

; The contents of a new file: nothing. The block may have those of a deleted one, whose
; saved games would come back. So the first sector of each copy is to be written.
clear_sectors:
    la      t1, card_copy
    li      t2, SECTORS*32
.word:
    sw      zero, 0(t1)
    addiu   t1, t1, 4
    addiu   t2, t2, -1
    bnez    t2, .word
    la      t1, card_state
    li      t2, 0
.sector:
    li      t3, READ_IN
    li      t4, COPIES
    divu    t2, t4
    mfhi    t4
    bnez    t4, .state
    li      t3, CHANGED
.state:
    sb      t3, 0(t1)
    addiu   t1, t1, 1
    addiu   t2, t2, 1
    slti    t4, t2, SECTORS
    bnez    t4, .sector
    jr      ra

; Writes what has changed. Returns whether all of it is on the card.
write_file:
    addiu   sp, sp, -8
    sw      ra, 0(sp)
    sw      s0, 4(sp)
    lw      t1, card_file
    bnez    t1, .contents
    li      s0, 0                   ; what the menu shows
.front:
    lw      a1, card_block
    sll     a1, a1, 6
    addu    a1, a1, s0
    sll     t1, s0, 7
    la      a3, card_title
    addu    a3, a3, t1
    li      a0, WRITE
    jal     move_sector
    beqz    v0, .done
    addiu   s0, s0, 1
    slti    t1, s0, FRONT
    bnez    t1, .front
.contents:
    li      s0, 0
.sector:
    la      t2, card_state
    addu    t2, t2, s0
    lbu     t3, 0(t2)
    li      t1, CHANGED
    bne     t3, t1, .next
    li      a0, WRITE
    move    a1, s0
    jal     move_saved
    beqz    v0, .done
    la      t2, card_state
    addu    t2, t2, s0
    li      t3, READ_IN
    sb      t3, 0(t2)
.next:
    addiu   s0, s0, 1
    slti    t1, s0, SECTORS
    bnez    t1, .sector
    li      v0, 1
    lw      t1, card_file
    bnez    t1, .done
    ; Only now there is a file: what is cut off before leaves the card as it was.
    li      a0, WRITE
    lw      a1, card_block
    la      a3, card_entry
    jal     move_sector
    sw      v0, card_file
.done:
    lw      ra, 0(sp)
    lw      s0, 4(sp)
    addiu   sp, sp, 8
    jr      ra

; Writes what is there anyway to the sector that is for it, as games do.
write_test:
    la      a3, card_sector
    move    t1, a3
    li      t2, 32
.word:
    sw      zero, 0(t1)
    addiu   t1, t1, 4
    addiu   t2, t2, -1
    bnez    t2, .word
    li      t1, $434D
    sh      t1, 0(a3)
    li      t1, $0E
    sb      t1, 127(a3)
    li      a0, WRITE
    li      a1, WRITE_TEST
    j       move_sector

; Reads the sector a1 into `card_sector`.
read_directory:
    li      a0, READ
    la      a3, card_sector
    j       move_sector

; Reads or writes, as a0 says, the sector a1 of what the game sees.
move_saved:
    sll     t1, a1, 7
    la      a3, card_copy
    addu    a3, a3, t1
    lw      t1, card_block
    sll     t1, t1, 6
    addu    a1, a1, t1
    addiu   a1, a1, FRONT
    ; Goes on in `move_sector`.

; Reads (a0 is READ) or writes (WRITE) the sector a1 of the card, with the 128 bytes at a3.
; Returns whether it is done. If not, there is no card any more. Changes all of a0, a1, a2
; and the t registers.
move_sector:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    move    t9, a0
    move    t7, a1
    li      t8, TRIES
.again:
    jal     try_sector
    bnez    v0, .done
    addiu   t8, t8, -1
    bnez    t8, .again
    sw      zero, card_here
    sw      zero, card_known
.done:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; The sector t7 once, with the command t9. t3 becomes the bytes of the number and of the
; sector, all xored, which is sent behind them.
try_sector:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    jal     call_card
    beqz    v1, .wrong
    li      a1, $5A
    jal     expect
    beqz    v1, .wrong
    li      a1, $5D
    jal     expect
    beqz    v1, .wrong
    srl     a0, t7, 8
    move    t3, a0
    jal     ask
    beqz    v1, .wrong
    andi    a0, t7, $FF
    xor     t3, t3, a0
    jal     ask
    beqz    v1, .wrong
    move    t4, a3
    li      t6, 128
    li      t1, WRITE
    beq     t9, t1, .give

    li      a1, $5C
    jal     expect
    beqz    v1, .wrong
    li      a1, $5D
    jal     expect
    beqz    v1, .wrong
    srl     a1, t7, 8               ; which one it gives
    jal     expect
    beqz    v1, .wrong
    andi    a1, t7, $FF
    jal     expect
    beqz    v1, .wrong
.take:
    li      a0, 0
    jal     ask
    beqz    v1, .wrong
    sb      v0, 0(t4)
    xor     t3, t3, v0
    addiu   t4, t4, 1
    addiu   t6, t6, -1
    bnez    t6, .take
    move    a1, t3
    jal     expect
    beqz    v1, .wrong
    j       .end

.give:
    lbu     a0, 0(t4)
    xor     t3, t3, a0
    jal     ask
    beqz    v1, .wrong
    addiu   t4, t4, 1
    addiu   t6, t6, -1
    bnez    t6, .give
    move    a0, t3
    jal     ask
    beqz    v1, .wrong
    li      a1, $5C
    jal     expect
    beqz    v1, .wrong
    li      a1, $5D
    jal     expect
    beqz    v1, .wrong

.end:
    li      a0, 0                   ; the last byte has no answer but itself
    jal     send
    xori    v0, v0, $47             ; "G", for good
    sltiu   v0, v0, 1
    j       .done
.wrong:
    li      v0, 0
.done:
    sh      zero, SIO_CTRL(t0)
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Begins the command t9. Returns what the card says of itself in v0, and in v1 whether it is
; there and still the one that is known. Sets t0 to IO, t5 to the patience and a2 to the port.
call_card:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      t0, IO
    li      a2, ON
    sh      a2, SIO_CTRL(t0)
    li      t1, 500                 ; it needs some time to notice, as a pad does
.notice:
    addiu   t1, t1, -1
    bnez    t1, .notice
    li      t5, CARD_PATIENCE
    li      a0, $81
    jal     ask
    beqz    v1, .done
    move    a0, t9
    jal     ask
    beqz    v1, .done
    lw      t1, card_known
    and     t1, t1, v0
    beqz    t1, .done
    li      v1, 0
.done:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

; Sends a 0. v1 says whether the card answers a1 and waits for more.
expect:
    addiu   sp, sp, -4
    sw      ra, 0(sp)
    li      a0, 0
    jal     ask
    beq     v0, a1, .right
    li      v1, 0
.right:
    lw      ra, 0(sp)
    addiu   sp, sp, 4
    jr      ra

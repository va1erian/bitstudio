use super::*;

fn words(source: &str) -> Vec<u16> {
    let bytes = assemble(source).expect(source).bytes;
    bytes
        .chunks(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect()
}

/// Encodings taken from the Programmer's Reference Manual's formats.
#[test]
fn known_encodings() {
    let cases: &[(&str, &[u16])] = &[
        ("move.w d0,d1", &[0x3200]),
        ("move.l #$12345678,(a0)+", &[0x20FC, 0x1234, 0x5678]),
        ("move.b 3(a1),-(a2)", &[0x1529, 0x0003]),
        ("movea.w #$8000,a0", &[0x307C, 0x8000]),
        ("moveq #-1,d3", &[0x76FF]),
        ("lea 4(a0,d1.w),a2", &[0x45F0, 0x1004]),
        ("add.w (a0),d0", &[0xD050]),
        ("add.l d1,($FFFF8000).w", &[0xD3B8, 0x8000]),
        ("addi.w #5,d2", &[0x0642, 0x0005]),
        ("add.w #5,d2", &[0x0642, 0x0005]),
        ("adda.l d0,a1", &[0xD3C0]),
        ("addq.w #8,d0", &[0x5040]),
        ("subq.l #1,d7", &[0x5387]),
        ("sub.b d1,d0", &[0x9001]),
        ("cmp.w #3,d0", &[0x0C40, 0x0003]),
        ("cmpa.w #3,a0", &[0xB0FC, 0x0003]),
        ("and.w #$ff,d0", &[0x0240, 0x00FF]),
        ("or.l d2,d3", &[0x8682]),
        ("eor.w d1,d0", &[0xB340]),
        ("muls.w #3,d0", &[0xC1FC, 0x0003]),
        ("mulu d1,d2", &[0xC4C1]),
        ("divu d1,d0", &[0x80C1]),
        ("divs (a0),d5", &[0x8BD0]),
        ("lsl.w #8,d0", &[0xE148]),
        ("asr.l d1,d2", &[0xE2A2]),
        ("lsr.b #1,d7", &[0xE20F]),
        ("neg.l d0", &[0x4480]),
        ("not.b d1", &[0x4601]),
        ("clr.w (a0)", &[0x4250]),
        ("tst.l d0", &[0x4A80]),
        ("ext.w d1", &[0x4881]),
        ("ext.l d2", &[0x48C2]),
        ("swap d3", &[0x4843]),
        ("exg d0,a1", &[0xC189]),
        ("btst #3,d0", &[0x0800, 0x0003]),
        ("bset d1,d2", &[0x03C2]),
        ("seq d0", &[0x57C0]),
        ("movem.l d3-d7/a2,-(sp)", &[0x48E7, 0x1F20]),
        ("movem.l (sp)+,d3-d7/a2", &[0x4CDF, 0x04F8]),
        ("jsr ($1000).w", &[0x4EB8, 0x1000]),
        ("jmp ($123456).l", &[0x4EF9, 0x0012, 0x3456]),
        ("move.w #$2700,sr", &[0x46FC, 0x2700]),
        ("move.w sr,d0", &[0x40C0]),
        ("stop #$2700", &[0x4E72, 0x2700]),
        ("x: bra.s x", &[0x60FE]),
        ("x: dbra d0,x", &[0x51C8, 0xFFFE]),
        ("x: bne x", &[0x66FE]),
        ("move.w x(pc,d0.w),d1\nx: rts", &[0x323B, 0x0002, 0x4E75]),
        ("lea x(pc),a0\nx: rts", &[0x41FA, 0x0002, 0x4E75]),
    ];
    for (source, expected) in cases {
        assert_eq!(&words(source), expected, "{source}");
    }
}

#[test]
fn branches_grow_only_when_they_must() {
    let near = words("beq done\nnop\ndone: rts");
    assert_eq!(near, [0x6702, 0x4E71, 0x4E75]);
    let far = words("beq done\nds.b 200\ndone: rts");
    assert_eq!(far[..2], [0x6700, 0x00CA]);
    // A branch to the next instruction has no short form.
    assert_eq!(words("bra next\nnext: rts"), [0x6000, 0x0002, 0x4E75]);
}

#[test]
fn symbols_expressions_and_local_labels() {
    let out = assemble(
        "base equ $FFFF8000\nfirst: move.w (base+2).w,d0\n.l: bra.s .l\n\
         second: move.w base+4,d1\n.l: bra.s .l\n dc.w (1<<4)|3, -1\n dc.b \"ab\",0\n even",
    )
    .unwrap();
    assert_eq!(out.symbols["second"], 6);
    assert_eq!(out.symbols["first.l"], 4);
    assert_eq!(&out.bytes[..4], [0x30, 0x38, 0x80, 0x02]);
    assert_eq!(out.bytes.len(), 20);
}

#[test]
fn a_number_alone_is_what_it_is_among_operators() {
    let alone = assemble(" dc.l 10,$1F,007,-5,%101").unwrap();
    let among = assemble(" dc.l (10),$1F+0,0+007,0-5,(%101)").unwrap();
    assert_eq!(alone.bytes, among.bytes);
    for wrong in [
        "",
        "$",
        "1F",
        "+5",
        "$+5",
        "$-5",
        "$1G",
        "99999999999999999999",
    ] {
        assert!(assemble(&format!(" dc.l {wrong},1")).is_err(), "`{wrong}`");
    }
}

#[test]
fn errors_carry_line_numbers() {
    for source in [
        "nop\nfoo d0",
        "nop\nmove.w nowhere,d0",
        "nop\naddq #9,d0",
        "x: nop\nx: nop",
        "nop\n moveq #200,d0",
    ] {
        assert_eq!(assemble(source).unwrap_err().line, 2, "{source}");
    }
}

#[test]
fn branches_beyond_32_kib_go_through_jumps() {
    let far = words("bra done\nbsr done\nbeq done\nds.b $8000\ndone: rts");
    // 6 + 6 + 8 bytes of branches, then the space.
    let target = 20 + 0x8000;
    assert_eq!(far[..3], [0x4EF9, 0, target]);
    assert_eq!(far[3..6], [0x4EB9, 0, target]);
    assert_eq!(far[6..10], [0x6606, 0x4EF9, 0, target]);
    let back = words("top: ds.b $8100\nbne top");
    assert_eq!(back[0x4080..], [0x6706, 0x4EF9, 0, 0]);
}

/// The growth of an earlier branch must not make a label further on look nearer
/// than it is: here, right behind the branch, where there is no short form.
#[test]
fn a_branch_stays_short_when_code_before_it_grows() {
    let out = words("beq far\nbne skip\nnop\nskip: rts\nds.b 200\nfar: rts");
    assert_eq!(out[..5], [0x6700, 0x00D0, 0x6602, 0x4E71, 0x4E75]);
}

/// The limits of the 8- and 16-bit displacements, which count from the word after
/// the opcode. A zero byte displacement means that a word one follows (M68000
/// Family Programmer's Reference Manual, `Bcc`).
#[test]
fn branches_are_as_short_as_their_distance_allows() {
    let forward = |space: usize| words(&format!("bra done\nds.b {space}\ndone: rts"));
    assert_eq!(forward(0)[..2], [0x6000, 0x0002]);
    assert_eq!(forward(2)[0], 0x6002);
    assert_eq!(forward(126)[0], 0x607E);
    assert_eq!(forward(128)[..2], [0x6000, 0x0082]);
    assert_eq!(forward(0x7FFC)[..2], [0x6000, 0x7FFE]);
    assert_eq!(forward(0x7FFE)[..3], [0x4EF9, 0, 0x8004]);
    let backward = |space: usize| {
        let out = words(&format!("top: ds.b {space}\nbra top"));
        out[space / 2..].to_vec()
    };
    assert_eq!(backward(0), [0x60FE]);
    assert_eq!(backward(126), [0x6080]);
    assert_eq!(backward(128), [0x6000, 0xFF7E]);
    assert_eq!(backward(0x7FFE), [0x6000, 0x8000]);
    assert_eq!(backward(0x8000), [0x4EF9, 0, 0]);
}

/// A branch over one that grows is pushed beyond its own limit, or not.
#[test]
fn a_branch_grows_with_what_it_jumps_over() {
    let over = |space: usize| {
        words(&format!(
            "beq done\nbeq other\nds.b {space}\ndone: rts\nds.b 200\nother: rts"
        ))
    };
    assert_eq!(over(122)[0], 0x677E);
    assert_eq!(over(124)[..2], [0x6700, 0x0082]);
}

/// Each of these branches is in reach until the one that it jumps over grows,
/// so they grow one in each pass.
#[test]
fn a_long_chain_of_branches_settles() {
    const LINKS: usize = 100;
    let mut source = String::new();
    for i in 0..LINKS {
        source.push_str(&format!("beq l{i}\n"));
        if let Some(before) = i.checked_sub(1) {
            source.push_str(&format!("ds.b 62\nl{before}: \n"));
        } else {
            source.push_str("ds.b 62\n");
        }
    }
    let last = LINKS - 1;
    source.push_str(&format!("ds.b 200\nl{last}: rts"));
    let out = assemble(&source).expect("it settles");
    // Every branch took the word form.
    assert_eq!(out.bytes.len(), LINKS * (4 + 62) + 200 + 2);
}

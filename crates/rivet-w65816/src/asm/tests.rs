use super::*;

fn bytes(source: &str) -> Vec<u8> {
    let output = assemble(source, false).expect("assembles");
    output.segments.into_iter().flat_map(|s| s.1).collect()
}

#[test]
fn every_addressing_shape_encodes() {
    let cases: &[(&str, &[u8])] = &[
        ("lda #$1234", &[0xA9, 0x34, 0x12]),
        (".a8\nlda #$12\n.a16", &[0xA9, 0x12]),
        ("ldx #5", &[0xA2, 5, 0]),
        ("lda.b $10", &[0xA5, 0x10]),
        ("lda.b $10,x", &[0xB5, 0x10]),
        ("ldx.b $10,y", &[0xB6, 0x10]),
        ("lda $1234", &[0xAD, 0x34, 0x12]),
        ("lda.w $1234,x", &[0xBD, 0x34, 0x12]),
        ("lda.w $1234,y", &[0xB9, 0x34, 0x12]),
        ("lda.l $7F1234", &[0xAF, 0x34, 0x12, 0x7F]),
        ("sta.l $7F1234,x", &[0x9F, 0x34, 0x12, 0x7F]),
        ("lda ($10)", &[0xB2, 0x10]),
        ("lda ($10,x)", &[0xA1, 0x10]),
        ("lda ($10),y", &[0xB1, 0x10]),
        ("lda [$10]", &[0xA7, 0x10]),
        ("lda [$10],y", &[0xB7, 0x10]),
        ("lda 3,s", &[0xA3, 3]),
        ("lda (3,s),y", &[0xB3, 3]),
        ("jmp $8000", &[0x4C, 0, 0x80]),
        ("jmp ($8000)", &[0x6C, 0, 0x80]),
        ("jmp ($8000,x)", &[0x7C, 0, 0x80]),
        ("jml $C01234", &[0x5C, 0x34, 0x12, 0xC0]),
        ("jml [$8000]", &[0xDC, 0, 0x80]),
        ("jsl $C01234", &[0x22, 0x34, 0x12, 0xC0]),
        ("mvn $C0,$7E", &[0x54, 0x7E, 0xC0]),
        ("asl a", &[0x0A]),
        ("inc", &[0x1A]),
        ("rep #$30", &[0xC2, 0x30]),
        ("pea #$7E7E", &[0xF4, 0x7E, 0x7E]),
    ];
    for (source, expected) in cases {
        assert_eq!(bytes(source), *expected, "{source}");
    }
}

#[test]
fn labels_constants_expressions_and_data() {
    let source = "
        base = $7E0000 + 4 * 2
        .org $C00000
        start: lda.l base
        @loop: bne @loop
        other:
        @loop: bra @loop
        .byte <base, >base, ^base
        .word start & $FFFF, other - start
        .long start
        .res 2
    ";
    assert_eq!(
        bytes(source),
        [
            0xAF, 8, 0, 0x7E, 0xD0, 0xFE, 0x80, 0xFE, 8, 0, 0x7E, 0, 0, 6, 0, 0, 0, 0xC0, 0, 0
        ]
    );
}

#[test]
fn far_jumps_become_an_inverted_branch_and_jmp() {
    let near = bytes("top: jeq top");
    assert_eq!(near, [0xF0, 0xFE]);
    let far = bytes("jeq end\n.res 200\nend:");
    assert_eq!(&far[..5], [0xD0, 3, 0x4C, 205, 0]);
    let always = bytes("jra end\n.res 200\nend:");
    assert_eq!(&always[..3], [0x4C, 203, 0]);
}

#[test]
fn a_number_alone_is_what_it_is_among_operators() {
    let alone = bytes(".long 10,$1F,007,-5,%101");
    let among = bytes(".long (10),$1F+0,0+007,0-5,(%101)");
    assert_eq!(alone, among);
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
        let source = format!(".long {wrong},1");
        assert!(assemble(&source, false).is_err(), "`{wrong}`");
    }
}

#[test]
fn errors_carry_the_line() {
    let error = assemble("nop\nfoo #1", false).unwrap_err();
    assert_eq!(error.line, 2);
    let error = assemble("nop\nnop\nbne nowhere", false).unwrap_err();
    assert_eq!(error.line, 3);
    assert!(assemble("bne far\n.res 300\nfar:", false).is_err());
    assert!(assemble("x:\nx:", false).is_err());
}

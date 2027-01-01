//! That a computed array is not a table of wrong numbers, wherever its arithmetic is, that
//! only what is taken of it counts, and that a program cannot make it take for ever.

use rivet_mir::Target;

use super::{logs, messages, try_compile};

/// Compiles, on every console.
fn fine(declarations: &str) {
    let source = format!("{declarations}\non start {{ }}");
    for target in [Target::Pc, Target::MegaDrive, Target::Snes] {
        if let Err(problems) = try_compile(&source, target) {
            panic!("{declarations}: {problems:#?}");
        }
    }
}

/// The array `value` of type `ty` is refused for what `wanted` says.
fn refused(declarations: &str, ty: &str, value: &str, wanted: &str) {
    let source = format!("{declarations}\nlet T: {ty} = {value};\non start {{ }}");
    let found = messages(&source);
    assert!(
        found.len() == 1 && found[0].contains(wanted),
        "{value}: {found:?}"
    );
}

/// The arguments of the calls that the compiler works out are in the branch that has them.
#[test]
fn a_mistake_in_a_call_that_is_not_taken_is_none() {
    fine(
        "let C: [color; 3] = [for i in 0..3 {
            if i == 0 { color(0, 0, 0) } else { color((255 / i) as u8, 0, 0) }
        }];
        let W: [wave; 3] = [for i in 0..3 { if i == 0 { wave(0, 2) } else { wave(6 / i, 64 / i) } }];
        let W2: [wave; 3] = [for i in 0..3 { if i == 0 { wave(0, 2) } else { wave(1, i * 10) } }];
        let S: [spotlight; 3] = [for i in 0..3 {
            if i == 0 { spotlight(1, 1) } else { spotlight(20 / i, 40 / i) }
        }];
        let G: [gradient; 3] = [for i in 0..3 {
            if i == 0 { gradient(0, color(0, 0, 0)) }
            else { gradient(0, color(0, 0, 0), 100 / i, color((200 / i) as u8, 0, 0)) }
        }];
        let M: [u8; 3] = [for i in 0..3 {
            if i == 0 { 0 } else { match i { (2 / i) => 1, _ => 2 } }
        }];",
    );
    let three = "[color; 3]";
    let value = "[for i in 0..3 { color((255 / i) as u8, 0, 0) }]";
    refused("", three, value, "divides by zero");
    let value = "[for i in 0..3 { wave(1, i * 10) }]";
    refused("", "[wave; 3]", value, "this goes from 2 to 1024");
    let value = "[for i in 0..3 { match i { (2 / i) => 1, _ => 2 } }]";
    refused("", "[u8; 3]", value, "divides by zero");
}

/// Also the `let`s of blocks in the element are seen by such calls.
#[test]
fn a_call_sees_the_names_where_it_is() {
    let declarations = "let C: [color; 2] = [for i in 0..2 {
        if i < 5 { let red = i as u8 * 100; color(red, 0, 0) } else { color(0, 0, 0) }
    }];
    let D: [color; 2] = [color(0, 0, 0), color(100, 0, 0)];";
    assert_eq!(logs(declarations, "log((C[1] == D[1]) as i32);"), [1]);
}

/// Sheets of one palette are named by their first cell, which is not what `tiles` hold.
#[test]
fn a_computed_array_chooses_between_sheets() {
    let sheets = "let A = tiles(\"a.png\"); let B = tiles(\"a.png\");";
    let typed = "let T: [tiles; 4] = [A, B, A, B];";
    for value in [
        "[for i in 0..4 { if i % 2 == 0 { A } else { B } }]",
        "[for i in 0..4 { match i % 2 { 0 => A, _ => B } }]",
        "[for i in 0..4 { let s: tiles = if i % 2 == 0 { A } else { B }; s }]",
        "[for i in 0..4 { if i % 2 == 0 { let s: tiles = A; s } else if i > 0 { { B } } else { A } }]",
        "[for i in 0..4 { let a: tiles = A; let b: tiles = B; if i % 2 == 0 { a } else { b } }]",
    ] {
        let data = |declaration: &str| {
            let source =
                format!("on start {{ let mut s: tiles = T[1]; }}\n{sheets}\n{declaration}");
            let program = try_compile(&source, Target::MegaDrive);
            let program = program.unwrap_or_else(|problems| panic!("{value}: {problems:#?}"));
            format!("{:?}", program.tables)
        };
        assert_eq!(data(&format!("let T: [tiles; 4] = {value};")), data(typed));
    }
}

#[test]
fn the_range_is_exact() {
    let four = "[i16; 4]";
    let value = "[for i in 0..256 * 256 + 4 { i }]";
    refused("", four, value, "does not fit in `i16`");
    let value = "[for i in 0..4 + 1 / 0 { i }]";
    refused("", four, value, "divides by zero");
    let value = "[for i in (100 / (2 - 2))..4 { i }]";
    refused("", four, value, "divides by zero");
    let value = "[for i in -(-32767 - 1)..4 { i }]";
    refused("", four, value, "does not fit in `i16`");
}

#[test]
fn the_smallest_number_has_no_opposite() {
    for (ty, value) in [
        ("i16", "[for i in -32768..-32766 { i.abs() }]"),
        ("i32", "[for i in 0..2 { (-2147483647 as i32 - 1).abs() }]"),
    ] {
        let message = format!("does not fit in `{ty}`");
        refused("", &format!("[{ty}; 2]"), value, &message);
    }
    let value = "[for i in 0..2 { (i as fix - 32767.0 - 1.0).abs() }]";
    refused("", "[fix; 2]", value, "does not fit in `fix`");
    let declarations = "let A: [i16; 2] = [for i in -32767..-32765 { i.abs() }];";
    assert_eq!(logs(declarations, "log(A[0] as i32);"), [32767]);
}

#[test]
fn vectors_are_exact() {
    let messages = |value: &str| {
        let source = format!("let T: [vec; 2] = {value};\non start {{ }}");
        let found = try_compile(&source, Target::Pc3d).map(|_| Vec::new());
        let found: Vec<_> = found.unwrap_or_else(|problems| problems);
        found.into_iter().map(|p| p.message).collect::<Vec<_>>()
    };
    let big = "vec(30000.0, 0.0, 0.0)";
    for value in [
        format!("[for i in 0..2 {{ {big} + {big} }}]"),
        format!("[for i in 0..2 {{ vec(0.0, 0.0, 0.0) - {big} - {big} }}]"),
        "[for i in 0..2 { vec(0.0, 300.0, 0.0) * 300.0 }]".into(),
        "[for i in 0..2 { -vec(0.0, 0.0, -32767.0 - 1.0) }]".into(),
    ] {
        let found = messages(&value);
        let wanted = found.len() == 1 && found[0].contains("does not fit in `fix`");
        assert!(wanted, "{value}: {found:?}");
    }
    let value = "[for i in 0..2 { -vec(1.0, i as fix, 0.0) * 2.0 }]";
    assert_eq!(messages(value), [""; 0]);
}

#[test]
fn cells_are_exact() {
    let sheets = "let A = tiles(\"a.png\");";
    for value in [
        "[for i in 0..2 { A + (60000 as u16) + (60000 as u16) }]",
        "[for i in 0..2 { A - 30000 }]",
        "[for i in 0..2 { A + (70000 as i32) }]",
        "[for i in 0..2 { A.at(-30000) }]",
    ] {
        refused(sheets, "[tile; 2]", value, "does not fit in `tile`");
    }
    // The font and other pictures are before the sheet, so a little way back is a cell.
    fine(&format!(
        "{sheets}\nlet T: [tile; 2] = [for i in 0..2 {{ A.at(i - 1) + i + 3 - 2 }}];"
    ));
}

/// One call makes hundreds of lines, so the lines count and not the call.
#[test]
fn lines_are_work() {
    for (ty, call) in [
        ("spotlight", "spotlight(255, 255)"),
        ("wave", "wave(3, 1024)"),
        (
            "gradient",
            "gradient(0, color(0, 0, 0), 1023, color(255, 0, 0))",
        ),
    ] {
        let table = format!("[for i in 0..16384 {{ {call} }}]");
        let ty = format!("[{ty}; 16384]");
        refused("", &ty, &table, "take more than");
    }
    fine("let S: [spotlight; 256] = [for i in 0..256 { spotlight(40, 52) }];");
}

/// A gradient mixes red, green and blue, which only constants still have.
#[test]
fn a_gradient_does_not_take_a_hidden_constant() {
    let white = "let WHITE = color(255, 255, 255);";
    let two = "[gradient; 2]";
    for value in [
        "[for i in 0..2 { let WHITE = color(0, 0, 0); gradient(0, WHITE, 3, WHITE) }]",
        "[for i in 0..2 { let black = color(0, 0, 0); gradient(0, black, 3, black) }]",
        "[for i in 0..2 { if i == 0 { let WHITE = color(0, 0, 0); gradient(0, WHITE) } else { gradient(0, WHITE) } }]",
        "[for WHITE in 0..2 { gradient(0, WHITE) }]",
    ] {
        let source = format!("{white}\nlet T: {two} = {value};\non start {{ }}");
        let found = messages(&source);
        let wanted = |m: &String| m.contains("cannot mix") || m.contains("expected `color`");
        assert!(found.len() == 1 && wanted(&found[0]), "{value}: {found:?}");
    }
    // A function's own names are in front of constants in the same way.
    let source = format!(
        "{white}\non start {{ let WHITE = color(0, 0, 0); screen.gradient(gradient(0, WHITE), 0); }}"
    );
    let found = messages(&source);
    assert!(found[0].contains("known when"), "{found:?}");
    fine(&format!(
        "{white}\nlet T: {two} = [for i in 0..2 {{ gradient(0, WHITE, 3 + i, WHITE) }}];"
    ));
}

/// Getting one field of a struct goes through all of them.
#[test]
fn the_fields_of_a_large_struct_are_work() {
    let fields: String = (0..2000).map(|n| format!("f{n}: u8, ")).collect();
    let declarations = format!("struct S {{ {fields} }}\nlet TAB: [S; 1] = [S {{ f9: 1 }}];");
    let value = "[for i in 0..16384 { TAB[0].f1999 + TAB[0].f9 + TAB[0].f9 }]";
    refused(&declarations, "[u8; 16384]", value, "take more than");
    let arrays: String = (0..2000).map(|n| format!("f{n}: [u8; 1], ")).collect();
    let declarations = format!("struct S {{ {arrays} }}\nlet mut s = S {{}};");
    let value = "[for i in 0..16384 { s.f1999.len() + s.f1999.len() + s.f1999.len() }]";
    refused(&declarations, "[u16; 16384]", value, "take more than");
}

//! Arrays of structs: on each machine they are what the interpreter and a PC make of them.

use super::SHOW;

const LOG: &str = "fn show(value: i32) { log(value); }";

fn source(shown: &str) -> String {
    format!(
        "{shown}
        enum Kind {{ Free, Crate, Gate }}
        struct Place {{ x: i16, y: fix = 1.5 }}
        struct Block {{ kind: Kind, at: Place, home: Place = Place {{ x: -7 }}, n: i32 = 100000, on: bool, c: u8 = 200 }}
        let mut blocks: [Block; 6] = [Block {{}}; 6];
        let mut named: [Place; Kind] = [Gate: Place {{ x: 300 }}, _: Place {{ y: -0.5 }}];
        let WAYS: [Place; 3] = [Place {{ x: 11 }}, Place {{ x: -12, y: 0.25 }}, Place {{ y: 8.0 }}];
        let mut turn: u8 = 0;
        fn next() -> u8 {{ turn += 1; turn }}
        fn sum(i: u8) -> i32 {{
            let b = blocks[i];
            b.n * 2 + (b.at.x - b.home.x) as i32 + (b.at.y * 8.0 - b.home.y) as i32 + b.kind as i32
                + b.on as i32 + b.c as i32
        }}
        on start {{
            for i in 0..blocks.len() as u8 {{
                blocks[i].at = WAYS[i % 3];
                blocks[i].n -= i as i32 * 77777;
                blocks[i].c += i * 20;
                if i & 1 == 1 {{ blocks[i].kind = Kind::Gate; blocks[i].on = true; }}
                show(sum(i));
            }}
            blocks[next()].at.x += 1000; show(blocks[1].at.x as i32);
            blocks[next() + 1] = Block {{ at: blocks[1].at, n: blocks[3].n, kind: Kind::Crate }}; show(sum(3));
            let mut kept = blocks[next()]; kept.home = kept.at; kept.at = Place {{ x: kept.home.x, y: named[Kind::Free].y }};
            blocks[0] = kept; blocks[4] = blocks[turn - 3]; show(sum(4));
            for kind in Kind {{ named[kind].x -= kind as i16; show(named[kind].x as i32); }}
            show(turn as i32);
        }}"
    )
}

#[test]
fn arrays_of_structs_are_the_same() {
    super::same_everywhere(&source(SHOW), 60, |_| rivet_machine::Pad(0));
}

#[test]
fn arrays_of_structs_are_the_same_in_space() {
    super::space::as_interpreted(&source(LOG), 3);
}

/// A `vec` is three numbers, each with an array of its own, also in a struct.
#[test]
fn places_in_structs_are_the_same_in_space() {
    let source = "
        struct Body { at: vec = vec(1.0, 2.0, 3.0), goes: vec, n: u8 = 5 }
        struct Pair { a: Body, b: Body = Body { n: 9 } }
        let mut pairs: [Pair; 3] = [Pair {}; 3];
        let WAYS: [Body; 2] = [Body { goes: vec(0.5, 0.0, -0.5) }, Body { n: 1 }];
        fn show(v: vec) { log((v.x * 4.0) as i32); log((v.y * 4.0) as i32); log((v.z * 4.0) as i32); }
        on start {
            let mut i: u8 = 0;
            while i < 3 {
                pairs[i].a = WAYS[i & 1];
                pairs[i].a.at.y += i as fix;
                pairs[i].b.goes = pairs[i].a.at * 2.0;
                i += 1;
            }
            let mut p = pairs[2];
            p.a = Body { at: vec(p.a.at.z, p.a.at.x, p.a.at.y), goes: p.a.at, n: p.b.n };
            show(p.a.at); show(p.a.goes); show(p.b.goes); log(p.a.n as i32);
            pairs[1].a.at = vec(pairs[1].a.at.y, pairs[1].a.at.x, WAYS[p.a.n - 9].goes.x);
            show(pairs[1].a.at); show(WAYS[0].goes); log(WAYS[1].at.z as i32);
        }";
    super::space::as_interpreted(source, 3);
}

/// Writing a `vec` changes what the index is made of, also where it is all that a struct has.
#[test]
fn an_index_from_what_is_written_stays() {
    let source = "
        struct P { at: vec }
        struct Q { p: P }
        let mut ps: [P; 3] = [P {}; 3];
        let mut qs: [Q; 3] = [Q {}; 3];
        fn show(v: vec) { log((v.x * 100.0 + v.y * 10.0 + v.z) as i32); }
        on start {
            ps[ps[0].at.x as u16] = P { at: vec(2.0, 5.0, 6.0) };
            qs[qs[0].p.at.x as u16] = Q { p: P { at: vec(1.0, 7.0, 8.0) } };
            qs[qs[0].p.at.x as u16 - 1].p = P { at: vec(2.0, 3.0, 4.0) };
            for i in 0..3 { show(ps[i].at); show(qs[i].p.at); }
        }";
    let wanted = [256, 234, 0, 0, 0, 0];
    assert_eq!(
        super::space::interpreted(source, rivet_project::Target::Pc3d, 3),
        wanted
    );
    super::space::as_interpreted(source, 3);
}

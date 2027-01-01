//! Computed arrays: each machine holds the elements that the compiler worked out.

use super::SHOW;

const LOG: &str = "fn show(value: i32) { log(value); }";

fn source(shown: &str) -> String {
    format!(
        "{shown}
        let BITS: [u16; 16] = [for i in 0..16 {{ 1 << i }}];
        let OVER: [fix; 20] = [for n in 0..20 {{ if n == 0 {{ 256.0 }} else {{ 256.0 / n as fix }} }}];
        let BACK: [i16; 9] = [for i in -4..=4 {{ let square = i * i; if i < 0 {{ -square }} else {{ square }} }}];
        struct Block {{ x: i16, deep: i32 }}
        let BLOCKS: [Block; 4] = [for i in 0..4 {{ Block {{ x: 16 * i, deep: BITS[i + 12] as i32 * 3 }} }}];
        let mut moving: [Block; 4] = [for i in 0..4 {{ Block {{ x: BACK[i], deep: 0 }} }}];
        let mut left: [u8; 5] = [for i in 0..5 {{ (32640 / (168 + i as i32 * 10)) as u8 }}];
        on start {{
            for i in 0..16 {{ show(BITS[i] as i32); }}
            for i in 0..20 {{ show((OVER[i] * 256.0) as i32); }}
            for i in 0..9 {{ show(BACK[i] as i32); }}
            for i in 0..4 {{ show(BLOCKS[i].x as i32); show(BLOCKS[i].deep); show(moving[i].x as i32); }}
            for i in 0..5 {{ left[i] -= 1; show(left[i] as i32); }}
        }}"
    )
}

#[test]
fn computed_arrays_are_the_same() {
    super::same_everywhere(&source(SHOW), 60, |_| rivet_machine::Pad(0));
}

#[test]
fn computed_arrays_are_the_same_in_space() {
    super::space::as_interpreted(&source(LOG), 3);
}

//! Programs of plain Rivet. What they compute goes to `show`, a function that `shown`
//! declares: 2D projects write the numbers on a playfield, 3D projects log them.

pub fn arithmetic(shown: &str) -> String {
    format!(
        "{shown}
        let mut a: fix = 3.75; let mut b: fix = -1.3; let mut n: i32 = -100007;
        let mut s: i16 = -7; let mut u: u16 = 50000; let mut c: u8 = 200;
        let T: [i16; 4] = [5, -6, 700, -8000];
        on start {{
            bits(a * b); bits(a / b); bits(b / a); bits(a + b); bits(-a - b); bits(a * 0.1);
            show(n / 7); show(n % 7); show(n * 31); show(n >> 3); show(n << 2);
            show((s / 2) as i32); show((s % 3) as i32); show((s >> 1) as i32); show((s * s) as i32);
            show((u / 7) as i32); show((u % 7) as i32); show((u + 20000) as i32); show((u >> 5) as i32);
            show((c + 100) as i32); show((c / 9) as i32); show((c ^ 0x55) as i32);
            show(s as u16 as i32); show(c as i16 as i32); show(u as i16 as i32); show(b as i32);
            show((a > b) as i32); show((s < 3) as i32); show((u > 3) as i32); show((n >= -100007) as i32);
            for i in 0..4 {{ show(T[i] as i32); }}
            bits(sin(20)); bits(cos(100)); show(random(1000) as i32); show(random(7) as i32);
            show(n.abs()); show(s.max(-3) as i32); show(a.min(1.5) as i32); show((1 / s.max(0)) as i32);
        }}"
    )
}

pub fn entities_and_events(shown: &str) -> String {
    format!(
        "{shown}
        struct Hp {{ n: i32 = 3, step: fix = 0.5 }} struct Marked;
        struct Spot {{ x: fix, y: fix }}
        let mut sum: i32 = 0;
        fn gone(n: i32, by: u8);
        on gone(n, by) {{ sum += n * by as i32; }}
        on gone(n, by) {{ sum += 1; }}
        on start {{
            for i in 0..40 {{ spawn(Hp {{ n: i as i32 * 3 }}, Spot {{ x: i as fix, y: 0.0 }}); }}
            for (e: Entity, h: mut Hp) {{
                if h.n % 2 == 0 {{ e.add(Marked); }}
                if h.n % 5 == 0 {{ gone(h.n, 3); e.despawn(); }}
                h.step *= 1.5;
            }}
            show(sum);
            let mut n: i32 = 0;
            for (Hp, Marked) {{ n += 1; }} show(n); n = 0;
            for (h: Hp, p: Spot, !Marked) {{ n += h.n + (p.x * h.step) as i32; }} show(n); n = 0;
            for i in 0..20 {{ if spawn(Marked) != none {{ n += 1; }} }}
            for (Marked) {{ n += 100; }} show(n);
        }}"
    )
}

pub fn shifts_and_products(shown: &str) -> String {
    // Shift counts and widths that the backends have short ways for, summed up
    // over values from the whole range.
    let shifts: String = (1..16)
        .map(|n| {
            format!(
                "sum = 0; for i in 0..200 {{ s = i * 331;
                    sum = sum * 3 + (s >> {n}) as i32 + ((s >> {n}) as u8) as i32
                        + ((s as u16 >> {n}) as u8) as i32; }} show(sum);"
            )
        })
        .collect();
    format!(
        "{shown}
        let mut s: i16 = 0; let mut sum: i32 = 0;
        let mut a: [u8; 4] = [0, 1, 200, 255]; let mut b: [u8; 4] = [255, 128, 3, 0];
        let mut out: [u8; 4] = [7; 4];
        on start {{
            {shifts}
            for i in 0..4 {{
                let p = a[i]; let q = b[3 - i];
                show((p as u16 * q as u16) as i32); show((p as i16 * q as i16) as i32);
                show((p * q) as i32);
                out[i] = ((p as u16 * q as u16 + 999) >> 8) as u8;
                out[3 - i] = (out[i] as i16 - 300) as u8;
            }}
            for i in 0..4 {{ show(out[i] as i32); }}
        }}"
    )
}

pub fn sines_and_short_functions(shown: &str) -> String {
    // The consoles have no call for these functions, and do what is in them on the spot.
    format!(
        "{shown}
        let T: [i16; 4] = [5, -6, 700, -8000];
        let mut way: [i16; 4] = [3, -40, 500, -32768]; let mut n: u8 = 0;
        fn at(i: u16) -> i16 {{ way[i] }}
        fn near(i: u16, far: i16) -> bool {{ i < 4 && (at(i) - T[i]).abs() < far }}
        fn mixed(a: i32, b: fix, c: u8) -> i32 {{ (b * a as fix) as i32 + (c / 3) as i32 - (a >> 3) }}
        fn next(a: u8) -> u8 {{ a + 100 }}
        on start {{
            let mut sum: i32 = 0;
            for i in 0..256 {{
                n = next(n);
                sum = sum * 3 + sin_times(i as u8, 3) as i32 + cos_times(n, at(i as u16 & 3)) as i32;
                if near(i as u16 & 7, 200) {{ sum += mixed(sum, sin(n), n); }}
                way[i & 3] += sin_times(n, i * 90);
                if i & 31 == 31 {{ show(sum); }}
            }}
            show(mixed(-1000, cos(77), next(200)));
        }}"
    )
}

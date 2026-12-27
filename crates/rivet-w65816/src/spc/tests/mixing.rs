//! Priorities of effects and the volumes of a game, in the driver as in the library.

use super::{PLUCK, plays_the_same};

#[test]
fn effects_make_room_and_volumes_hold_as_in_the_library() {
    let sounds = format!(
        "{PLUCK}
        sound LOW {{ instrument: lead, priority: 0, speed: 9, notes: \"C3 - -\" }}
        sound PLAIN {{ instrument: bell, speed: 14, decay: 1, notes: \"C4 - -\" }}
        sound HIGH {{ instrument: flute, priority: 3, volume: 15, speed: 20, notes: \"C5 - -\" }}
        sound QUIET {{ instrument: organ, priority: 2, volume: 3, speed: 30, notes: \"C6\" }}
        music SONG {{ speed: 7,
            track {{ instrument: strings, vibrato: 9, notes: \"A3 - - - C4 . - E4\" }}
            track {{ volume: 7, notes: \"PLUCK . - PLUCK -\" }}
            track {{ instrument: harp, decay: 2, notes: \"C2 - - - - -\" }}
            track {{ instrument: noise, volume: 14, notes: \"C4 . C4 -\" }} }}"
    );
    // Every effect meets every other on both voices, while the volumes go round all
    // their values, past 15 too, each of its own.
    let code = "
        on start { set_music_volume(0); play_music(SONG); set_effect_volume(12); }
        system effects {
            let now = screen.ticks;
            if now % 7 == 1 { play(LOW); }
            if now % 11 == 2 { play(PLAIN); }
            if now % 29 == 3 { play(HIGH); }
            if now % 23 == 4 { play(QUIET); }
            if now % 5 == 0 { play(LOW); play(PLAIN); }
        }
        system volumes {
            let now = screen.ticks;
            if now % 13 == 5 { set_music_volume((now / 13 % 19) as u8); }
            if now % 17 == 6 { set_effect_volume((15 - now / 17 % 16) as u8); }
        }";
    let cycles = plays_the_same(&sounds, code, 1500);
    println!("at most {cycles} cycles for a tick");
    // Far from the 20 ms that the counter of the timer holds.
    assert!(cycles < 7000, "{cycles} cycles for a tick");
}

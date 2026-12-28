//! The ride in the mine cart on the consoles. How it is won is told by the game's own tests, in
//! `cart.rv`.

use rivet_machine::Pad;
use rivet_project::Target;

use super::{is_dark, opens_with};

/// The cart moves in every frame, so two pictures alike are a frame that came too late.
#[test]
fn the_consoles_keep_up_with_the_cart() {
    let opening = "trade_seats(); show_shaft(); ride.helped = true; ride_part(2);
        fade_out(); ride.on = false; wait(30000);";
    for target in [Target::MegaDrive, Target::Snes] {
        let mut machine = opens_with(target, opening, "");
        let mut before = Vec::new();
        let (mut seen, mut late) = (0, 0);
        for _ in 0..2600 {
            machine.step([Pad(0); 2]).expect("it runs");
            if !is_dark(machine.as_ref()) {
                seen += 1;
                late += i32::from(machine.picture() == before);
            }
            before = machine.picture().to_vec();
        }
        assert!(seen > 2300, "{}: only {seen} frames", target.title());
        assert_eq!(late, 0, "{} stumbles", target.title());
    }
}

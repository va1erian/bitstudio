//! Whoever falls before a boss can try again at once, as strong as before the first blow.

use rivet_machine::{Button, Machine, Pad};
use rivet_project::Target;

use super::opens_with;

/// Taps a button until the game logs something, and returns that.
fn tap_until_told(machine: &mut dyn Machine, button: Button) -> Vec<String> {
    for frame in 0..6000 {
        let mut pad = Pad(0);
        pad.set(button, frame % 8 < 3);
        machine.step_unseen([pad, Pad(0)]).expect("it runs");
        let told = machine.take_log();
        if !told.is_empty() {
            return told;
        }
    }
    panic!("nothing happens");
}

/// Logs how strong the party is as each fight begins, and a word when everybody has fallen.
const LOGGED: &str = "
    let mut begun: bool = false;
    let mut fell: bool = false;
    system tell_strength {
        let begins = view == View::Fight && fight_now.round == 0;
        if begins && !begun {
            for i in 0..2 { log(hero.hp[i] as i32); log(hero.mp[i] as i32); }
            log(bag[Item::Herb] as i32);
            log(embers.pool as i32);
        }
        begun = begins;
        if view == View::Fight && standing() == 0 && !fell { log(-1); }
        fell = standing() == 0;
    }";

#[test]
fn a_beaten_party_can_try_again() {
    let opening = "enter_area(Area::Village, 21, 17, Dir::Up);
        lights_on();
        hero.hp[0] = 2;
        hero.hp[1] = 3;
        hero.mp[1] = 4;
        bag[Item::Herb] = 2;
        embers.next = -2;
        log(boss(Group::Vail) as i32);";
    let mut pc = opens_with(Target::Pc, opening, LOGGED);
    let first = tap_until_told(pc.as_mut(), Button::A);
    assert_eq!(first[0], "2");
    assert_eq!(first[4..], ["2", "-2"]);
    // It strikes and falls. A says yes, and it is as strong as it was.
    assert_eq!(tap_until_told(pc.as_mut(), Button::A), ["-1"]);
    let again = tap_until_told(pc.as_mut(), Button::A);
    assert_eq!(first, again);
    // B says no, and the fight is lost.
    assert_eq!(tap_until_told(pc.as_mut(), Button::A), ["-1"]);
    assert_eq!(tap_until_told(pc.as_mut(), Button::B), ["0"]);
}

/// Whoever comes back to one of the two last hosts without anything that heals gets some, and
/// whoever has enough keeps it.
#[test]
fn a_host_pours_for_whoever_comes_back() {
    for scene in ["madam_waits()", "set(Flag::VailHasWon); mister_vail()"] {
        for (had, has) in [(0, "3"), (5, "5")] {
            let opening = format!(
                "enter_area(Area::Village, 21, 17, Dir::Up);
                lights_on();
                bag[Item::Tonic] = {had};
                {scene};"
            );
            let logged = "
                let mut begun: bool = false;
                system tell_tonics if view == View::Fight && !begun {
                    begun = true;
                    log(bag[Item::Tonic] as i32);
                }";
            let mut pc = opens_with(Target::Pc, &opening, logged);
            assert_eq!(tap_until_told(pc.as_mut(), Button::A), [has], "{scene}");
        }
    }
}

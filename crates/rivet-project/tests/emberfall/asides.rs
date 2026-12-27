//! What a player may do otherwise than the story expects, and still gets to its end.

use super::run::Run;

/// Finn is refused at his house. The king sends for him when there is a boat to row.
#[test]
fn whoever_refuses_finn_gets_him_with_the_boat() {
    let mut run = Run::new();
    run.refuses_finn = true;
    run.play(true);
}

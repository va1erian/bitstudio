//! The chess of `examples/chess`: its rules, against the known numbers of
//! positions, and its player, against problems with one solution.

mod common;

use common::machine;
use rivet_machine::{Pad, script::Script};
use rivet_project::{Project, Target, Unsaved};

/// The files that know chess. They need nothing of the screen.
const CHESS: &str = concat!(
    include_str!("../../../examples/chess/src/rules.rv"),
    include_str!("../../../examples/chess/src/moves.rv"),
    include_str!("../../../examples/chess/src/values.rv"),
    include_str!("../../../examples/chess/src/search.rv"),
);

/// Runs `source` on the PC, which stops at any wrong index, until it has logged
/// `lines` lines.
fn logged(source: &str, lines: usize) -> Vec<String> {
    let mut machine = machine(&format!("{CHESS}\n{source}"), &Unsaved::new(), Target::Pc);
    let mut log = Vec::new();
    for _ in 0..60_000 {
        machine.step([Pad(0); 2]).expect("it runs");
        log.extend(machine.take_log());
        if log.len() >= lines {
            return log;
        }
    }
    panic!("only {log:?}");
}

/// Counts the positions after `depth` moves. Every one of them must be taken
/// back without a trace, and every short cut agree with the long way.
const COUNT: &str = "
fn count(depth: u16) -> i32 {
    let mut found = 0 as i32;
    let mut turns = 0;
    moves_end = 0; ply = 0;
    list_from[0] = 0; list_next[0] = 0; checked[0] = in_check();
    find_moves(true);
    list_end[0] = moves_end;
    loop {
        if list_next[ply] == list_end[ply] {
            if ply == 0 { return found; }
            moves_end = list_from[ply];
            ply -= 1;
            take_back();
        } else {
            let i = list_next[ply];
            list_next[ply] = i + 1;
            make(move_from[i], move_to[i], move_kind[i]);
            let safe = is_safe(checked[ply]);
            if safe == attacked(king_at[(side ^ BLACK) >> 3], side) { log(-1); }
            if safe {
                if ply + 1 == depth {
                    found += 1;
                    take_back();
                } else {
                    ply += 1;
                    checked[ply] = gives_check();
                    if checked[ply] != in_check() { log(-2); }
                    let counted = score;
                    count_score();
                    if counted != score { log(-3); }
                    list_from[ply] = moves_end;
                    list_next[ply] = moves_end;
                    find_moves(true);
                    list_end[ply] = moves_end;
                }
            } else {
                take_back();
            }
            turns += 1;
            if turns == 500 { turns = 0; wait(1); }
        }
    }
    0
}";

/// The numbers are those of <https://www.chessprogramming.org/Perft_Results>.
#[test]
fn every_position_has_the_right_number_of_moves() {
    let source = format!(
        "{COUNT}
        on start {{
            make_lines();
            value_pieces(5);
            set_up(OPENING);
            log(count(1)); log(count(2)); log(count(3)); log(count(4));
            set_up(\"r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -\");
            log(count(1)); log(count(2)); log(count(3));
            set_up(\"8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -\");
            log(count(1)); log(count(2)); log(count(3)); log(count(4));
            set_up(\"r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq -\");
            log(count(1)); log(count(2)); log(count(3));
            set_up(\"rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -\");
            log(count(1)); log(count(2)); log(count(3));
        }}"
    );
    let expected = [
        20, 400, 8902, 197_281, 48, 2039, 97_862, 14, 191, 2812, 43_238, 6, 264, 9467, 44, 1486,
        62_379,
    ];
    assert_eq!(
        logged(&source, expected.len()),
        expected.map(|n: i32| n.to_string())
    );
}

/// The move that the player chooses, as `from to`.
fn choice(position: &str, depth: u16) -> String {
    let source = format!(
        "on start {{
            make_lines();
            value_pieces(0);
            set_up(\"{position}\");
            value_kings(0);
            think({depth}, 60000);
            log(chosen_from as i32); log(chosen_to as i32); log(chosen_value as i32);
        }}"
    );
    let log = logged(&source, 3);
    let name = |square: &str| {
        let square: u8 = square.parse().expect("a square");
        format!("{}{}", char::from(b'a' + (square & 7)), (square >> 4) + 1)
    };
    format!("{}{} {}", name(&log[0]), name(&log[1]), log[2])
}

#[test]
fn the_player_finds_what_is_there() {
    // Mate in one, on the back rank.
    assert_eq!(choice("6k1/5ppp/8/8/8/8/5PPP/R5K1 w - -", 2), "a1a8 29999");
    // Mate in two: one rook takes the seventh rank, and the other the last.
    assert!(choice("7k/8/8/8/8/8/R7/1R4K1 w - -", 4).ends_with(" 29997"));
    // Black takes a queen that nobody guards.
    assert!(choice("4k3/8/8/3q4/8/8/8/3QK3 b - -", 3).starts_with("d5d1"));
    // A pawn that is guarded is no prey for a queen.
    assert!(!choice("4k3/2p5/3p4/8/8/8/3Q4/4K3 w - -", 1).starts_with("d2d6"));
    // The knight attacks king and queen at once.
    assert!(choice("q3k3/8/8/3N4/8/8/8/4K3 w - -", 3).starts_with("d5c7"));
}

/// How a game stands after the moves, given as squares `from, to`.
fn outcome(position: &str, quiet: u8, moves: &[[u8; 2]]) -> i32 {
    let moves: String = moves
        .iter()
        .map(|[from, to]| format!("make({from}, {to}, PLAIN); made = 0; remember();"))
        .collect();
    let source = format!(
        "on start {{
            make_lines();
            value_pieces(0);
            set_up(\"{position}\");
            quiet = {quiet};
            remember();
            {moves}
            find_allowed();
            log(outcome() as i32);
        }}"
    );
    logged(&source, 1)[0].parse().expect("a number")
}

#[test]
fn games_end_when_they_should() {
    let [none, mate, stalemate, fifty, repeated, bare] = [0, 1, 2, 3, 4, 5];
    assert_eq!(outcome("7k/5Q2/6K1/8/8/8/8/8 b - -", 0, &[]), stalemate);
    assert_eq!(outcome("7k/6Q1/6K1/8/8/8/8/8 b - -", 0, &[]), mate);
    // Mate counts before the fifty moves.
    assert_eq!(outcome("7k/6Q1/6K1/8/8/8/8/8 b - -", 100, &[]), mate);
    let rook = "4k3/8/8/8/8/8/8/R3K3 w - -";
    assert_eq!(outcome(rook, 99, &[]), none);
    assert_eq!(outcome(rook, 99, &[[0, 1]]), fifty);
    assert_eq!(outcome("4k3/8/8/8/8/8/8/4KB2 w - -", 0, &[]), bare);
    assert_eq!(outcome("4k3/8/8/8/8/8/P7/4K3 w - -", 0, &[]), none);
    // Rook and king go away and back: the third time is a draw, not the second.
    let round = [[0, 1], [116, 117], [1, 0], [117, 116]];
    assert_eq!(outcome(rook, 0, &round), none);
    assert_eq!(outcome(rook, 0, &[round, round].concat()), repeated);
}

/// The pixels in the blue that marks the last move.
fn marked(picture: &[u8]) -> usize {
    let blue = |p: &&[u8]| p[0] < 130 && (90..170).contains(&p[1]) && p[2] > 180;
    picture.chunks(4).filter(blue).count()
}

/// Starts a game, moves the king's pawn, and waits for the answer.
fn begins(target: Target) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/chess");
    let game = Project::open(root)
        .expect("a manifest")
        .build(target)
        .expect("it builds");
    let mut machine = game.machine().expect("it loads");
    // The Super Nintendo shows nothing until it has all sounds, for more than two seconds.
    let pads = "190 1 start\n195 1 none\n540 1 a\n545 1 none\n560 1 up\n565 1 none
        580 1 up\n585 1 none\n600 1 a\n605 1 none";
    let pads = Script::parse(pads).expect("a script");
    let mut moves = Vec::new();
    let mut before = 0;
    for frame in 0..1540 {
        machine.step(pads.pads(frame)).expect("it runs");
        // The black pieces have a little of that blue too.
        let now = marked(machine.picture());
        if frame > 540 && now.abs_diff(before) > 100 {
            moves.push(frame);
        }
        before = now;
    }
    let [own, answer] = moves[..] else {
        panic!("{moves:?} on {}", target.title())
    };
    assert!(own < answer, "{moves:?}");
}

#[test]
fn a_game_begins_on_the_pc() {
    begins(Target::Pc);
}

#[test]
fn a_game_begins_on_the_mega_drive() {
    begins(Target::MegaDrive);
}

#[test]
fn a_game_begins_on_the_super_nintendo() {
    begins(Target::Snes);
}

/// How loud a game is around every thousandth of a second, with pads that turn the
/// camera for a while, or not; and how many pictures it showed meanwhile.
fn loudness(target: Target, turns: bool) -> (Vec<f32>, usize) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/chess");
    let project = Project::open(root).expect("a manifest");
    let game = project.build(target).expect("it builds");
    let mut machine = game.machine().expect("it loads");
    let pads = "150 1 start\n155 1 none\n500 1 c+left\n1100 1 none";
    let pads = Script::parse(pads).expect("a script");
    let mut sound = Vec::new();
    let (mut before, mut pictures) = (Vec::new(), 0);
    for frame in 0..1100 {
        let held = if turns || frame < 400 {
            pads.pads(frame)
        } else {
            [Pad(0); 2]
        };
        machine.step(held).expect("it runs");
        if frame < 500 {
            sound.clear();
        } else if machine.picture() != before {
            before = machine.picture().to_vec();
            pictures += 1;
        }
        machine.take_audio(&mut sound);
    }
    let rate = rivet_machine::SAMPLE_RATE as usize;
    let hops = sound.windows(rate / 50).step_by(rate / 1000);
    // A Mega Drive rests at a constant that is not 0.
    let power = |hop: &[[f32; 2]]| {
        let mean = hop.iter().map(|s| s[0]).sum::<f32>() / hop.len() as f32;
        hop.iter().map(|s| (s[0] - mean).powi(2)).sum::<f32>() / hop.len() as f32
    };
    (hops.map(|hop| power(hop).sqrt()).collect(), pictures)
}

/// How alike two stretches of loudness are: 1 is the same.
fn likeness(a: &[f32], b: &[f32]) -> f32 {
    let mean = |a: &[f32]| a.iter().sum::<f32>() / a.len() as f32;
    let (a_mean, b_mean) = (mean(a), mean(b));
    let pairs = || a.iter().zip(b).map(|(a, b)| (a - a_mean, b - b_mean));
    let sum = |of: fn((f32, f32)) -> f32| pairs().map(of).sum::<f32>();
    sum(|(a, b)| a * b) / (sum(|(a, _)| a * a) * sum(|(_, b)| b * b)).sqrt()
}

/// The most milliseconds that `fits` looks for a part of the song too early or late.
const REACH: usize = 40;

/// Where a quarter of a song is found in another performance of it.
#[derive(Debug)]
struct Fit {
    /// By how many milliseconds it is late there.
    late: i32,
    /// The share of the time in which both are about as loud, within a quarter.
    ///
    /// How alike the curves are says less: voices that begin a millisecond apart add
    /// up or cancel out, and one note that does weighs more than all the others.
    same: f32,
}

/// How each quarter of a song fits another performance.
fn fits(song: &[f32], other: &[f32]) -> Vec<Fit> {
    let quarter = (song.len().min(other.len()) - 2 * REACH) / 4;
    let fit = |part: usize| {
        let from = part * quarter;
        let expected = &song[REACH + from..][..quarter];
        let at = |shift: &usize| &other[from + shift..][..quarter];
        let alike = |shift: &usize| likeness(expected, at(shift));
        let best = (0..=2 * REACH)
            .max_by(|a, b| alike(a).total_cmp(&alike(b)))
            .expect("a shift");
        let pairs = expected.iter().zip(at(&best));
        let same = pairs.filter(|(a, b)| (*a - *b).abs() <= a.max(**b) / 4.0);
        Fit {
            late: best as i32 - REACH as i32,
            same: same.count() as f32 / quarter as f32,
        }
    };
    (0..4).map(fit).collect()
}

/// The share of the whole song in which two performances are about as loud.
fn same(fits: &[Fit]) -> f32 {
    fits.iter().map(|fit| fit.same).sum::<f32>() / fits.len() as f32
}

/// The song is the same whatever the game does.
fn keeps_its_tempo(target: Target) {
    let (still, _) = loudness(target, false);
    let (turning, pictures) = loudness(target, true);
    assert!(pictures > 20, "the camera stands still: {pictures}");
    let fits = fits(&still, &turning);
    println!("{target:?}: {fits:.3?}, {pictures} pictures");
    // Uploads may delay a note by a few milliseconds, but that never adds up: a blank
    // without its tick would move all that follows by 17.
    assert!(fits.iter().all(|fit| fit.late.abs() <= 8), "{fits:?}");
    assert!(same(&fits) > 0.95, "{fits:?}");
}

/// The measure itself finds a single lost tick, silences and another tune.
#[test]
fn a_song_that_is_not_the_same_is_found() {
    let (song, _) = loudness(Target::MegaDrive, false);
    let mut lost = song.clone();
    lost.drain(song.len() / 2..song.len() / 2 + 17);
    let late = fits(&song, &lost).into_iter().map(|fit| fit.late);
    assert_eq!(late.collect::<Vec<_>>(), [0, 0, -17, -17]);
    let mut gaps = song.clone();
    for second in (0..gaps.len() - 100).step_by(1000) {
        gaps[second..second + 100].fill(0.0);
    }
    assert!(same(&fits(&song, &gaps)) < 0.92);
    let mut other = song.clone();
    other.rotate_left(song.len() / 2);
    assert!(same(&fits(&song, &other)) < 0.8);
}

/// Its sound processor plays by itself.
#[test]
fn the_music_keeps_its_tempo_on_the_super_nintendo() {
    keeps_its_tempo(Target::Snes);
}

/// The vertical interrupt plays it.
#[test]
fn the_music_keeps_its_tempo_on_the_mega_drive() {
    keeps_its_tempo(Target::MegaDrive);
}

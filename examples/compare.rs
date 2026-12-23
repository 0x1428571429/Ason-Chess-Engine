//! Times one engine round by round on a simulated event. The same arguments
//! give both engines the same event as long as they pair alike; the last
//! column fingerprints the boards, so that can be checked.
//! usage: compare <rust|bbp> <players> <rounds to pair> [total rounds]

use open_pairing_engine::{reference, pair_next, ByeKind, Color, Constraints, Outcome, Round};
use std::time::Instant;

fn main() {
    let engine = std::env::args().nth(1).expect("engine: rust or bbp");
    let pair = match engine.as_str() {
        "rust" => pair_next,
        "bbp" => reference::pair_next,
        _ => panic!("engine: rust or bbp"),
    };
    let args: Vec<u64> = std::env::args().skip(2).map(|a| a.parse().expect("number")).collect();
    let players = args.first().copied().unwrap_or(1000) as usize;
    let rounds = args.get(1).copied().unwrap_or(3);
    let total = args.get(2).copied().unwrap_or(11) as u32;
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut below = move |bound: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % bound
    };
    let mut history: Vec<Vec<Round>> = vec![Vec::new(); players];
    for round in 1..=rounds {
        let started = Instant::now();
        let boards = pair(&history, &Constraints::default(), total, Color::White).expect("pairing");
        let seconds = started.elapsed().as_secs_f64();
        let mut seats: Vec<_> = boards.iter().map(|b| (b.white, b.black.unwrap_or(0))).collect();
        seats.sort();
        let mark = seats
            .iter()
            .fold(0u64, |h, (w, b)| h.wrapping_mul(1_099_511_628_211) ^ (u64::from(*w) << 32 | u64::from(*b)));
        println!("{engine},{players},{round},{seconds:.4},{mark:016x}");
        for board in boards {
            let white = board.white as usize - 1;
            let Some(black) = board.black else {
                history[white].push(Round::Bye(ByeKind::Pairing));
                continue;
            };
            let (outcome, reverse) = match below(10) {
                0..=3 => (Outcome::Win, Outcome::Loss),
                4..=6 => (Outcome::Draw, Outcome::Draw),
                _ => (Outcome::Loss, Outcome::Win),
            };
            history[white].push(Round::Game { opponent: black, color: Color::White, outcome, forfeit: false });
            history[black as usize - 1].push(Round::Game {
                opponent: board.white,
                color: Color::Black,
                outcome: reverse,
                forfeit: false,
            });
        }
    }
}

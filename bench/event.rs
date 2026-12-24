//! The simulated event both benchmarks play: random results from a fixed seed,
//! so that engines which pair alike play the same event.

use ason_chess_engine::{Board, ByeKind, Color, Outcome, Round};

pub struct Event {
    pub history: Vec<Vec<Round>>,
    seed: u64,
}

impl Event {
    pub fn new(players: usize) -> Self {
        Event { history: vec![Vec::new(); players], seed: 0x9e37_79b9_7f4a_7c15 }
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed % bound
    }

    pub fn play(&mut self, boards: &[Board]) {
        for board in boards {
            let white = board.white as usize - 1;
            let Some(black) = board.black else {
                self.history[white].push(Round::Bye(ByeKind::Pairing));
                continue;
            };
            let (outcome, reverse) = match self.below(10) {
                0..=3 => (Outcome::Win, Outcome::Loss),
                4..=6 => (Outcome::Draw, Outcome::Draw),
                _ => (Outcome::Loss, Outcome::Win),
            };
            self.history[white].push(Round::Game { opponent: black, color: Color::White, outcome, forfeit: false });
            self.history[black as usize - 1].push(Round::Game {
                opponent: board.white,
                color: Color::Black,
                outcome: reverse,
                forfeit: false,
            });
        }
    }
}

/// A fingerprint of who meets whom with which colour.
pub fn mark(boards: &[Board]) -> u64 {
    let mut seats: Vec<_> = boards.iter().map(|b| (b.white, b.black.unwrap_or(0))).collect();
    seats.sort();
    seats.iter().fold(0, |h, (w, b)| h.wrapping_mul(1_099_511_628_211) ^ (u64::from(*w) << 32 | u64::from(*b)))
}

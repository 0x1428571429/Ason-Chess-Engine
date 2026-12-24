//! Simulated events: random results, byes, forfeits, absences, late entries,
//! forbidden pairs, accelerated pairings and point systems, from a seed.

use ason_chess_engine::{report, Board, ByeKind, Color, Constraints, Outcome, Points, Round};

struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
}

pub struct Event {
    rng: Rng,
    seed: u64,
    pub total: u32,
    pub first: Color,
    pub history: Vec<Vec<Round>>,
    /// What the round to pair must respect, from `next_round`.
    pub constraints: Constraints,
    late: bool,
    accelerated: bool,
    absences: u64,
    forfeits: u64,
    bye: ByeKind,
}

impl std::fmt::Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        writeln!(f, "seed {}, round {}", self.seed, self.history[0].len() + 1)?;
        f.write_str(&report(&self.history, &self.constraints, self.total, self.first))
    }
}

impl Event {
    pub fn new(seed: u64, players: usize) -> Self {
        let mut rng = Rng(seed.wrapping_add(1).wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
        let forbidden = if rng.below(6) == 0 {
            (0..1 + rng.below(2)).map(|_| (0..2 + rng.below(2)).map(|_| 1 + rng.below(players as u64) as u32).collect()).collect()
        } else {
            Vec::new()
        };
        let points = match rng.below(12) {
            0 => Points { win: 6, draw: 2, loss: 0, forfeit_win: 6, forfeit_loss: 0 },
            1 => Points { win: 4, draw: 2, loss: 0, forfeit_win: 4, forfeit_loss: 0 },
            2 => Points { win: 6, draw: 4, loss: 2, forfeit_win: 6, forfeit_loss: 0 },
            _ => Points::default(),
        };
        Event {
            total: 2 + rng.below(8) as u32,
            first: if rng.below(2) == 0 { Color::White } else { Color::Black },
            history: vec![Vec::new(); players],
            constraints: Constraints { forbidden, points, ..Constraints::default() },
            late: rng.below(6) == 0,
            accelerated: rng.below(5) == 0,
            absences: [0, 0, 5, 15][rng.below(4) as usize],
            forfeits: [0, 0, 5, 15][rng.below(4) as usize],
            bye: match rng.below(8) {
                0 => ByeKind::PairingDraw,
                1 => ByeKind::PairingLoss,
                _ => ByeKind::Pairing,
            },
            rng,
            seed,
        }
    }

    /// Draws who is absent next. False after the last round.
    pub fn next_round(&mut self) -> bool {
        let (round, players) = (self.history[0].len() as u32, self.history.len());
        if round == self.total {
            return false;
        }
        let absent = &mut self.constraints.absent;
        absent.clear();
        for n in 1..=players as u32 {
            let waiting = self.late && n as usize > players * 9 / 10 && round < 2;
            if waiting || self.rng.below(100) < self.absences {
                let kind = match self.rng.below(3) {
                    0 if !waiting => ByeKind::Full,
                    1 => ByeKind::Half,
                    _ => ByeKind::Zero,
                };
                absent.push((n, kind));
            }
        }
        if absent.len() == players {
            absent.pop();
        }
        if self.accelerated {
            // Baku acceleration, C.04.7.
            let points = self.constraints.points;
            let rounds = self.total.div_ceil(2);
            let bonus: Vec<u32> = (1..=round + 1)
                .map(|r| if r <= rounds.div_ceil(2) { points.win } else if r <= rounds { points.win / 2 } else { 0 })
                .collect();
            let group = players.div_ceil(4) * 2;
            self.constraints.acceleration = (0..players).map(|i| if i < group { bonus.clone() } else { Vec::new() }).collect();
        }
        true
    }

    /// Records the round with random results.
    pub fn play(&mut self, boards: &[Board]) {
        for (n, kind) in std::mem::take(&mut self.constraints.absent) {
            self.history[n as usize - 1].push(Round::Bye(kind));
        }
        for board in boards {
            let white = board.white as usize - 1;
            let Some(black) = board.black else {
                self.history[white].push(Round::Bye(self.bye));
                continue;
            };
            let forfeit = self.rng.below(100) < self.forfeits;
            let (outcome, reverse) = match self.rng.below(100) {
                0..=39 => (Outcome::Win, Outcome::Loss),
                40..=64 if !forfeit => (Outcome::Draw, Outcome::Draw),
                _ => (Outcome::Loss, Outcome::Win),
            };
            self.history[white].push(Round::Game { opponent: black, color: Color::White, outcome, forfeit });
            self.history[black as usize - 1].push(Round::Game { opponent: board.white, color: Color::Black, outcome: reverse, forfeit });
        }
    }
}

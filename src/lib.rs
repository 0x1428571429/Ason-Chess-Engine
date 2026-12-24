//! FIDE Dutch Swiss pairing (C.04.3), with virtual points for accelerated
//! pairings (C.04.7).
//!
//! Players are numbered from 1 in starting-rank order; the engine never sees
//! names. Call [`pair_next`] with everybody's finished rounds.
//!
//! The `reference` feature adds the C++ engine this one is ported from, to
//! compare the two.

mod dutch;
mod matching;
mod weight;
#[cfg(feature = "reference")]
pub mod reference;

use std::fmt::Write as _;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Win,
    Draw,
    Loss,
}

/// One player's record of one finished round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Round {
    /// `forfeit` marks a game decided without being played.
    Game { opponent: u32, color: Color, outcome: Outcome, forfeit: bool },
    Bye(ByeKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByeKind {
    /// Allocated by the pairing (one point).
    Pairing,
    /// The same, in an event where the regulations make it worth a draw
    /// instead of a win. The player still has had the bye.
    PairingDraw,
    /// The same again, where it is worth nothing.
    PairingLoss,
    Full,
    Half,
    Zero,
}

/// What the next round must respect.
#[derive(Debug, Clone, Default)]
pub struct Constraints {
    /// Players sitting the next round out, with what they get for it.
    pub absent: Vec<(u32, ByeKind)>,
    /// Players within one group are never paired with each other.
    pub forbidden: Vec<Vec<u32>>,
    /// Virtual points of accelerated pairings (C.04.7), in halves: per player,
    /// one entry per round up to the one being paired. Empty means none.
    pub acceleration: Vec<Vec<u32>>,
}

/// A board of the next round. `black` is `None` for the bye.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Board {
    pub white: u32,
    pub black: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    NoValidPairing(String),
    Engine(String),
}

/// Pairs the next round. Player `n` of `history` is starting number `n + 1`.
pub fn pair_next(
    history: &[Vec<Round>],
    constraints: &Constraints,
    total_rounds: u32,
    first_color: Color,
) -> Result<Vec<Board>, Error> {
    dutch::pair(history, constraints, total_rounds, first_color, 0)
}

/// Forces wide edge weights, so tests can reach the code large events use.
#[doc(hidden)]
pub fn pair_next_wide(
    history: &[Vec<Round>],
    constraints: &Constraints,
    total_rounds: u32,
    first_color: Color,
    min_limbs: u32,
) -> Result<Vec<Board>, Error> {
    dutch::pair(history, constraints, total_rounds, first_color, min_limbs)
}

/// The same input as a TRF(x) report, which other pairing programs read.
pub fn report(
    history: &[Vec<Round>],
    constraints: &Constraints,
    total_rounds: u32,
    first_color: Color,
) -> String {
    let first = match first_color {
        Color::White => "white1",
        Color::Black => "black1",
    };
    let mut trf = format!("XXR {total_rounds}\nXXC {first}\n");
    if history.iter().flatten().any(|r| matches!(r, Round::Bye(ByeKind::PairingDraw))) {
        trf.push_str("BBU  0.5\n");
    } else if history.iter().flatten().any(|r| matches!(r, Round::Bye(ByeKind::PairingLoss))) {
        trf.push_str("BBU  0.0\n");
    }
    for (index, rounds) in history.iter().enumerate() {
        let id = index + 1;
        let half_points: u32 = rounds.iter().map(half_points).sum();
        let points = format!("{}.{}", half_points / 2, half_points % 2 * 5);
        let name = format!("P{id}");
        // Fixed columns of the FIDE TRF "001" record.
        let _ = write!(trf, "001 {id:>4}      {name:<33} {:>4}{:28}{points:>4} {id:>4}", "", "");
        for round in rounds {
            trf.push_str(&cell(round));
        }
        if let Some((_, kind)) = constraints.absent.iter().find(|(n, _)| *n as usize == id) {
            trf.push_str(&cell(&Round::Bye(*kind)));
        }
        trf.push('\n');
    }
    for (index, points) in constraints.acceleration.iter().enumerate() {
        if points.iter().any(|p| *p > 0) {
            let _ = write!(trf, "XXA {:>4}", index + 1);
            for p in points {
                let _ = write!(trf, " {:>2}.{}", p / 2, p % 2 * 5);
            }
            trf.push('\n');
        }
    }
    for group in constraints.forbidden.iter().filter(|g| g.len() > 1) {
        trf.push_str("XXP");
        for number in group {
            let _ = write!(trf, " {number}");
        }
        trf.push('\n');
    }
    trf
}

/// How badly a player needs a colour (C.04.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strength {
    None,
    Mild,
    Strong,
    Absolute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Float {
    Down,
    Up,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerState {
    pub preference: Option<Color>,
    pub strength: Strength,
    /// In the last round, then in the one before.
    pub floats: [Option<Float>; 2],
}

/// What `pair_next` derives from the history for each player.
pub fn player_states(
    history: &[Vec<Round>],
    total_rounds: u32,
    acceleration: Vec<Vec<u32>>,
) -> Vec<PlayerState> {
    dutch::states(history, total_rounds, acceleration)
}

/// Points of one round, in halves.
pub fn half_points(round: &Round) -> u32 {
    match round {
        Round::Bye(ByeKind::Pairing | ByeKind::Full) | Round::Game { outcome: Outcome::Win, .. } => 2,
        Round::Bye(ByeKind::Half | ByeKind::PairingDraw) | Round::Game { outcome: Outcome::Draw, .. } => 1,
        Round::Bye(ByeKind::Zero | ByeKind::PairingLoss) | Round::Game { outcome: Outcome::Loss, .. } => 0,
    }
}

/// One round's ten columns in a TRF "001" record.
pub fn cell(round: &Round) -> String {
    match *round {
        Round::Bye(kind) => {
            let code = match kind {
                ByeKind::Pairing | ByeKind::PairingDraw | ByeKind::PairingLoss => 'U',
                ByeKind::Full => 'F',
                ByeKind::Half => 'H',
                ByeKind::Zero => 'Z',
            };
            format!("  0000 - {code}")
        }
        Round::Game { opponent, color, outcome, forfeit } => {
            let color = match color {
                Color::White => 'w',
                Color::Black => 'b',
            };
            let code = match (outcome, forfeit) {
                (Outcome::Win, false) => '1',
                (Outcome::Draw, _) => '=',
                (Outcome::Loss, false) => '0',
                (Outcome::Win, true) => '+',
                (Outcome::Loss, true) => '-',
            };
            format!("  {opponent:>4} {color} {code}")
        }
    }
}

/// The example of the README, kept compiling.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

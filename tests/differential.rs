//! The Rust pairing must give the board-for-board answer of bbpPairings.
//! Events are simulated from a seed: the C++ engine pairs each round, random
//! results, byes, forfeits and absences follow, and both engines pair again.
//!
//! `OP_EVENTS` scales the number of events, `OP_FIRST` is the first seed (so
//! that several processes can share a long run), `OP_PLAYERS` fixes one size
//! and `OP_ROUNDS` stops each event early.

use ason_chess_engine::{Points, reference, pair_next, pair_next_wide, Board, ByeKind, Color, Constraints, Error, Outcome, Round};

struct Rng(u64);

impl Rng {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
}

/// The boards regardless of their order.
fn by_number(boards: &[Board]) -> Vec<(u32, Option<u32>)> {
    let mut pairs: Vec<_> = boards.iter().map(|b| (b.white, b.black)).collect();
    pairs.sort();
    pairs
}

/// Plays one event and returns the number of rounds compared.
fn play(seed: u64, players: usize) -> u32 {
    let mut rng = Rng(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
    let total = 3 + rng.below(9) as u32;
    let first = if rng.below(2) == 0 { Color::White } else { Color::Black };
    let mut history: Vec<Vec<Round>> = vec![Vec::new(); players];
    let forbidden: Vec<Vec<u32>> = if rng.below(3) == 0 {
        (0..1 + rng.below(3))
            .map(|_| (0..2 + rng.below(3)).map(|_| 1 + rng.below(players as u64) as u32).collect())
            .collect()
    } else {
        Vec::new()
    };
    let late = rng.below(4) == 0;
    // Baku-style virtual points for the top group, in a third of the events.
    let accelerated = rng.below(3) == 0;
    let group = players.div_ceil(4) * 2;
    // Events where the pairing-allocated bye is worth a draw or nothing, and events
    // with unusual results (½-0, 0-½, 0-0 played).
    let bye = match rng.below(4) {
        0 => ByeKind::PairingDraw,
        1 => ByeKind::PairingLoss,
        _ => ByeKind::Pairing,
    };
    let unusual = rng.below(3) == 0;
    // Other point systems in a third of the events: 3/1/0, 2/1/0 and 3/2/1,
    // with and without something for losing by forfeit.
    let points = match rng.below(9) {
        0 => Points { win: 6, draw: 2, loss: 0, forfeit_win: 6, forfeit_loss: 0 },
        1 => Points { win: 4, draw: 2, loss: 0, forfeit_win: 4, forfeit_loss: 0 },
        2 => Points { win: 6, draw: 4, loss: 2, forfeit_win: 6, forfeit_loss: 0 },
        _ => Points::default(),
    };
    let mut compared = 0;

    let cap = std::env::var("OP_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(total);
    for round in 0..total.min(cap) {
        let mut absent = Vec::new();
        for n in 1..=players as u32 {
            // A late entry sits out the first round or two.
            let waiting = late && n as usize > players * 9 / 10 && round < 2;
            if waiting || (rng.below(100) < 4) {
                let kind = match rng.below(3) {
                    0 if !waiting => ByeKind::Full,
                    1 => ByeKind::Half,
                    _ => ByeKind::Zero,
                };
                absent.push((n, kind));
            }
        }
        // With nobody left to pair bbpPairings rejects the file itself.
        if absent.len() == players {
            absent.pop();
        }
        let acceleration = if accelerated {
            let rounds = total.div_ceil(2);
            let points: Vec<u32> = (1..=round + 1)
                .map(|r| if r <= rounds.div_ceil(2) { points.win } else if r <= rounds { points.win / 2 } else { 0 })
                .collect();
            (0..players).map(|i| if i < group { points.clone() } else { Vec::new() }).collect()
        } else {
            Vec::new()
        };
        let constraints = Constraints { absent: absent.clone(), forbidden: forbidden.clone(), acceleration, points };
        let expected = reference::pair_next(&history, &constraints, total, first);
        let actual = pair_next(&history, &constraints, total, first);
        if seed % 8 == 0 {
            for limbs in [16, 24, 40] {
                let wide = pair_next_wide(&history, &constraints, total, first, limbs);
                assert_eq!(format!("{wide:?}"), format!("{actual:?}"), "{limbs} limbs");
            }
        }
        let context = format!("seed {seed}, {players} players, round {} of {total}", round + 1);
        match (&expected, &actual) {
            // With virtual points bbpPairings numbers the boards by points alone,
            // while C.04.7 art. 1.5 orders them by pairing score, as we do.
            (Ok(a), Ok(b)) if accelerated => assert_eq!(by_number(a), by_number(b), "{context}"),
            (Ok(a), Ok(b)) => assert_eq!(a, b, "{context}"),
            (Err(Error::NoValidPairing(_)), Err(Error::NoValidPairing(_))) => return compared + 1,
            _ => panic!("{context}: {expected:?} but Rust says {actual:?}"),
        }
        compared += 1;

        for (n, kind) in absent {
            history[n as usize - 1].push(Round::Bye(kind));
        }
        for board in expected.unwrap() {
            let white = board.white as usize - 1;
            let Some(black) = board.black else {
                history[white].push(Round::Bye(bye));
                continue;
            };
            let black_index = black as usize - 1;
            let forfeit = rng.below(100) < 3;
            let outcome = match rng.below(100) {
                0..=39 => Outcome::Win,
                40..=69 if !forfeit => Outcome::Draw,
                _ => Outcome::Loss,
            };
            let reverse = match outcome {
                Outcome::Win => Outcome::Loss,
                Outcome::Draw => Outcome::Draw,
                Outcome::Loss => Outcome::Win,
            };
            let (outcome, reverse) = match unusual && !forfeit && rng.below(20) == 0 {
                false => (outcome, reverse),
                true => match rng.below(3) {
                    0 => (Outcome::Draw, Outcome::Loss),
                    1 => (Outcome::Loss, Outcome::Draw),
                    _ => (Outcome::Loss, Outcome::Loss),
                },
            };
            history[white].push(Round::Game { opponent: black, color: Color::White, outcome, forfeit });
            history[black_index].push(Round::Game {
                opponent: board.white,
                color: Color::Black,
                outcome: reverse,
                forfeit,
            });
        }
        assert!(history.iter().all(|h| h.len() == round as usize + 1), "{context}");
    }
    compared
}

#[test]
fn rust_pairs_like_bbp() {
    let env = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    let events = env("OP_EVENTS").unwrap_or(400);
    let first = env("OP_FIRST").unwrap_or(0);
    let fixed = env("OP_PLAYERS");
    let mut rounds = 0;
    for seed in first..first + events {
        let players = fixed.unwrap_or_else(|| match seed % 10 {
            0..=4 => 2 + seed % 23,
            5..=7 => 20 + seed % 61,
            8 => 100 + seed % 57,
            _ => 5 + seed % 7,
        });
        rounds += play(seed, players as usize);
    }
    println!("{events} events from seed {first}, {rounds} rounds identical");
}

/// Nobody to pair: an error from both engines rather than an empty round.
#[test]
fn everybody_absent_is_an_error() {
    let history = vec![Vec::new(); 2];
    let constraints = Constraints { absent: vec![(1, ByeKind::Half), (2, ByeKind::Zero)], ..Default::default() };
    assert!(reference::pair_next(&history, &constraints, 5, Color::White).is_err());
    assert!(pair_next(&history, &constraints, 5, Color::White).is_err());
}

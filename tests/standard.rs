//! The engine against the text of the FIDE rules (`rules/mod.rs`), without any
//! other pairing program. Small simulated events, every round compared.
//!
//! `OP_EVENTS` scales the number of events and `OP_FIRST` is the first seed.

mod rules;
mod simulation;

use ason_chess_engine::{pair_next, Error};
use simulation::Event;

#[test]
fn pairs_as_the_rules_say() {
    let env = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    let (first, events) = (env("OP_FIRST").unwrap_or(0), env("OP_EVENTS").unwrap_or(2000));
    let mut rounds = 0;
    for seed in first..first + events {
        let mut event = Event::new(seed, 2 + (seed % 11) as usize);
        while event.next_round() {
            let expected = rules::Event::new(&event.history, &event.constraints, event.total, event.first).pair();
            let actual = pair_next(&event.history, &event.constraints, event.total, event.first);
            rounds += 1;
            match (expected, actual) {
                (Some(expected), Ok(boards)) => {
                    let mut seats: Vec<_> = boards.iter().map(|b| (b.white, b.black)).collect();
                    seats.sort();
                    assert_eq!(expected, seats, "{event}");
                    event.play(&boards);
                }
                (None, Err(Error::NoValidPairing(_))) => break,
                (expected, actual) => panic!("{event}: the rules give {expected:?}, the engine {actual:?}"),
            }
        }
    }
    println!("{events} events from seed {first}, {rounds} rounds as the rules say");
}

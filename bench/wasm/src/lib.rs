//! The engine as WebAssembly, playing the event of `compare`. See run.mjs.

#[path = "../../event.rs"]
mod event;

use event::Event;
use ason_chess_engine::{pair_next, Board, Color, Constraints};
use std::cell::RefCell;

thread_local! {
    static STATE: RefCell<(Event, Vec<Board>)> = RefCell::new((Event::new(0), Vec::new()));
}

#[no_mangle]
pub extern "C" fn start(players: u32) {
    STATE.with_borrow_mut(|s| *s = (Event::new(players as usize), Vec::new()));
}

/// The part that is timed.
#[no_mangle]
pub extern "C" fn pair(total: u32) {
    STATE.with_borrow_mut(|s| s.1 = pair_next(&s.0.history, &Constraints::default(), total, Color::White).expect("pairing"));
}

/// Plays the round and returns the fingerprint of its boards.
#[no_mangle]
pub extern "C" fn play() -> u64 {
    STATE.with_borrow_mut(|(event, boards)| {
        event.play(boards);
        event::mark(boards)
    })
}

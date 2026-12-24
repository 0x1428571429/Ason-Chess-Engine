//! Times one engine round by round on a simulated event. The same arguments
//! give both engines the same event as long as they pair alike; the fifth
//! column fingerprints the boards, so that can be checked. The last one is the
//! peak memory of the process so far in MB (Linux only, otherwise 0).
//! usage: compare <rust|bbp> <players> <rounds to pair> [total rounds]

#[path = "../bench/event.rs"]
mod event;

use event::Event;
use ason_chess_engine::{pair_next, reference, Color, Constraints};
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
    let mut event = Event::new(players);
    for round in 1..=rounds {
        let started = Instant::now();
        let boards = pair(&event.history, &Constraints::default(), total, Color::White).expect("pairing");
        let seconds = started.elapsed().as_secs_f64();
        println!("{engine},{players},{round},{seconds:.4},{:016x},{:.1}", event::mark(&boards), peak_mb());
        event.play(&boards);
    }
}

fn peak_mb() -> f64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let line = status.lines().find_map(|l| l.strip_prefix("VmHWM:"));
    line.and_then(|l| l.trim().trim_end_matches("kB").trim().parse::<f64>().ok()).map_or(0.0, |kb| kb / 1024.0)
}

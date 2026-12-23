//! bbpPairings' own Dutch test cases, paired by both engines.
//! Expected boards are the upstream `.output` files. issue_15 tests the
//! Burstein system, which this application does not offer.

use open_pairing_engine::{reference, pair_next, Board, ByeKind, Color, Constraints, Outcome, Round};
use std::path::Path;

/// The parts of a TRF report the three cases use.
fn parse(text: &str) -> (Vec<Vec<Round>>, Constraints, u32, Color) {
    let mut total = 0;
    let mut cells: Vec<Vec<Round>> = Vec::new();
    for line in text.split(['\r', '\n']) {
        assert!(!line.starts_with("XXC") && !line.starts_with("XXP"), "not handled: {line}");
        if let Some(rest) = line.strip_prefix("XXR ") {
            total = rest.trim().parse().unwrap();
        }
        if !line.starts_with("001 ") {
            continue;
        }
        assert_eq!(line[4..8].trim().parse::<usize>().unwrap(), cells.len() + 1);
        let rounds = line.as_bytes()[91..]
            .chunks(10)
            .filter(|c| c.len() >= 8)
            .map(|c| {
                let opponent: u32 = std::str::from_utf8(&c[0..4]).unwrap().trim().parse().unwrap();
                let (color, result) = (c[5], c[7]);
                if opponent == 0 {
                    return Round::Bye(match result {
                        b'U' => ByeKind::Pairing,
                        b'F' => ByeKind::Full,
                        b'H' => ByeKind::Half,
                        _ => ByeKind::Zero,
                    });
                }
                let outcome = match result {
                    b'1' | b'+' => Outcome::Win,
                    b'=' => Outcome::Draw,
                    b'0' | b'-' => Outcome::Loss,
                    other => panic!("result {}", other as char),
                };
                Round::Game {
                    opponent,
                    color: if color == b'w' { Color::White } else { Color::Black },
                    outcome,
                    forfeit: matches!(result, b'+' | b'-'),
                }
            })
            .collect();
        cells.push(rounds);
    }

    let participated = |r: &Round| !matches!(r, Round::Bye(ByeKind::Full | ByeKind::Half | ByeKind::Zero));
    let played = cells.iter().filter_map(|c| c.iter().rposition(participated)).max().map_or(0, |i| i + 1);
    let mut constraints = Constraints::default();
    for (i, rounds) in cells.iter_mut().enumerate() {
        if let Some(Round::Bye(kind)) = rounds.get(played) {
            constraints.absent.push((i as u32 + 1, *kind));
        }
        rounds.truncate(played);
    }

    (cells, constraints, total, initial_color(text))
}

/// The colour of the first player of the first round with colours, adjusted for
/// the number of players above them, as bbpPairings infers it.
fn initial_color(text: &str) -> Color {
    let games: Vec<Vec<&[u8]>> = text
        .split(['\r', '\n'])
        .filter(|l| l.starts_with("001 "))
        .map(|l| l.as_bytes()[91..].chunks(10).filter(|c| c.len() >= 8).collect())
        .collect();
    let colored = |c: &[u8]| matches!(c[5], b'w' | b'b');
    let Some(first) = games.iter().filter_map(|g| g.iter().position(|c| colored(c))).min() else {
        return Color::White;
    };
    let participated = |c: &&[u8]| c[..4] != *b"0000" || c[7] == b'U';
    let mut above = 0;
    for player in &games {
        if !player.iter().take(first + 1).any(participated) {
            continue;
        }
        if let Some(cell) = player.get(first).filter(|c| colored(c)) {
            return if (cell[5] == b'w') == (above % 2 == 0) { Color::White } else { Color::Black };
        }
        above += 1;
    }
    Color::White
}

fn expected(text: &str) -> Vec<Board> {
    text.split_whitespace()
        .map(|n| n.parse::<u32>().unwrap())
        .skip(1)
        .collect::<Vec<_>>()
        .chunks(2)
        .map(|p| Board { white: p[0], black: (p[1] != 0).then_some(p[1]) })
        .collect()
}

#[test]
fn official_dutch_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("vendor/bbpPairings/test/tests");
    for case in ["dutch_2025_C5", "dutch_2025_C9", "issue_7"] {
        let read = |extension: &str| {
            let file = root.join(format!("{case}.{extension}"));
            std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
        };
        let (history, constraints, total, first) = parse(&read("input"));
        let want = expected(&read("output.expected"));
        assert!(!history.is_empty() && !want.is_empty(), "{case}");
        assert_eq!(reference::pair_next(&history, &constraints, total, first).unwrap(), want, "{case}, C++");
        assert_eq!(pair_next(&history, &constraints, total, first).unwrap(), want, "{case}, Rust");
    }
}

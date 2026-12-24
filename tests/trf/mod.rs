//! Reads the TRF(x) reports of `cases/`: the 001 records and the XXR, XXC,
//! XXA, XXP and BB? lines that `ason_chess_engine::report` writes.

use ason_chess_engine::{ByeKind, Color, Constraints, Outcome, Points, Round};

pub struct Report {
    pub history: Vec<Vec<Round>>,
    pub constraints: Constraints,
    pub total: u32,
    pub first: Color,
}

fn halves(text: &str) -> u32 {
    (text.trim().parse::<f64>().unwrap_or_else(|_| panic!("points {text:?}")) * 2.0) as u32
}

pub fn read(text: &str) -> Report {
    let (mut total, mut first, mut points, mut bye) = (0, Color::White, Points::default(), None);
    let mut forbidden = Vec::new();
    let mut virtual_points = Vec::new();
    let mut cells: Vec<Vec<&str>> = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let (code, rest) = line.split_at(3);
        match code {
            "XXR" => total = rest.trim().parse().unwrap(),
            "XXC" => first = if rest.contains("white1") { Color::White } else { Color::Black },
            "XXP" => forbidden.push(rest.split_whitespace().map(|n| n.parse().unwrap()).collect()),
            "XXA" => {
                let mut words = rest.split_whitespace();
                let number: usize = words.next().unwrap().parse().unwrap();
                virtual_points.push((number, words.map(halves).collect::<Vec<_>>()));
            }
            "BBW" => (points.win, points.forfeit_win) = (halves(rest), halves(rest)),
            "BBD" => points.draw = halves(rest),
            "BBL" => points.loss = halves(rest),
            "BBF" => points.forfeit_loss = halves(rest),
            "BBU" => bye = Some(halves(rest)),
            "001" => {
                assert_eq!(line[4..8].trim().parse::<usize>().unwrap(), cells.len() + 1, "numbers without gaps");
                cells.push((91..line.len()).step_by(10).filter_map(|i| line.get(i..i + 8)).collect());
            }
            // Names of the event and the like.
            "012" | "XXN" => {}
            _ => panic!("not handled: {line}"),
        }
    }
    let kind = match bye {
        Some(b) if b == points.draw => ByeKind::PairingDraw,
        Some(b) if b == points.loss => ByeKind::PairingLoss,
        _ => ByeKind::Pairing,
    };
    let round = |cell: &str| {
        let (opponent, color, result) = (cell[..4].trim().parse().unwrap(), &cell[5..6], &cell[7..8]);
        let outcome = match result {
            "U" => return Round::Bye(kind),
            "F" => return Round::Bye(ByeKind::Full),
            "H" => return Round::Bye(ByeKind::Half),
            "Z" => return Round::Bye(ByeKind::Zero),
            "1" | "+" => Outcome::Win,
            "=" => Outcome::Draw,
            "0" | "-" => Outcome::Loss,
            _ => panic!("result {cell:?}"),
        };
        let color = if color == "w" { Color::White } else { Color::Black };
        Round::Game { opponent, color, outcome, forfeit: matches!(result, "+" | "-") }
    };
    let mut history: Vec<Vec<Round>> = cells.iter().map(|c| c.iter().map(|c| round(c)).collect()).collect();
    // A round in which nobody was paired yet holds who will be absent.
    let requested = |r: &Round| matches!(r, Round::Bye(ByeKind::Full | ByeKind::Half | ByeKind::Zero));
    let played = history.iter().filter_map(|h| h.iter().rposition(|r| !requested(r))).max().map_or(0, |i| i + 1);
    let mut constraints = Constraints { forbidden, points, ..Constraints::default() };
    for (i, rounds) in history.iter_mut().enumerate() {
        if let Some(Round::Bye(kind)) = rounds.get(played) {
            constraints.absent.push((i as u32 + 1, *kind));
        }
        rounds.resize(played, Round::Bye(ByeKind::Zero));
    }
    if !virtual_points.is_empty() {
        constraints.acceleration = vec![Vec::new(); history.len()];
        for (number, points) in virtual_points {
            constraints.acceleration[number - 1] = points;
        }
    }
    Report { history, constraints, total, first }
}

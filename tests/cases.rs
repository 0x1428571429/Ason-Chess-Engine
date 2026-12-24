//! The published test cases: `cases/<rule or subject>/<number>.trf` is an event
//! before a round, in the FIDE report format, and `.expected` holds the boards
//! in the output format of bbpPairings: how many, then white and black, 0 for
//! the bye.
//!
//! Every case is paired by the engine and, up to twelve players, by the literal
//! reading of the rules in `rules/mod.rs`. A case filed under a rule must also
//! come out differently once that rule is left out, so it does test the rule.
//! With the `reference` feature bbpPairings pairs them too.

mod rules;
mod trf;

use ason_chess_engine::{pair_next, Board, Error};
use std::path::{Path, PathBuf};

type Seats = Option<Vec<(u32, Option<u32>)>>;

struct Case {
    subject: String,
    file: PathBuf,
    report: trf::Report,
    expected: Seats,
}

fn cases() -> Vec<Case> {
    let mut cases = Vec::new();
    let list = |dir: &Path| {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
        paths.sort();
        paths
    };
    for dir in list(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases")).into_iter().filter(|d| d.is_dir()) {
        for file in list(&dir).into_iter().filter(|f| f.extension().is_some_and(|e| e == "trf")) {
            let text = std::fs::read_to_string(&file).unwrap();
            let expected = std::fs::read_to_string(file.with_extension("expected")).unwrap();
            let subject = dir.file_name().unwrap().to_str().unwrap().to_string();
            cases.push(Case { subject, report: trf::read(&text), expected: boards(&expected), file });
        }
    }
    cases
}

fn boards(text: &str) -> Seats {
    let mut lines = text.lines();
    let count: usize = lines.next().unwrap().parse().ok()?;
    let boards: Vec<_> = lines
        .map(|line| {
            let (white, black) = line.split_once(' ').unwrap();
            (white.parse().unwrap(), Some(black.parse().unwrap()).filter(|&b| b != 0))
        })
        .collect();
    assert_eq!(boards.len(), count);
    Some(boards)
}

fn seats(result: Result<Vec<Board>, Error>, case: &Case) -> Seats {
    match result {
        Ok(boards) => {
            let mut seats: Vec<_> = boards.iter().map(|b| (b.white, b.black)).collect();
            seats.sort();
            Some(seats)
        }
        Err(Error::NoValidPairing(_)) => None,
        Err(e) => panic!("{}: {e:?}", case.file.display()),
    }
}

#[test]
fn the_engine_gives_the_expected_boards() {
    let cases = cases();
    assert!(cases.len() > 400);
    for case in &cases {
        let r = &case.report;
        assert_eq!(seats(pair_next(&r.history, &r.constraints, r.total, r.first), case), case.expected, "{}", case.file.display());
    }
    println!("{} cases", cases.len());
}

#[test]
fn the_rules_give_the_expected_boards() {
    let mut depends = std::collections::BTreeSet::new();
    let mut checked = 0;
    for case in cases().iter().filter(|c| c.report.history.len() <= 12) {
        let r = &case.report;
        let event = || rules::Event::new(&r.history, &r.constraints, r.total, r.first);
        assert_eq!(event().pair(), case.expected, "{}", case.file.display());
        if let Some(rule) = rules::RULES.into_iter().find(|rule| *rule == case.subject) {
            assert_ne!(event().without(rule).pair(), case.expected, "{} does not depend on {rule}", case.file.display());
            depends.insert(rule);
        }
        checked += 1;
    }
    assert_eq!(depends.len(), rules::RULES.len(), "every rule has a case");
    println!("{checked} cases as the rules say");
}

#[cfg(feature = "reference")]
#[test]
fn bbp_gives_the_expected_boards() {
    let mut checked = 0;
    for case in &cases() {
        // bbpPairings reads freed or foreign memory on this one and may crash.
        if case.file.ends_with("leftover-weights/01.trf") {
            continue;
        }
        let r = &case.report;
        let result = ason_chess_engine::reference::pair_next(&r.history, &r.constraints, r.total, r.first);
        assert_eq!(seats(result, case), case.expected, "{}", case.file.display());
        checked += 1;
    }
    println!("{checked} cases as bbpPairings");
}

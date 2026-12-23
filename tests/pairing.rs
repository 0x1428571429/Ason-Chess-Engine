use open_pairing_engine::{reference,  Board, Color, Constraints, Outcome, Round};

/// The engine's own Dutch pairing fixtures: the bridge must give the boards the
/// command line tool is expected to give. (issue_15 tests the Burstein checker.)
#[test]
fn matches_engine_fixtures() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/vendor/bbpPairings/test/tests");
    let mut checked = 0;
    for name in ["dutch_2025_C5", "dutch_2025_C9", "issue_7"] {
        let input = std::fs::read_to_string(format!("{dir}/{name}.input")).unwrap();
        let expected = std::fs::read_to_string(format!("{dir}/{name}.output.expected")).unwrap();
        let got = reference::pair_trf(&input).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mut lines = vec![got.len().to_string()];
        lines.extend(got.iter().map(|b| format!("{} {}", b.white, b.black.unwrap_or(0))));
        assert_eq!(lines, expected.lines().map(str::trim_end).collect::<Vec<_>>(), "{name}");
        checked += 1;
    }
    assert_eq!(checked, 3);
}

#[test]
fn eight_players_two_rounds() {
    let mut history: Vec<Vec<Round>> = vec![Vec::new(); 8];
    let first = reference::pair_next(&history, &Constraints::default(), 3, Color::White).unwrap();
    println!("round 1: {first:?}");
    assert_eq!(first.len(), 4);

    // The higher starting rank wins every game.
    play(&mut history, &first);
    let second = reference::pair_next(&history, &Constraints::default(), 3, Color::White).unwrap();
    println!("round 2: {second:?}");
    assert_eq!(second.len(), 4);
    for board in &second {
        let (a, b) = (board.white, board.black.unwrap());
        assert!(!first.iter().any(|f| [Some(f.white), f.black].contains(&Some(a)) && [Some(f.white), f.black].contains(&Some(b))), "rematch");
    }
}

#[test]
fn odd_field_gives_one_bye() {
    let history = vec![Vec::new(); 7];
    let boards = reference::pair_next(&history, &Constraints::default(), 3, Color::White).unwrap();
    assert_eq!(boards.iter().filter(|b| b.black.is_none()).count(), 1);
}

fn play(history: &mut [Vec<Round>], boards: &[Board]) {
    for board in boards {
        let (white, black) = (board.white, board.black.unwrap());
        let (w, b) = if white < black { (Outcome::Win, Outcome::Loss) } else { (Outcome::Loss, Outcome::Win) };
        history[white as usize - 1].push(Round::Game { opponent: black, color: Color::White, outcome: w, forfeit: false });
        history[black as usize - 1].push(Round::Game { opponent: white, color: Color::Black, outcome: b, forfeit: false });
    }
}

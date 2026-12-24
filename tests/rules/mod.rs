//! The FIDE Dutch system (C.04.3, in force from February 2026) read literally:
//! list every way to pair a bracket, compare them criterion by criterion, and
//! among equals take the one the generation order reaches first.
//!
//! It shares no code or idea with the engine, which finds the same pairing with
//! weighted matchings. It is exponential, so it is for small fields only.

use std::cmp::{Ordering, Reverse};
use std::collections::HashMap;

use ason_chess_engine::{ByeKind, Color, Constraints, Outcome, Points, Round};

/// A set of players, by starting number less one.
type Set = u32;

struct Player {
    score: u32,
    /// Colours of the games played, oldest first.
    colors: Vec<Color>,
    /// Art. 1.6: games with white less games with black.
    difference: i32,
    met: Set,
    /// C2: no second bye, and none after a full point without playing.
    may_have_bye: bool,
    unplayed: u32,
    /// Art. 1.4, for the last round and the one before: 1 down, -1 up.
    floats: [i32; 2],
    /// Place among those who take part, from 0.
    rank: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Strength {
    None,
    Mild,
    Strong,
    Absolute,
}

fn other(color: Color) -> Color {
    if color == Color::White { Color::Black } else { Color::White }
}

impl Player {
    /// Art. 1.7.
    fn preference(&self) -> (Strength, Option<Color>) {
        let last = self.colors.last().copied();
        let twice = self.colors.len() > 1 && self.colors[self.colors.len() - 2] == self.colors[self.colors.len() - 1];
        let evening = if self.difference > 0 { Color::Black } else { Color::White };
        match self.difference.abs() {
            2.. => (Strength::Absolute, Some(evening)),
            _ if twice => (Strength::Absolute, last.map(other)),
            1 => (Strength::Strong, Some(evening)),
            _ if last.is_some() => (Strength::Mild, last.map(other)),
            _ => (Strength::None, None),
        }
    }
}

pub struct Event {
    players: Vec<Player>,
    present: Set,
    final_round: bool,
    /// Over 50% of the points there were to win.
    half: u32,
    first: Color,
    without: Option<&'static str>,
}

/// Every rule that `Event::without` can leave out.
pub const RULES: [&str; 32] = [
    "C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10", "C11", "C12", "C13", "C14", "C15", "C16", "C17", "C18", "C19",
    "C20", "C21", "4.2.2", "4.3.3.1", "4.3.3.2", "4.3.3.3", "4.3.3.4", "4.4.2", "5.2.1", "5.2.2", "5.2.3", "5.2.4", "5.2.5",
];

type Pairs = Vec<(usize, usize)>;

fn members(set: Set) -> impl Iterator<Item = usize> {
    (0..32).filter(move |i| set >> i & 1 == 1)
}

impl Event {
    pub fn new(history: &[Vec<Round>], constraints: &Constraints, total: u32, first: Color) -> Self {
        let points: Points = constraints.points;
        let played = history.first().map_or(0, Vec::len);
        let bonus = |i: usize, round: usize| constraints.acceleration.get(i).and_then(|a| a.get(round)).copied().unwrap_or(0);
        // The score a player was paired on in a round, counted from 0.
        let score = |i: usize, round: usize| history[i][..round].iter().map(|r| points.of(r)).sum::<u32>() + bonus(i, round);
        let absent = |i: usize| constraints.absent.iter().any(|(n, _)| *n as usize == i + 1);
        let sits_out = |r: &Round| matches!(r, Round::Bye(ByeKind::Full | ByeKind::Half | ByeKind::Zero));
        let mut present = 0;
        let mut rank = 0;
        let players = (0..history.len())
            .map(|i| {
                let mut p = Player {
                    score: score(i, played),
                    colors: Vec::new(),
                    difference: 0,
                    met: 1 << i,
                    may_have_bye: true,
                    unplayed: 0,
                    floats: [0; 2],
                    rank,
                };
                for (round, r) in history[i].iter().enumerate() {
                    let mut float = 0;
                    match *r {
                        Round::Game { opponent, color, forfeit, outcome } if !forfeit || outcome == Outcome::Draw => {
                            let o = opponent as usize - 1;
                            p.met |= 1 << o;
                            p.colors.push(color);
                            p.difference += if color == Color::White { 1 } else { -1 };
                            float = match score(i, round).cmp(&score(o, round)) {
                                Ordering::Greater => 1,
                                Ordering::Less => -1,
                                Ordering::Equal => 0,
                            };
                        }
                        _ => {
                            p.unplayed += 1;
                            let allocated = matches!(r, Round::Bye(ByeKind::Pairing | ByeKind::PairingDraw | ByeKind::PairingLoss));
                            if allocated || points.of(r) >= points.win {
                                p.may_have_bye = false;
                            }
                            if points.of(r) > points.loss {
                                float = 1;
                            }
                        }
                    }
                    if round + 2 >= played {
                        p.floats[played - 1 - round] = float;
                    }
                }
                for group in constraints.forbidden.iter().filter(|g| g.contains(&(i as u32 + 1))) {
                    p.met |= group.iter().fold(0, |set, n| set | 1 << (n - 1));
                }
                if !absent(i) {
                    present |= 1 << i;
                }
                if !absent(i) || history[i].iter().any(|r| !sits_out(r)) {
                    rank += 1;
                }
                p
            })
            .collect();
        Event {
            players,
            present,
            final_round: played as u32 + 1 >= total,
            half: played as u32 * points.win.max(points.draw) / 2,
            first,
            without: None,
        }
    }

    /// The same event under the rules less one of them. Where that gives other
    /// boards, the event depends on the rule.
    // Not every test that includes this module leaves rules out.
    #[allow(dead_code)]
    pub fn without(mut self, rule: &'static str) -> Self {
        assert!(RULES.contains(&rule));
        self.without = Some(rule);
        self
    }

    fn applies(&self, rule: &str) -> bool {
        self.without != Some(rule)
    }

    fn topscorer(&self, i: usize) -> bool {
        self.final_round && self.players[i].score > self.half
    }

    /// C1 and C3.
    fn may_meet(&self, i: usize, j: usize) -> bool {
        let (a, b) = (&self.players[i], &self.players[j]);
        let clash = a.preference().0 == Strength::Absolute && a.preference() == b.preference();
        (a.met >> j & 1 == 0 || !self.applies("C1")) && (!clash || !self.applies("C3") || self.topscorer(i) || self.topscorer(j))
    }

    /// Art. 5.2: the colour of `i` against `j`.
    fn color(&self, i: usize, j: usize) -> Color {
        let (a, b) = (&self.players[i], &self.players[j]);
        let ((sa, pa), (sb, pb)) = (a.preference(), b.preference());
        // 5.2.1
        match (pa, pb) {
            (Some(pa), None) if self.applies("5.2.1") => return pa,
            (None, Some(pb)) if self.applies("5.2.1") => return other(pb),
            (Some(pa), Some(pb)) if pa != pb && self.applies("5.2.1") => return pa,
            (Some(p), Some(q)) if p == q && self.applies("5.2.2") => {
                // 5.2.2
                let wide = |s, p: &Player| if s == Strength::Absolute { p.difference.abs() } else { 0 };
                match (sa, wide(sa, a)).cmp(&(sb, wide(sb, b))) {
                    Ordering::Greater => return p,
                    Ordering::Less => return other(p),
                    Ordering::Equal => {}
                }
            }
            _ => {}
        }
        // 5.2.3
        if !self.applies("5.2.3") {
        } else if let Some((mine, _)) = a.colors.iter().rev().zip(b.colors.iter().rev()).find(|(x, y)| x != y) {
            return other(*mine);
        }
        let i_is_higher = (Reverse(a.score), i) < (Reverse(b.score), j);
        let (high, preference) = if i_is_higher { (a, pa) } else { (b, pb) };
        // 5.2.4, then 5.2.5
        let preference = preference.filter(|_| self.applies("5.2.4"));
        let odd = high.rank % 2 == 0 || !self.applies("5.2.5");
        let color = preference.unwrap_or(if odd { self.first } else { other(self.first) });
        if i_is_higher { color } else { other(color) }
    }

    /// Boards of the next round, white first, or `None` where C1 to C4 cannot
    /// be met. In order of the white player's number.
    pub fn pair(&self) -> Option<Vec<(u32, Option<u32>)>> {
        let mut search = Search { event: self, byes: HashMap::new(), next: HashMap::new() };
        let mut left = self.present;
        let mut moved: Set = 0;
        let mut boards = Vec::new();
        search.best_bye(left)?;
        while left != 0 {
            let residents = self.top_group(left & !moved);
            if residents == 0 {
                break;
            }
            let pairs = search.bracket(moved, residents, left & !moved & !residents);
            for (a, b) in pairs {
                left &= !(1 << a | 1 << b);
                boards.push(if self.color(a, b) == Color::White { (a as u32 + 1, Some(b as u32 + 1)) } else { (b as u32 + 1, Some(a as u32 + 1)) });
            }
            moved = left & (moved | residents);
        }
        if left.count_ones() > 1 {
            assert!(!self.applies("C4"), "more than one player left");
            return None;
        }
        boards.extend(members(left).map(|i| (i as u32 + 1, None)));
        boards.sort();
        Some(boards)
    }

    fn top_group(&self, set: Set) -> Set {
        let top = members(set).map(|i| self.players[i].score).max();
        members(set).filter(|&i| Some(self.players[i].score) == top).fold(0, |s, i| s | 1 << i)
    }

    fn scores_down(&self, set: Set) -> Vec<u32> {
        let mut scores: Vec<u32> = members(set).map(|i| self.players[i].score).collect();
        scores.sort_by_key(|&s| Reverse(s));
        scores
    }
}

struct Search<'e> {
    event: &'e Event,
    /// The lowest score that can get the bye when these players are left;
    /// `None` where they cannot all be paired.
    byes: HashMap<Set, Option<u32>>,
    /// C6 and C7 of the bracket with these moved down players and those below.
    next: HashMap<(Set, Set), (u32, Vec<u32>)>,
}

impl Search<'_> {
    fn best_bye(&mut self, left: Set) -> Option<u32> {
        if left == 0 {
            return Some(0);
        }
        if let Some(known) = self.byes.get(&left) {
            return *known;
        }
        let event = self.event;
        let a = left.trailing_zeros() as usize;
        let rest = left & !(1 << a);
        let mut best: Option<u32> = None;
        if left.count_ones() % 2 == 1 && (event.players[a].may_have_bye || !event.applies("C2")) && self.best_bye(rest).is_some() {
            best = Some(event.players[a].score);
        }
        for b in members(rest).filter(|&b| event.may_meet(a, b)) {
            if let Some(score) = self.best_bye(rest & !(1 << b)) {
                best = Some(best.map_or(score, |s| s.min(score)));
            }
        }
        self.byes.insert(left, best);
        best
    }

    /// Every set of pairs of a bracket; moved down players only meet residents.
    fn candidates(&self, moved: Set, residents: Set, pairs: &mut Pairs, out: &mut Vec<Pairs>) {
        let all = moved | residents;
        if all == 0 {
            out.push(pairs.clone());
            return;
        }
        let a = if moved != 0 { moved.trailing_zeros() } else { residents.trailing_zeros() } as usize;
        let (moved, residents) = (moved & !(1 << a), residents & !(1 << a));
        self.candidates(moved, residents, pairs, out);
        for b in members(residents).filter(|&b| self.event.may_meet(a, b)) {
            pairs.push((a, b));
            self.candidates(moved, residents & !(1 << b), pairs, out);
            pairs.pop();
        }
    }

    /// The candidates that meet C1 to C7, with who is left of the bracket.
    fn legal(&mut self, moved: Set, residents: Set, below: Set) -> Vec<(Pairs, Set)> {
        let mut all = Vec::new();
        self.candidates(moved, residents, &mut Vec::new(), &mut all);
        let bracket = moved | residents;
        let mut keyed = Vec::new();
        for pairs in all {
            let down = pairs.iter().fold(bracket, |s, (a, b)| s & !(1 << a | 1 << b));
            // C4 and C5.
            let bye = match self.best_bye(down | below) {
                Some(bye) if self.event.applies("C5") => bye,
                Some(_) => 0,
                None if self.event.applies("C4") => continue,
                None => 0,
            };
            let count = if self.event.applies("C6") { down.count_ones() } else { 0 };
            let scores = if self.event.applies("C7") { self.event.scores_down(down) } else { Vec::new() };
            keyed.push(((bye, count, scores), pairs, down));
        }
        let best = keyed.iter().map(|k| k.0.clone()).min().expect("C4 holds before every bracket");
        keyed.into_iter().filter(|k| k.0 == best).map(|(_, pairs, down)| (pairs, down)).collect()
    }

    fn bracket(&mut self, moved: Set, residents: Set, below: Set) -> Pairs {
        let event = self.event;
        let legal = self.legal(moved, residents, below);
        let following = event.top_group(below);
        let bye = self.best_bye(moved | residents | below).unwrap_or(0);
        let odd = (moved | residents | below).count_ones() % 2 == 1;
        let mut keyed: Vec<_> = legal
            .into_iter()
            .map(|(pairs, down)| {
                // C8.
                let next = if below == 0 || !event.applies("C8") { (0, Vec::new()) } else {
                    match self.next.get(&(down, below)) {
                        Some(known) => known.clone(),
                        None => {
                            let (_, left) = self.legal(down, following, below & !following).swap_remove(0);
                            let value = (left.count_ones(), event.scores_down(left));
                            self.next.insert((down, below), value.clone());
                            value
                        }
                    }
                };
                // C9: a single player goes down, and will be the one with the bye.
                let mut single = members(down);
                let unplayed = match (single.next(), single.next()) {
                    (Some(i), None) if odd && event.applies("C9") && event.players[i].score == bye => event.players[i].unplayed,
                    _ => 0,
                };
                ((next, unplayed, event.quality(&pairs, down, moved, residents)), pairs)
            })
            .collect();
        let best = keyed.iter().map(|k| k.0.clone()).min().expect("a candidate");
        keyed.retain(|k| k.0 == best);
        keyed.into_iter().map(|k| k.1).min_by_key(|pairs| event.turn(pairs, moved, residents)).expect("a candidate")
    }
}

/// C10 to C17 are counts, C18 to C21 score differences from the largest down.
type Quality = ([u32; 8], [Vec<u32>; 4]);

impl Event {
    fn quality(&self, pairs: &Pairs, down: Set, moved: Set, residents: Set) -> Quality {
        let mut counts = [0; 8];
        let mut differences: [Vec<u32>; 4] = Default::default();
        let resident_score = members(residents).map(|i| self.players[i].score).next().unwrap_or(0);
        for &(a, b) in pairs {
            let color = self.color(a, b);
            for (i, color) in [(a, color), (b, other(color))] {
                let p = &self.players[i];
                let difference = p.difference + if color == Color::White { 1 } else { -1 };
                if self.topscorer(a) || self.topscorer(b) {
                    counts[0] += u32::from(difference.abs() > 2);
                    counts[1] += u32::from(p.colors.len() > 1 && p.colors[p.colors.len() - 2..] == [color, color]);
                }
                let (strength, preference) = p.preference();
                if preference.is_some_and(|c| c != color) {
                    counts[2] += 1;
                    counts[3] += u32::from(strength == Strength::Strong);
                }
            }
            if moved >> a & 1 == 1 {
                let gap = self.players[a].score - resident_score;
                for back in 0..2 {
                    if self.players[b].floats[back] == -1 {
                        counts[5 + 2 * back] += 1;
                        differences[1 + 2 * back].push(gap);
                    }
                    if self.players[a].floats[back] == 1 {
                        differences[2 * back].push(gap);
                    }
                }
            }
        }
        for i in members(down) {
            for back in 0..2 {
                if self.players[i].floats[back] == 1 {
                    if residents >> i & 1 == 1 {
                        counts[4 + 2 * back] += 1;
                    } else {
                        // Going further down is a larger difference than staying.
                        differences[2 * back].push(self.players[i].score - resident_score + 1);
                    }
                }
            }
        }
        for (k, count) in counts.iter_mut().enumerate() {
            if !self.applies(RULES[9 + k]) {
                *count = 0;
            }
        }
        for (k, list) in differences.iter_mut().enumerate() {
            list.sort_by_key(|&d| Reverse(d));
            if !self.applies(RULES[17 + k]) {
                list.clear();
            }
        }
        (counts, differences)
    }

    /// When the generation of art. 3 and 4 reaches this candidate.
    fn turn(&self, pairs: &Pairs, moved: Set, residents: Set) -> Turn {
        let order = |set: Set| {
            let mut list: Vec<usize> = members(set).collect();
            list.sort_by_key(|&i| (Reverse(self.players[i].score), i));
            list
        };
        let (upper, lower) = (order(moved), order(residents));
        // 3.7.3 with 4.4.2: which moved down players are paired; 3.7.2 with
        // 4.2.2: the order of their opponents.
        let mut paired = Vec::new();
        let mut opponents = Vec::new();
        for (place, i) in upper.iter().enumerate() {
            if let Some((_, b)) = pairs.iter().find(|(a, _)| a == i) {
                paired.push(place);
                opponents.push(lower.iter().position(|r| r == b).unwrap());
            }
        }
        // 3.6 for the remainder: it may come from more than one exchange.
        let rest: Vec<(usize, usize)> = pairs.iter().copied().filter(|(a, _)| moved >> a & 1 == 0).collect();
        let used = pairs.iter().filter(|(a, _)| moved >> a & 1 == 1).fold(0, |s, (_, b)| s | 1 << b);
        let remainder = order(residents & !used);
        let place = |i: usize| remainder.iter().position(|&r| r == i).unwrap() as i64 + 1;
        let size = rest.len() as i64;
        let exchange = (0..1u32 << rest.len())
            .map(|swap| {
                let mut seats: Vec<(i64, i64)> = rest
                    .iter()
                    .enumerate()
                    .map(|(k, &(a, b))| if swap >> k & 1 == 0 { (place(a), place(b)) } else { (place(b), place(a)) })
                    .collect();
                seats.sort();
                let mut up: Vec<i64> = seats.iter().map(|s| s.0).filter(|&p| p > size).collect();
                let mut down: Vec<i64> = (1..=size).filter(|p| !seats.iter().any(|s| s.0 == *p)).collect();
                up.sort();
                down.sort_by_key(|&p| Reverse(p));
                // 4.3.3: fewest exchanged, least difference, then the largest
                // number sent down and the smallest brought up.
                let difference = up.iter().sum::<i64>() - down.iter().sum::<i64>();
                (
                    if self.applies("4.3.3.1") { up.len() } else { 0 },
                    if self.applies("4.3.3.2") { difference } else { 0 },
                    if self.applies("4.3.3.3") { down.into_iter().map(Reverse).collect() } else { Vec::new() },
                    if self.applies("4.3.3.4") { up } else { Vec::new() },
                    if self.applies("4.2.2") { seats.iter().map(|s| s.1).collect() } else { Vec::new() },
                )
            })
            .min()
            .unwrap();
        if !self.applies("4.4.2") {
            paired.clear();
        }
        if !self.applies("4.2.2") {
            opponents.clear();
        }
        (paired, opponents, exchange)
    }
}

type Turn = (Vec<usize>, Vec<usize>, (usize, i64, Vec<Reverse<i64>>, Vec<i64>, Vec<i64>));

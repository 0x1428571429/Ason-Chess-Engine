// FIDE Dutch pairing in Rust, a port of the Dutch system in bbpPairings
// (https://github.com/BieremaBoyzProgramming/bbpPairings), Copyright its
// authors, licensed under the Apache License 2.0. Changed: rewritten in Rust,
// fixed-width edge weights, a different matching solver.

//! The criteria are encoded as bit fields of one edge weight, most important
//! first, and the pairing is read off a sequence of maximum weight matchings.

use crate::matching::Matcher;
use crate::weight::W;
use crate::{Board, ByeKind, Color, Constraints, Error, Outcome, PlayerState, Round, Strength};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Float {
    Down,
    Up,
    None,
}

struct Game {
    opponent: usize,
    played: bool,
    /// Half points received for the round.
    points: u32,
}

struct Player {
    number: u32,
    games: Vec<Game>,
    /// Effective pairing number, counting only players who take part at all.
    rank: usize,
    /// Pairing score: points plus this round's virtual points.
    score: u32,
    accel: Vec<u32>,
    played_games: u32,
    /// Colours of the games played, oldest first.
    colors: Vec<Color>,
    preference: Option<Color>,
    /// Colour played at least twice in a row, most recently.
    repeated: Option<Color>,
    imbalance: u32,
    strong: bool,
    bye_eligible: bool,
    /// Sorted opponents this player may not meet.
    forbidden: Vec<usize>,
    floats: [Float; 2],
}

impl Player {
    fn absolute_imbalance(&self) -> bool {
        self.imbalance > 1
    }

    fn absolute(&self) -> bool {
        self.absolute_imbalance() || self.repeated.is_some()
    }
}

fn invert(color: Color) -> Color {
    match color {
        Color::White => Color::Black,
        Color::Black => Color::White,
    }
}

/// Whether two preferences can both be granted.
fn preferences_fit(a: Option<Color>, b: Option<Color>) -> bool {
    a != b || a.is_none()
}

struct Event {
    players: Vec<Player>,
    played: u32,
    total: u32,
    first: Color,
    points: crate::Points,
}

impl Event {
    fn new(history: &[Vec<Round>], constraints: &Constraints, total: u32, first: Color) -> Self {
        let absent = |number: u32| constraints.absent.iter().find(|(n, _)| *n == number);
        let cells: Vec<Vec<Round>> = history
            .iter()
            .enumerate()
            .map(|(i, rounds)| {
                let mut all = rounds.clone();
                if let Some((_, kind)) = absent(i as u32 + 1) {
                    all.push(Round::Bye(*kind));
                }
                all
            })
            .collect();
        let participated = |r: &Round| !matches!(r, Round::Bye(ByeKind::Full | ByeKind::Half | ByeKind::Zero));
        // Rounds already paired: the last one in which anybody took part, or one
        // more when nobody is waiting to be paired.
        let played = cells
            .iter()
            .filter_map(|c| c.iter().rposition(participated))
            .max()
            .map_or(0, |i| i + 1);
        let played = played.max(history.iter().map(Vec::len).max().unwrap_or(0));

        let mut rank = 0;
        let players = cells
            .into_iter()
            .enumerate()
            .map(|(i, mut rounds)| {
                while rounds.len() < played {
                    rounds.push(Round::Bye(ByeKind::Zero));
                }
                let takes_part = rounds.len() <= played || rounds.iter().any(participated);
                let games: Vec<Game> = rounds
                    .iter()
                    .map(|r| match *r {
                        Round::Bye(_) => Game { opponent: i, played: false, points: constraints.points.of(r) },
                        Round::Game { opponent, outcome, forfeit, .. } => Game {
                            opponent: opponent as usize - 1,
                            played: !forfeit || outcome == Outcome::Draw,
                            points: constraints.points.of(r),
                        },
                    })
                    .collect();
                let colors: Vec<Color> = rounds
                    .iter()
                    .zip(&games)
                    .filter_map(|(r, g)| match r {
                        Round::Game { color, .. } if g.played => Some(*color),
                        _ => None,
                    })
                    .collect();
                let (mut white, mut black, mut run) = (0u32, 0u32, 0u32);
                let mut last = None;
                for &color in &colors {
                    *(if color == Color::White { &mut white } else { &mut black }) += 1;
                    run = if last == Some(color) { run + 1 } else { 1 };
                    last = Some(color);
                }
                let lower = if white > black { Color::Black } else { Color::White };
                let imbalance = white.abs_diff(black);
                let preference = if imbalance > 1 {
                    Some(lower)
                } else if run > 1 {
                    last.map(invert)
                } else if imbalance > 0 {
                    Some(lower)
                } else {
                    last.map(invert)
                };
                let repeated = if run > 1 { last } else { None };
                let bye_eligible = !rounds.iter().zip(&games).any(|(r, g)| {
                    !g.played && (g.points >= constraints.points.win || matches!(r, Round::Bye(ByeKind::Pairing | ByeKind::PairingDraw | ByeKind::PairingLoss)))
                });
                let mut forbidden: Vec<usize> =
                    games.iter().filter(|g| g.played).map(|g| g.opponent).collect();
                for group in &constraints.forbidden {
                    if group.contains(&(i as u32 + 1)) {
                        forbidden.extend(group.iter().map(|&n| n as usize - 1));
                    }
                }
                forbidden.sort_unstable();
                let accel = constraints.acceleration.get(i).cloned().unwrap_or_default();
                let score = games.iter().take(played).map(|g| g.points).sum::<u32>()
                    + accel.get(played).copied().unwrap_or(0);
                let number = i as u32 + 1;
                let player = Player {
                    number,
                    rank,
                    score,
                    accel,
                    played_games: colors.len() as u32,
                    colors,
                    preference,
                    repeated,
                    imbalance,
                    strong: !(imbalance > 1 || repeated.is_some()) && imbalance > 0,
                    bye_eligible,
                    forbidden,
                    games,
                    floats: [Float::None; 2],
                };
                rank += usize::from(takes_part);
                player
            })
            .collect();

        let mut event = Event { players, played: played as u32, total, first, points: constraints.points };
        for i in 0..event.players.len() {
            event.players[i].floats = [event.float(i, 1), event.float(i, 2)];
        }
        event
    }

    /// What the engine holds about each player before the next round.
    fn states(&self) -> Vec<PlayerState> {
        let float = |f| match f {
            Float::Down => Some(crate::Float::Down),
            Float::Up => Some(crate::Float::Up),
            Float::None => None,
        };
        self.players
            .iter()
            .map(|p| PlayerState {
                preference: p.preference,
                strength: match () {
                    _ if p.preference.is_none() => Strength::None,
                    _ if p.absolute() => Strength::Absolute,
                    _ if p.strong => Strength::Strong,
                    _ => Strength::Mild,
                },
                floats: [float(p.floats[0]), float(p.floats[1])],
            })
            .collect()
    }

    fn score_before(&self, player: usize, rounds_back: u32) -> u32 {
        let p = &self.players[player];
        let played = self.played as usize;
        let then = played - rounds_back as usize;
        let virtual_at = |round: usize| p.accel.get(round).copied().unwrap_or(0);
        p.score - virtual_at(played) + virtual_at(then) - p.games[then..played].iter().map(|g| g.points).sum::<u32>()
    }

    fn float(&self, player: usize, rounds_back: u32) -> Float {
        if self.played < rounds_back {
            return Float::None;
        }
        let game = &self.players[player].games[(self.played - rounds_back) as usize];
        if !game.played {
            return if game.points > self.points.loss { Float::Down } else { Float::None };
        }
        let own = self.score_before(player, rounds_back);
        let other = self.score_before(game.opponent, rounds_back);
        match own.cmp(&other) {
            std::cmp::Ordering::Greater => Float::Down,
            std::cmp::Ordering::Less => Float::Up,
            std::cmp::Ordering::Equal => Float::None,
        }
    }

    fn compatible(&self, a: &Player, b: &Player) -> bool {
        // Over half of what could have been scored so far.
        let top = self.played * self.points.win.max(self.points.draw) / 2;
        a.forbidden.binary_search(&(b.number as usize - 1)).is_err()
            && (!a.absolute()
                || !b.absolute()
                || a.preference != b.preference
                || (self.played >= self.total.wrapping_sub(1) && (a.score > top || b.score > top)))
    }

    /// Colour of `a` against `b`, when history or preferences settle it.
    fn neutral_color(&self, a: &Player, b: &Player) -> Option<Color> {
        if preferences_fit(a.preference, b.preference) {
            a.preference.or(b.preference.map(invert))
        } else if a.absolute() && (a.imbalance > b.imbalance || !b.absolute()) {
            a.preference
        } else if b.absolute() && (b.imbalance > a.imbalance || !a.absolute()) {
            b.preference.map(invert)
        } else if a.strong && !b.strong {
            a.preference
        } else if b.strong && !a.strong {
            b.preference.map(invert)
        } else {
            // The most recent round in which their colours differed.
            a.colors
                .iter()
                .rev()
                .zip(b.colors.iter().rev())
                .find(|(x, y)| x != y)
                .map(|(_, &y)| y)
        }
    }

    fn color(&self, a: &Player, b: &Player) -> Color {
        if let Some(color) = self.neutral_color(a, b) {
            return color;
        }
        let a_higher = (a.score, b.rank) > (b.score, a.rank);
        match a.preference {
            None => {
                let higher = if a_higher { a } else { b };
                // Odd pairing numbers (from one) get the initial colour.
                let higher_color = if higher.rank & 1 == 1 { invert(self.first) } else { self.first };
                if a_higher { higher_color } else { invert(higher_color) }
            }
            Some(preference) => {
                if a_higher {
                    preference
                } else {
                    invert(b.preference.unwrap_or(preference))
                }
            }
        }
    }
}

/// Bit widths and positions shared by every edge weight of one round.
struct Layout {
    /// Bits of the largest score group.
    size_bits: u32,
    /// Bits of the "which score groups" fields.
    groups_bits: u32,
    /// Bit of each score inside such a field, indexed by score.
    shift: Vec<u32>,
    played: u32,
}

impl Layout {
    fn new(event: &Event, sorted: &[usize]) -> Self {
        let top = sorted.first().map_or(0, |&p| event.players[p].score) as usize;
        let mut shift = vec![0; top + 1];
        let (mut groups_bits, mut largest, mut run) = (0, 0usize, 0usize);
        for i in (0..sorted.len()).rev() {
            run += 1;
            let score = event.players[sorted[i]].score;
            if i == 0 || score < event.players[sorted[i - 1]].score {
                shift[score as usize] = groups_bits;
                groups_bits += bits(run);
                largest = largest.max(run);
                run = 0;
            }
        }
        Layout { size_bits: bits(largest), groups_bits, shift, played: event.played }
    }

    /// Total width of a weight built by `edge_weight`.
    fn width(&self) -> u32 {
        let (s, g) = (self.size_bits, self.groups_bits);
        let mut width = 2 + 8 * s + 2 * g + 1;
        if self.played > 0 {
            width += 2 * s + 2 * g;
        }
        if self.played > 1 {
            width += 2 * s + 2 * g;
        }
        width + 3 * s
    }
}

fn bits(mut value: usize) -> u32 {
    let mut result = 0;
    while value > 0 {
        result += 1;
        value >>= 1;
    }
    result
}

struct Pairer<'a, const N: usize> {
    event: &'a Event,
    layout: Layout,
    max: W<N>,
}

/// Facts about the bye assignee that the first bracket depends on.
#[derive(Clone, Copy, Default)]
struct Bye<'r> {
    score: u32,
    single_downfloater: bool,
    /// Rank of each count of played games.
    ranks: &'r [u64],
}

impl<const N: usize> Pairer<'_, N> {
    fn player(&self, index: usize) -> &Player {
        &self.event.players[index]
    }

    /// The weight of pairing `higher` with `lower` in the current bracket.
    fn edge_weight(&self, higher: &Player, lower: &Player, current: bool, next: bool, bye: Bye) -> W<N> {
        if !self.event.compatible(higher, lower) {
            return W::ZERO;
        }
        let Layout { size_bits: s, groups_bits: g, ref shift, played } = self.layout;
        let is_candidate = |p: &Player| p.bye_eligible && p.score <= bye.score;
        // Completion requirement and bye eligibility.
        let mut r = W::<N>::small(1 + u64::from(!is_candidate(higher)) + u64::from(!is_candidate(lower)));

        // Pairs, then scores paired, in the current bracket and the next.
        for inside in [current, next] {
            r = r.shl(s);
            r.or_small(u64::from(inside));
            r = r.shl(g);
            if inside {
                r.set_bit(shift[higher.score as usize]);
            }
        }

        // Unplayed games of the bye assignee.
        r = r.shl(s).shl(s);
        if bye.single_downfloater {
            if higher.score == bye.score {
                r.or_small(bye.ranks[higher.played_games as usize]);
            }
            if lower.score == bye.score {
                r = r.add_small(bye.ranks[lower.played_games as usize]);
            }
        }

        // Colour preferences.
        let (a, b) = (lower, higher);
        let color_bits = [
            !a.absolute_imbalance() || !b.absolute_imbalance() || a.preference != b.preference,
            !a.absolute()
                || !b.absolute()
                || a.preference != b.preference
                || if a.imbalance == b.imbalance {
                    a.repeated.is_none() || a.repeated != b.repeated
                } else {
                    (if a.imbalance > b.imbalance { b } else { a }).repeated != a.preference.map(invert)
                },
            preferences_fit(a.preference, b.preference),
            (!a.strong && !a.absolute())
                || (!b.strong && !b.absolute())
                || (a.absolute() && b.absolute())
                || a.preference != b.preference,
        ];
        for bit in color_bits {
            r = r.shl(s);
            r.or_small(u64::from(current && bit));
        }

        let down = higher.score <= lower.score;
        let up = higher.score > lower.score;
        // Repeated downfloaters and upfloaters: counts first, then scores.
        for back in 0..played.min(2) as usize {
            r = r.shl(s);
            if current {
                r.or_small(u64::from(lower.floats[back] == Float::Down));
                r = r.add_small(u64::from(down && higher.floats[back] == Float::Down));
            }
            r = r.shl(s);
            if current {
                r.or_small(u64::from(!(up && lower.floats[back] == Float::Up)));
            }
        }
        for back in 0..played.min(2) as usize {
            r = r.shl(g);
            if current {
                for p in [lower, higher] {
                    if p.floats[back] == Float::Down {
                        let mut one = W::<N>::ZERO;
                        one.set_bit(shift[p.score as usize]);
                        r = r.add(&one);
                    }
                }
            }
            r = r.shl(g);
            if current && !(lower.floats[back] == Float::Up && up) {
                r.set_bit(shift[higher.score as usize]);
            }
        }

        // Room for the ordering rules applied while finalising a bracket.
        r.shl(s).shl(s).shl(s).shl(1)
    }

    fn run(&self, sorted: &[usize]) -> Result<Vec<(usize, Option<usize>)>, Error> {
        let n = sorted.len();
        let score = |v: usize| self.player(sorted[v]).score;
        let top_score = if n > 0 { score(0) } else { 0 };
        let odd = n % 2 == 1;
        let mut matcher = Matcher::<N>::new(n);

        // Weights that only ask for a complete pairing with a suitable bye.
        for i in 0..n {
            let player = self.player(sorted[i]);
            for j in 0..i {
                let opponent = self.player(sorted[j]);
                let weight = if odd {
                    if self.event.compatible(player, opponent) {
                        let w = W::<N>::small(
                            1 + u64::from(!player.bye_eligible) + u64::from(!opponent.bye_eligible),
                        );
                        let mut w = w.shl(self.layout.groups_bits);
                        w.or_small(u64::from(
                            self.layout.shift[player.score as usize] + self.layout.shift[opponent.score as usize],
                        ));
                        let mut w = w.shl(self.layout.size_bits);
                        w.or_small(u64::from(player.score >= top_score));
                        w
                    } else {
                        W::ZERO
                    }
                } else {
                    self.edge_weight(opponent, player, false, false, Bye::default())
                };
                matcher.set_weight(i, j, weight);
            }
        }
        matcher.solve();
        let mut matching = matcher.matching();
        let unmatched: Vec<usize> = (0..n).filter(|&v| matching[v] == v).collect();
        if unmatched.len() > 1 || unmatched.iter().any(|&v| !self.player(sorted[v]).bye_eligible) {
            return Err(Error::NoValidPairing(
                "The players could not be simultaneously matched while satisfying all absolute criteria."
                    .into(),
            ));
        }

        let mut bye_score = 0;
        let mut single_downfloater = false;
        let mut ranks = vec![0u64; self.event.played as usize + 1];
        if odd {
            bye_score = unmatched.first().map_or(0, |&v| score(v));
            single_downfloater = bye_score >= top_score
                && (0..n).take_while(|&v| score(v) >= top_score).all(|v| score(matching[v]) >= top_score);
            let mut counts: Vec<u32> = (0..n)
                .filter(|&v| score(v) == bye_score)
                .map(|v| self.player(sorted[v]).played_games)
                .collect();
            counts.sort_unstable_by(|a, b| b.cmp(a));
            for (rank, &count) in counts.iter().enumerate() {
                ranks[count as usize] = rank as u64;
            }
            let bye = Bye { score: bye_score, single_downfloater, ranks: &ranks };
            for i in 0..n {
                for j in 0..i {
                    let weight =
                        self.edge_weight(self.player(sorted[j]), self.player(sorted[i]), false, false, bye);
                    matcher.set_weight(i, j, weight);
                }
            }
        }

        let mut partner: Vec<Option<usize>> = vec![None; n];
        // The bracket under work: moved down players, then the score group, then
        // the next one. Entries are positions in `sorted`.
        let mut bracket: Vec<usize> = (0..n).take_while(|&v| score(v) >= top_score).collect();
        let mut next_vertex = bracket.len();
        let mut matched = vec![false; n];
        // Moved down players in the bracket, and the first vertex of its group.
        let mut group_begin = 0;
        let mut group_begin_vertex = 0;

        while bracket.len() > 1 || next_vertex < n {
            let next_begin = bracket.len();
            let next_begin_vertex = group_begin_vertex + (next_begin - group_begin);
            let group_start = next_vertex;
            while next_vertex < n && score(next_vertex) >= score(group_start) {
                let last = *bracket.last().expect("bracket");
                debug_assert_eq!(last + 1, next_vertex);
                bracket.push(next_vertex);
                next_vertex += 1;
            }
            let in_group = |vertex: usize| vertex >= group_begin_vertex && vertex < next_begin_vertex;

            // The weight of a pair in this bracket, for larger positions from the
            // score group on. It is worked out again at each use: kept, these
            // weights would take half as much memory as the matcher's own.
            let bye = Bye { score: bye_score, single_downfloater, ranks: &ranks };
            let mut dropped: Vec<Vec<bool>> = (0..bracket.len()).map(|larger| vec![false; larger]).collect();
            let base = |dropped: &[Vec<bool>], larger: usize, smaller: usize| {
                if dropped[larger][smaller] {
                    return W::ZERO;
                }
                self.edge_weight(
                    self.player(sorted[bracket[smaller]]),
                    self.player(sorted[bracket[larger]]),
                    larger < next_begin,
                    larger >= next_begin,
                    bye,
                )
            };
            // Two players moved down never meet: had that helped, they would have
            // in the bracket of the lower one, for one more pair there. Weights
            // from that bracket would count as pairs of this one, more than the
            // fields have room for.
            for larger in 0..group_begin {
                for smaller in 0..larger {
                    matcher.set_weight(bracket[larger], bracket[smaller], W::ZERO);
                }
            }
            for larger in group_begin..bracket.len() {
                for smaller in 0..larger {
                    matcher.set_weight(bracket[larger], bracket[smaller], base(&dropped, larger, smaller));
                }
            }
            matcher.solve();
            matching = matcher.matching();

            // Which of the moved down players get paired here.
            let (mut moved_score, mut remaining, mut to_match) = (0, 0usize, 0usize);
            for position in 0..group_begin {
                if position == 0 || score(bracket[position]) < moved_score {
                    moved_score = score(bracket[position]);
                    let same = (position..bracket.len())
                        .take_while(|&p| score(bracket[p]) >= moved_score);
                    remaining = same.clone().count();
                    to_match = same.filter(|&p| in_group(matching[bracket[p]])).count();
                }
                if to_match == 0 {
                    continue;
                }
                let vertex = bracket[position];
                if remaining <= to_match {
                    matched[vertex] = true;
                    continue;
                }
                remaining -= 1;
                if !in_group(matching[vertex]) {
                    for opponent in group_begin..next_begin {
                        let mut weight = base(&dropped, opponent, position);
                        if !weight.is_zero() {
                            weight.or_small(1);
                            matcher.set_weight(vertex, bracket[opponent], weight);
                        }
                    }
                    matcher.solve();
                    matching = matcher.matching();
                }
                if in_group(matching[vertex]) {
                    matched[vertex] = true;
                    to_match -= 1;
                    for opponent in group_begin..next_begin {
                        let mut weight = base(&dropped, opponent, position);
                        if !weight.is_zero() {
                            weight.or_small((next_begin - group_begin) as u64);
                            matcher.set_weight(vertex, bracket[opponent], weight.add_small(1));
                        }
                    }
                }
            }

            // Their opponents.
            for position in 0..group_begin {
                let vertex = bracket[position];
                if !matched[vertex] {
                    continue;
                }
                let mut addend = bracket.len() as u64;
                for opponent in (group_begin..next_begin).rev() {
                    let other = bracket[opponent];
                    let weight = base(&dropped, opponent, position);
                    if !matched[other] && !weight.is_zero() {
                        matcher.set_weight(vertex, other, weight.add_small(addend));
                        addend += 1;
                    }
                }
                matcher.solve();
                matching = matcher.matching();
                let other = matching[vertex];
                matched[other] = true;
                self.finalize(&mut matcher, n, vertex, other);
            }

            // The remainder of the score group.
            let mut remainder: Vec<usize> = Vec::new();
            let mut pairs = 0;
            for position in group_begin..next_begin {
                let vertex = bracket[position];
                if matching[vertex] < group_begin_vertex {
                    continue;
                }
                remainder.push(position);
                if matching[vertex] < vertex {
                    pairs += 1;
                }
            }
            let size = self.layout.size_bits;
            // Prefer few exchanges, then small differences of exchanged numbers.
            let ordered = |weight: W<N>, smaller_index: usize, pairs: usize| {
                if weight.is_zero() {
                    return weight;
                }
                let flag = W::<N>::small(u64::from(smaller_index < pairs));
                let addend = flag.shl(size).shl(size).sub_small(smaller_index as u64).shl(1);
                weight.add(&addend)
            };
            for &opponent in &remainder {
                for (index, &player) in remainder.iter().enumerate() {
                    if opponent <= player {
                        break;
                    }
                    let weight = ordered(base(&dropped, opponent, player), index, pairs);
                    matcher.set_weight(bracket[player], bracket[opponent], weight);
                }
            }
            matcher.solve();
            matching = matcher.matching();

            let paired_up =
                |matching: &[usize], v: usize| matching[v] > v && matching[v] < next_begin_vertex;
            let exchanges = remainder
                .iter()
                .take(pairs)
                .filter(|&&p| !paired_up(&matching, bracket[p]))
                .count();

            // Lower players of the upper half to send down, where possible.
            let mut left = exchanges;
            let mut i = pairs;
            while i > 0 && left > 0 {
                i -= 1;
                let player = remainder[i];
                let vertex = bracket[player];
                if paired_up(&matching, vertex) {
                    for &opponent in &remainder[i + 1..] {
                        let weight = ordered(base(&dropped, opponent, player), i, pairs);
                        if !weight.is_zero() {
                            matcher.set_weight(vertex, bracket[opponent], weight.sub_small(1));
                        }
                    }
                    matcher.solve();
                    matching = matcher.matching();
                }
                let exchange = !paired_up(&matching, vertex);
                left -= usize::from(exchange);
                for &opponent in &remainder[i + 1..] {
                    if exchange {
                        dropped[opponent][player] = true;
                    }
                    matcher.set_weight(vertex, bracket[opponent], ordered(base(&dropped, opponent, player), i, pairs));
                }
            }

            // Higher players of the lower half to bring up, where possible.
            let mut left = exchanges;
            let mut i = pairs;
            while i < remainder.len() && left > 1 {
                let player = remainder[i];
                let vertex = bracket[player];
                let already = paired_up(&matching, vertex);
                if !already {
                    for &opponent in &remainder[i + 1..] {
                        let weight = ordered(base(&dropped, opponent, player), i, pairs);
                        if !weight.is_zero() {
                            matcher.set_weight(vertex, bracket[opponent], weight.add_small(1));
                        }
                    }
                    matcher.solve();
                    matching = matcher.matching();
                }
                if paired_up(&matching, vertex) {
                    left -= 1;
                    for &opponent in &remainder[..i] {
                        dropped[player][opponent] = true;
                        matcher.set_weight(vertex, bracket[opponent], W::ZERO);
                    }
                    for opponent in next_begin..bracket.len() {
                        dropped[opponent][player] = true;
                        matcher.set_weight(vertex, bracket[opponent], W::ZERO);
                    }
                }
                if !already {
                    for &opponent in &remainder[i + 1..] {
                        matcher.set_weight(vertex, bracket[opponent], ordered(base(&dropped, opponent, player), i, pairs));
                    }
                }
                i += 1;
            }

            // Fix who is exchanged and drop the bits used to find that out.
            for (i, &player) in remainder.iter().enumerate() {
                let vertex = bracket[player];
                for &opponent in &remainder[i + 1..] {
                    let other = bracket[opponent];
                    if !paired_up(&matching, vertex) || paired_up(&matching, other) {
                        dropped[opponent][player] = true;
                    }
                    matcher.set_weight(vertex, other, base(&dropped, opponent, player));
                }
            }

            // Opponents of the upper half, preferring higher ones.
            for &player in &remainder {
                let vertex = bracket[player];
                if !paired_up(&matching, vertex) {
                    continue;
                }
                let mut addend = 0u64;
                for &opponent in remainder.iter().rev() {
                    let other = bracket[opponent];
                    if opponent <= player || matched[other] {
                        continue;
                    }
                    let weight = base(&dropped, opponent, player);
                    if !weight.is_zero() {
                        matcher.set_weight(vertex, other, weight.add_small(addend));
                    }
                    addend += 1;
                }
                matcher.solve();
                matching = matcher.matching();
                let other = matching[vertex];
                matched[vertex] = true;
                matched[other] = true;
                self.finalize(&mut matcher, n, vertex, other);
            }

            // Everybody left over moves on to the next bracket.
            if group_start == n && next_begin - bracket[..next_begin].iter().filter(|&&v| matched[v]).count() > 1 {
                return Err(Error::Engine("more than one player is left over".into()));
            }
            single_downfloater = odd && group_start < n && bye_score >= score(group_start);
            let mut rest = Vec::new();
            let mut new_group_begin = 0;
            for (position, &vertex) in bracket.iter().enumerate() {
                if position < next_begin && matched[vertex] {
                    partner[vertex] = Some(matching[vertex]);
                    partner[matching[vertex]] = Some(vertex);
                } else {
                    rest.push(vertex);
                    if position < next_begin {
                        new_group_begin += 1;
                    }
                    if single_downfloater && score(matching[vertex]) < score(group_start) {
                        single_downfloater = false;
                    }
                }
            }
            bracket = rest;
            group_begin = new_group_begin;
            group_begin_vertex = next_begin_vertex;
        }

        Ok((0..n)
            .filter_map(|v| match partner[v] {
                Some(other) if sorted[v] < sorted[other] => Some((sorted[v], Some(sorted[other]))),
                Some(_) => None,
                None => Some((sorted[v], None)),
            })
            .collect())
    }

    /// Pins a decided pair by giving it the only edges of its two vertices.
    fn finalize(&self, matcher: &mut Matcher<N>, n: usize, a: usize, b: usize) {
        for other in 0..n {
            if other != a {
                matcher.set_weight(a, other, if other == b { self.max } else { W::ZERO });
            }
            if other != b {
                matcher.set_weight(b, other, if other == a { self.max } else { W::ZERO });
            }
        }
    }
}

fn pair_with<const N: usize>(event: &Event, layout: Layout, sorted: &[usize]) -> Result<Vec<(usize, Option<usize>)>, Error> {
    // The matcher stores eight bytes per ordered pair, and `run` one per pair.
    // In u64: 8 GiB does not fit a 32-bit usize, which wrapped to 0 and refused every field.
    let limit: u64 = if usize::BITS < 64 { 2 << 30 } else { 8 << 30 };
    if (sorted.len() as u64).pow(2).saturating_mul(9) > limit {
        return Err(Error::Engine("too many players for this build".into()));
    }
    let max = W::ones(layout.width());
    Pairer::<N> { event, layout, max }.run(sorted)
}

/// Same contract as `pair_next`.
pub fn pair(
    history: &[Vec<Round>],
    constraints: &Constraints,
    total_rounds: u32,
    first_color: Color,
    min_limbs: u32,
) -> Result<Vec<Board>, Error> {
    let event = Event::new(history, constraints, total_rounds, first_color);
    if total_rounds > 0 && event.played >= total_rounds {
        return Err(Error::Engine("all rounds have already been paired".into()));
    }
    let players = &event.players;
    let mut sorted: Vec<usize> = (0..players.len())
        .filter(|&i| players[i].games.len() <= event.played as usize)
        .collect();
    let present = |i: usize| !constraints.absent.iter().any(|(n, _)| *n as usize == i + 1);
    if !(0..players.len()).any(present) {
        return Err(Error::NoValidPairing("No player is available to be paired.".into()));
    }
    sorted.sort_by_key(|&i| (std::cmp::Reverse(players[i].score), players[i].rank));

    let layout = Layout::new(&event, &sorted);
    // Duals reach about twice the largest weight.
    let mut pairs = match (layout.width() + 4).div_ceil(64).max(min_limbs) {
        1 => pair_with::<1>(&event, layout, &sorted),
        2 => pair_with::<2>(&event, layout, &sorted),
        3 => pair_with::<3>(&event, layout, &sorted),
        4 => pair_with::<4>(&event, layout, &sorted),
        5 => pair_with::<5>(&event, layout, &sorted),
        6 => pair_with::<6>(&event, layout, &sorted),
        7 => pair_with::<7>(&event, layout, &sorted),
        8 => pair_with::<8>(&event, layout, &sorted),
        9 => pair_with::<9>(&event, layout, &sorted),
        10 => pair_with::<10>(&event, layout, &sorted),
        11 => pair_with::<11>(&event, layout, &sorted),
        12 => pair_with::<12>(&event, layout, &sorted),
        13..=14 => pair_with::<14>(&event, layout, &sorted),
        15..=16 => pair_with::<16>(&event, layout, &sorted),
        17..=20 => pair_with::<20>(&event, layout, &sorted),
        21..=24 => pair_with::<24>(&event, layout, &sorted),
        25..=32 => pair_with::<32>(&event, layout, &sorted),
        33..=40 => pair_with::<40>(&event, layout, &sorted),
        _ => Err(Error::Engine("too many score groups for this build".into())),
    }?;

    let mut boards: Vec<(usize, Option<usize>)> = pairs
        .drain(..)
        .map(|(a, b)| match b {
            Some(b) => match event.color(&players[a], &players[b]) {
                Color::White => (a, Some(b)),
                Color::Black => (b, Some(a)),
            },
            None => (a, None),
        })
        .collect();
    // Publication order: the bye last, then by the scores of the pair and the
    // rank of its higher player.
    boards.sort_by_key(|&(white, black)| {
        let Some(black) = black else {
            return (true, std::cmp::Reverse((0, 0)), 0);
        };
        let (w, b) = (&players[white], &players[black]);
        let (high, low) = if (w.score, b.rank) < (b.score, w.rank) { (b, w) } else { (w, b) };
        (false, std::cmp::Reverse((high.score, low.score)), high.rank)
    });
    Ok(boards
        .into_iter()
        .map(|(a, b)| Board { white: players[a].number, black: b.map(|b| players[b].number) })
        .collect())
}

/// Colour preferences and floats of every player, for the arbiter's checklist.
pub(crate) fn states(history: &[Vec<Round>], total: u32, acceleration: Vec<Vec<u32>>, points: crate::Points) -> Vec<PlayerState> {
    let constraints = Constraints { acceleration, points, ..Constraints::default() };
    Event::new(history, &constraints, total, Color::White).states()
}

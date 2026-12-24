//! Maximum weight matching on a dense graph whose weights change between
//! solves (Edmonds' blossom algorithm, primal-dual).
//!
//! The solution and its duals are kept from one solve to the next. A weight
//! change only disturbs the two vertices concerned, so the next solve grows one
//! search tree for each vertex that lost its partner instead of starting over.
//!
//! Invariants between solves: every dual is non-negative, every edge has
//! `dual[a] + dual[b] + (duals of blossoms holding both) >= 2 * weight`, and
//! matched edges are tight. After `solve`, unmatched vertices have dual zero,
//! which makes the matching optimal. Edges of weight zero do not exist.

use crate::weight::{Packed, Table, W};

pub const NONE: usize = usize::MAX;

const FREE: u8 = 0;
const OUTER: u8 = 1;
const INNER: u8 = 2;

/// An odd cycle of nodes. Node ids below `n` are vertices, the rest blossoms.
#[derive(Default)]
struct Blossom<const N: usize> {
    /// Cycle order; the first child holds the base.
    children: Vec<usize>,
    /// `edges[i]` joins a vertex of child `i` to one of child `i + 1`.
    edges: Vec<(usize, usize)>,
    members: Vec<usize>,
    base: usize,
    dual: Option<W<N>>,
}

pub struct Matcher<const N: usize> {
    n: usize,
    /// Twice each edge weight, the form slacks need: the low bits as they are
    /// and the place of the rest in `highs`. Players with the same record give
    /// the same weights but for the low bits, so there are few of those.
    weights: Vec<Packed>,
    highs: Table<N>,
    dual: Vec<W<N>>,
    mate: Vec<usize>,
    /// Outermost node holding each vertex.
    top: Vec<usize>,
    parent: Vec<usize>,
    blossoms: Vec<Blossom<N>>,
    unused: Vec<usize>,
    // Search state of the current tree.
    label: Vec<u8>,
    /// For an inner node, the edge (outer vertex, own vertex) that reached it.
    link: Vec<(usize, usize)>,
    /// Per non-outer vertex, its tightest outer neighbour and that slack.
    near: Vec<usize>,
    near_slack: Vec<W<N>>,
    /// Per outer vertex, its tightest edge to an outer vertex of another node:
    /// a key and that vertex. A key is the slack plus `shrunk`, so that dual
    /// adjustments leave it unchanged.
    peer: Vec<(W<N>, usize)>,
    /// The outer blossom with the most vertices, once there is one. An edge
    /// has two ends and needs watching from one of them, so this node's own
    /// `peer` entries are not kept up.
    largest: usize,
    /// Per other outer node, the least of its vertices' `peer`, with both ends.
    best: Vec<(W<N>, usize, usize)>,
    /// How much the slack of every outer-outer edge has fallen in this search.
    shrunk: W<N>,
    outer: Vec<usize>,
}

impl<const N: usize> Matcher<N> {
    pub fn new(n: usize) -> Self {
        let nodes = 2 * n;
        Matcher {
            n,
            weights: vec![Packed::ZERO; n * n],
            highs: Table::new(),
            dual: vec![W::ZERO; n],
            mate: vec![NONE; n],
            top: (0..n).collect(),
            parent: vec![NONE; nodes],
            blossoms: (0..n).map(|_| Blossom::default()).collect(),
            unused: (n..nodes).rev().collect(),
            label: vec![FREE; nodes],
            link: vec![(NONE, NONE); nodes],
            near: vec![NONE; n],
            near_slack: vec![W::ZERO; n],
            peer: vec![(W::ZERO, NONE); n],
            largest: NONE,
            best: vec![(W::ZERO, NONE, NONE); nodes],
            shrunk: W::ZERO,
            outer: Vec::with_capacity(n),
        }
    }

    /// The partner of every vertex; an unmatched vertex maps to itself.
    pub fn matching(&self) -> Vec<usize> {
        (0..self.n).map(|v| if self.mate[v] == NONE { v } else { self.mate[v] }).collect()
    }

    #[inline]
    fn weight(&self, a: usize, b: usize) -> W<N> {
        self.highs.unpack(self.weights[a * self.n + b])
    }

    fn base(&self, node: usize) -> usize {
        if node < self.n { node } else { self.blossoms[node - self.n].base }
    }

    fn members(&self, node: usize) -> Vec<usize> {
        if node < self.n { vec![node] } else { self.blossoms[node - self.n].members.clone() }
    }

    /// Slack of an edge between two different top nodes.
    #[inline]
    fn slack(&self, a: usize, b: usize) -> W<N> {
        self.dual[a].add(&self.dual[b]).sub(&self.weight(a, b))
    }

    fn unmatch(&mut self, v: usize) {
        let other = self.mate[v];
        if other != NONE {
            self.mate[v] = NONE;
            self.mate[other] = NONE;
        }
    }

    /// Breaks up every blossom holding `v`, moving their duals onto members.
    fn dissolve(&mut self, v: usize) {
        while self.top[v] != v {
            let node = self.top[v];
            let index = node - self.n;
            let blossom = std::mem::take(&mut self.blossoms[index]);
            let half = blossom.dual.unwrap_or(W::ZERO).half();
            if !half.is_zero() {
                for &m in &blossom.members {
                    self.dual[m] = self.dual[m].add(&half);
                }
                // The edge leaving the blossom is no longer tight.
                self.unmatch(blossom.base);
            }
            for &child in &blossom.children {
                self.parent[child] = NONE;
                for m in self.members(child) {
                    self.top[m] = child;
                }
            }
            self.unused.push(node);
        }
    }

    pub fn set_weight(&mut self, a: usize, b: usize, w: W<N>) {
        debug_assert_ne!(a, b);
        let twice = w.add(&w);
        let packed = self.highs.pack(&twice);
        let n = self.n;
        if self.weights[a * n + b] == packed {
            return;
        }
        self.weights[a * n + b] = packed;
        self.weights[b * n + a] = packed;
        if self.top[a] == a && self.top[b] == b {
            let sum = self.dual[a].add(&self.dual[b]);
            if self.mate[a] == b {
                if sum == twice && !w.is_zero() {
                    return;
                }
            } else if sum >= twice {
                return;
            }
        } else {
            self.dissolve(a);
            self.dissolve(b);
        }
        let sum = self.dual[a].add(&self.dual[b]);
        if sum < twice {
            self.unmatch(a);
            self.dual[a] = self.dual[a].add(&twice.sub(&sum));
        } else if self.mate[a] == b && (sum != twice || w.is_zero()) {
            self.unmatch(a);
        }
    }

    /// Restores optimality after weight changes.
    pub fn solve(&mut self) {
        for v in 0..self.n {
            if self.mate[v] == NONE && !self.dual[v].is_zero() && self.base(self.top[v]) == v {
                self.search(v);
            }
        }
    }

    /// Offers the edge from outer vertex `x` of `node` to outer vertex `y`.
    #[inline]
    fn offer(&mut self, node: usize, x: usize, y: usize, key: W<N>) {
        if self.peer[x].1 == NONE || key < self.peer[x].0 {
            self.peer[x] = (key, y);
            if self.best[node].1 == NONE || key < self.best[node].0 {
                self.best[node] = (key, x, y);
            }
        }
    }

    /// Marks a top node outer and offers its edges to everybody else.
    fn make_outer(&mut self, node: usize) {
        self.label[node] = OUTER;
        self.best[node] = (W::ZERO, NONE, NONE);
        for x in self.members(node) {
            self.scan(x);
        }
    }

    /// Finds the `peer` of an outer vertex whose last one joined its own node.
    fn renew_peer(&mut self, x: usize) {
        let node = self.top[x];
        let mut peer = (W::ZERO, NONE);
        for &y in &self.outer {
            if self.top[y] == node || self.weights[x * self.n + y] == Packed::ZERO {
                continue;
            }
            let key = self.slack(x, y).add(&self.shrunk);
            if peer.1 == NONE || key < peer.0 {
                peer = (key, y);
            }
        }
        self.peer[x] = peer;
    }

    fn scan(&mut self, x: usize) {
        self.outer.push(x);
        self.peer[x] = (W::ZERO, NONE);
        let node = self.top[x];
        for y in 0..self.n {
            let other = self.top[y];
            if other == node || self.weights[x * self.n + y] == Packed::ZERO {
                continue;
            }
            let slack = self.slack(x, y);
            if self.label[other] != OUTER {
                if self.near[y] == NONE || slack < self.near_slack[y] {
                    self.near[y] = x;
                    self.near_slack[y] = slack;
                }
            } else {
                let key = slack.add(&self.shrunk);
                self.offer(node, x, y, key);
                self.offer(other, y, x, key);
            }
        }
    }

    /// One search tree rooted at the unmatched vertex `root`; ends with the
    /// matching larger, or with an unmatched vertex whose dual is zero.
    fn search(&mut self, root: usize) {
        self.label.fill(FREE);
        self.near.fill(NONE);
        self.outer.clear();
        self.shrunk = W::ZERO;
        self.largest = NONE;
        self.make_outer(self.top[root]);

        loop {
            // The largest dual step before something becomes tight.
            let mut low = NONE;
            for &x in &self.outer {
                if low == NONE || self.dual[x] < self.dual[low] {
                    low = x;
                }
            }
            let mut delta = self.dual[low];
            let (mut to_free, mut to_exposed, mut to_outer, mut blossom) = (NONE, NONE, NONE, NONE);
            let (mut free_min, mut peer_min, mut blossom_min) = (W::ZERO, W::ZERO, W::ZERO);
            for v in 0..self.n {
                let node = self.top[v];
                match self.label[node] {
                    FREE if self.near[v] != NONE => {
                        let exposed = self.mate[self.base(node)] == NONE;
                        let slot = if exposed { &mut to_exposed } else { &mut to_free };
                        let better = *slot == NONE || self.near_slack[v] < self.near_slack[*slot];
                        if better {
                            *slot = v;
                        }
                    }
                    OUTER if node != self.largest && self.base(node) == v && self.best[node].1 != NONE => {
                        let slack = self.best[node].0.sub(&self.shrunk);
                        if to_outer == NONE || slack < peer_min {
                            to_outer = node;
                            peer_min = slack;
                        }
                    }
                    INNER if node >= self.n && self.base(node) == v => {
                        let dual = self.blossoms[node - self.n].dual.unwrap();
                        if blossom == NONE || dual < blossom_min {
                            blossom = node;
                            blossom_min = dual;
                        }
                    }
                    _ => {}
                }
            }
            for v in [to_exposed, to_free] {
                if v != NONE && (free_min.is_zero() || self.near_slack[v] < free_min) {
                    free_min = self.near_slack[v];
                }
                if v != NONE && self.near_slack[v] < delta {
                    delta = self.near_slack[v];
                }
            }
            if to_outer != NONE && peer_min.half() < delta {
                delta = peer_min.half();
            }
            if blossom != NONE && blossom_min.half() < delta {
                delta = blossom_min.half();
            }

            if !delta.is_zero() {
                self.adjust(&delta);
            }

            if self.dual[low].is_zero() {
                self.augment(low, NONE);
                return;
            }
            if to_exposed != NONE && self.near_slack[to_exposed].is_zero() {
                let x = self.near[to_exposed];
                self.rebase(self.top[to_exposed], to_exposed);
                self.mate[to_exposed] = x;
                self.augment(x, to_exposed);
                return;
            }
            if to_outer != NONE && self.best[to_outer].0 == self.shrunk {
                let (_, x, y) = self.best[to_outer];
                self.shrink(x, y);
            } else if to_free != NONE && self.near_slack[to_free].is_zero() {
                let node = self.top[to_free];
                self.label[node] = INNER;
                self.link[node] = (self.near[to_free], to_free);
                let next = self.top[self.mate[self.base(node)]];
                self.make_outer(next);
            } else if blossom != NONE && self.blossoms[blossom - self.n].dual.unwrap().is_zero() {
                self.expand(blossom);
            }
        }
    }

    fn adjust(&mut self, delta: &W<N>) {
        let twice = delta.add(delta);
        self.shrunk = self.shrunk.add(&twice);
        for v in 0..self.n {
            let node = self.top[v];
            match self.label[node] {
                OUTER => self.dual[v] = self.dual[v].sub(delta),
                INNER => self.dual[v] = self.dual[v].add(delta),
                _ => {
                    if self.near[v] != NONE {
                        self.near_slack[v] = self.near_slack[v].sub(delta);
                    }
                }
            }
            if node >= self.n && self.base(node) == v {
                let dual = self.blossoms[node - self.n].dual.as_mut().unwrap();
                match self.label[node] {
                    OUTER => *dual = dual.add(&twice),
                    INNER => *dual = dual.sub(&twice),
                    _ => {}
                }
            }
        }
    }

    /// Flips the tree path from outer vertex `x` up to the root, leaving `x`
    /// matched to `partner`.
    fn augment(&mut self, mut x: usize, mut partner: usize) {
        loop {
            let node = self.top[x];
            let old_mate = self.mate[self.base(node)];
            self.rebase(node, x);
            self.mate[x] = partner;
            if old_mate == NONE {
                return;
            }
            let inner = self.top[old_mate];
            let (u, v) = self.link[inner];
            self.rebase(inner, v);
            self.mate[v] = u;
            x = u;
            partner = v;
        }
    }

    /// Rearranges the matching inside `node` so that `v` becomes its base.
    fn rebase(&mut self, node: usize, v: usize) {
        if node < self.n {
            return;
        }
        let index = node - self.n;
        if self.blossoms[index].base == v {
            return;
        }
        let mut child = v;
        while self.parent[child] != node {
            child = self.parent[child];
        }
        let children = self.blossoms[index].children.clone();
        let edges = self.blossoms[index].edges.clone();
        let k = children.len();
        let i = children.iter().position(|&c| c == child).unwrap();
        let pairs: Vec<usize> = if i % 2 == 0 {
            (0..i).step_by(2).collect()
        } else {
            (i + 1..k).step_by(2).collect()
        };
        for j in pairs {
            let (a, b) = edges[j];
            self.rebase(children[j], a);
            self.rebase(children[(j + 1) % k], b);
            self.mate[a] = b;
            self.mate[b] = a;
        }
        self.rebase(child, v);
        let blossom = &mut self.blossoms[index];
        blossom.children.rotate_left(i);
        blossom.edges.rotate_left(i);
        blossom.base = v;
    }

    /// The tree path from outer node `node` to the root: nodes, and the edges
    /// leading from each to the next.
    fn path(&self, mut node: usize) -> (Vec<usize>, Vec<(usize, usize)>) {
        let (mut nodes, mut edges) = (vec![node], Vec::new());
        loop {
            let base = self.base(node);
            let mate = self.mate[base];
            if mate == NONE {
                return (nodes, edges);
            }
            let inner = self.top[mate];
            let (u, v) = self.link[inner];
            edges.push((base, mate));
            edges.push((v, u));
            node = self.top[u];
            nodes.push(inner);
            nodes.push(node);
        }
    }

    /// Works out `best` of `node` from its vertices `inside`, looking for a new
    /// `peer` where the old one joined the node, or everywhere.
    fn renew_best(&mut self, node: usize, inside: Vec<usize>, all: bool) {
        self.best[node] = (W::ZERO, NONE, NONE);
        for x in inside {
            if all || (self.peer[x].1 != NONE && self.top[self.peer[x].1] == node) {
                self.renew_peer(x);
            }
            let (key, y) = self.peer[x];
            if y != NONE && (self.best[node].1 == NONE || key < self.best[node].0) {
                self.best[node] = (key, x, y);
            }
        }
    }

    /// Turns the odd cycle closed by the tight edge `x`-`y` into an outer node.
    fn shrink(&mut self, x: usize, y: usize) {
        let (mut a, mut a_edges) = self.path(self.top[x]);
        let (mut b, mut b_edges) = self.path(self.top[y]);
        // Cut both paths at the closest common node.
        while a.len() > 1 && b.len() > 1 && a[a.len() - 2] == b[b.len() - 2] {
            a.pop();
            b.pop();
            a_edges.pop();
            b_edges.pop();
        }
        let shared = a.iter().position(|node| b.contains(node)).unwrap();
        let in_b = b.iter().position(|&node| node == a[shared]).unwrap();
        a.truncate(shared + 1);
        a_edges.truncate(shared);
        b.truncate(in_b);
        b_edges.truncate(in_b);

        let mut children: Vec<usize> = a.into_iter().rev().collect();
        let mut edges: Vec<(usize, usize)> = a_edges.into_iter().rev().map(|(p, q)| (q, p)).collect();
        edges.push((x, y));
        children.extend(b);
        edges.extend(b_edges);

        let id = self.unused.pop().expect("blossom ids");
        let base = self.base(children[0]);
        let mut members = Vec::new();
        let mut newly_outer = Vec::new();
        let mut outer = Vec::new();
        for &child in &children {
            let inside = self.members(child);
            if self.label[child] == INNER {
                newly_outer.extend_from_slice(&inside);
            } else {
                outer.extend_from_slice(&inside);
            }
            members.extend(inside);
            self.parent[child] = id;
        }
        for &m in &members {
            self.top[m] = id;
        }
        self.parent[id] = NONE;
        self.label[id] = OUTER;
        if id - self.n >= self.blossoms.len() {
            self.blossoms.resize_with(id - self.n + 1, Blossom::default);
        }
        let size = members.len();
        self.blossoms[id - self.n] =
            Blossom { children, edges, members, base, dual: Some(W::ZERO) };
        self.best[id] = (W::ZERO, NONE, NONE);
        let before = self.largest;
        let holds_largest = before != NONE && self.parent[before] == id;
        if before == NONE || holds_largest || size >= self.blossoms[before - self.n].members.len() {
            self.largest = id;
            if before != NONE && !holds_largest {
                self.renew_best(before, self.members(before), true);
            }
        } else {
            self.renew_best(id, outer, false);
        }
        for v in newly_outer {
            self.scan(v);
        }
    }

    /// Replaces an inner blossom of zero dual by its children.
    fn expand(&mut self, node: usize) {
        let index = node - self.n;
        let blossom = std::mem::take(&mut self.blossoms[index]);
        let (u, v) = self.link[node];
        let children = blossom.children;
        let edges = blossom.edges;
        let k = children.len();
        let mut entry = v;
        while self.parent[entry] != node {
            entry = self.parent[entry];
        }
        let i = children.iter().position(|&c| c == entry).unwrap();
        for &child in &children {
            self.parent[child] = NONE;
            self.label[child] = FREE;
            for m in self.members(child) {
                self.top[m] = child;
            }
        }
        self.unused.push(node);
        self.label[entry] = INNER;
        self.link[entry] = (u, v);
        // Walk the even side of the cycle from the entry child to the base child.
        let mut outer = Vec::new();
        let mut j = i;
        while j != 0 {
            if i % 2 == 0 {
                outer.push(children[j - 1]);
                let (p, q) = edges[j - 2];
                self.label[children[j - 2]] = INNER;
                self.link[children[j - 2]] = (q, p);
                j -= 2;
            } else {
                outer.push(children[j + 1]);
                let (p, q) = edges[j + 1];
                let next = (j + 2) % k;
                self.label[children[next]] = INNER;
                self.link[children[next]] = (p, q);
                j = next;
            }
        }
        for child in outer {
            self.make_outer(child);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Best total over all matchings, by exhaustion.
    fn brute(w: &[Vec<u64>], used: u32, from: usize) -> u64 {
        let n = w.len();
        let Some(a) = (from..n).find(|a| used & (1 << a) == 0) else { return 0 };
        let mut best = brute(w, used | 1 << a, a + 1);
        for b in a + 1..n {
            if used & (1 << b) == 0 && w[a][b] > 0 {
                best = best.max(w[a][b] + brute(w, used | 1 << a | 1 << b, a + 1));
            }
        }
        best
    }

    #[test]
    fn matches_exhaustive_search_while_weights_change() {
        check::<1>();
        check::<2>();
        check::<8>();
    }

    fn check<const N: usize>() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        for case in 0..3000 {
            let n = 2 + next(11) as usize;
            let range = if case % 2 == 0 { 4 } else { 1000 };
            // Within the bits kept in place, across them, and above them.
            let shift = [0, 35, 45][case % 3];
            let mut w = vec![vec![0u64; n]; n];
            let mut matcher = Matcher::<N>::new(n);
            for step in 0..12 {
                let changes = if step == 0 { n * n } else { 1 + next(n as u64) as usize };
                for _ in 0..changes {
                    let (a, b) = (next(n as u64) as usize, next(n as u64) as usize);
                    if a != b {
                        let value = if next(4) == 0 { 0 } else { next(range) };
                        w[a][b] = value;
                        w[b][a] = value;
                        matcher.set_weight(a, b, W::small(value).shl(shift));
                    }
                }
                matcher.solve();
                let mates = matcher.matching();
                let total: u64 = (0..n).filter(|&v| mates[v] > v).map(|v| w[v][mates[v]]).sum();
                assert!((0..n).all(|v| mates[mates[v]] == v));
                assert_eq!(total, brute(&w, 0, 0), "case {case} step {step} n {n}");
            }
        }
    }
}

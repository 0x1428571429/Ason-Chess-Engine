# Ason-Chess-Engine

**English** ·
[简体中文](docs/intro/zh-Hans.md) ·
[繁體中文](docs/intro/zh-Hant.md) ·
[Español](docs/intro/es.md) ·
[Français](docs/intro/fr.md) ·
[Deutsch](docs/intro/de.md) ·
[Italiano](docs/intro/it.md) ·
[Português](docs/intro/pt.md) ·
[Русский](docs/intro/ru.md) ·
[Українська](docs/intro/uk.md) ·
[Polski](docs/intro/pl.md) ·
[Nederlands](docs/intro/nl.md) ·
[Svenska](docs/intro/sv.md) ·
[Čeština](docs/intro/cs.md) ·
[Magyar](docs/intro/hu.md) ·
[Română](docs/intro/ro.md) ·
[Ελληνικά](docs/intro/el.md) ·
[Türkçe](docs/intro/tr.md) ·
[العربية](docs/intro/ar.md) ·
[हिन्दी](docs/intro/hi.md) ·
[Bahasa Indonesia](docs/intro/id.md) ·
[Tiếng Việt](docs/intro/vi.md) ·
[日本語](docs/intro/ja.md) ·
[한국어](docs/intro/ko.md)

An open-source engine that pairs chess tournaments under the FIDE Dutch Swiss
rules. It decides who plays whom; it does not play chess. It is a Rust library
with no dependencies. Up to v0.4.1 it was named open-pairing-engine.

## Why it is strong

- **An exact optimum, not trial and error.** The Dutch criteria are encoded, in
  their official order of priority, in one weight per possible pair. A maximum
  weight matching then gives the best round.
- **Fast.** An incremental Edmonds blossom solver continues from the last
  solution instead of starting over. In our measurements the slowest round was
  2.6 to 8 times faster than with bbpPairings: 5.9 s against 49 s for 1000 players
  ([data](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/data/bench.csv),
  Apple-silicon MacBook).
- **Runs anywhere.** The same code runs in desktop programs and, as
  WebAssembly, in the browser. Everything is computed locally, with no server.
- **Made for real tournaments.** Baku acceleration, absences, byes, forbidden
  pairs, and point systems such as 3/1/0.

```mermaid
%%{init: {"theme": "base", "themeVariables": {"xyChart": {"backgroundColor": "#ffffff", "plotColorPalette": "#6cb6ff"}}, "xyChart": {"showDataLabel": true, "width": 700, "height": 280}}}%%
xychart-beta
  title "Slowest round: times faster than bbpPairings, by number of players"
  x-axis ["64", "128", "250", "500", "1000", "2000"]
  y-axis "×" 0 --> 10
  bar [2.6, 3.2, 3.4, 3.2, 8.3, 3.7]
```

```mermaid
%%{init: {"theme": "base", "themeVariables": {"xyChart": {"backgroundColor": "#ffffff", "plotColorPalette": "#6cb6ff"}}, "xyChart": {"showDataLabel": true, "width": 700, "height": 280}}}%%
xychart-beta horizontal
  title "Slowest round with 1000 players, in seconds (shorter is better)"
  x-axis ["Ason-Chess-Engine", "bbpPairings"]
  y-axis "s" 0 --> 55
  bar [5.9, 48.9]
```

## What it is tested against

- **bbpPairings**, the open-source C++ engine it is ported from: 4000 simulated
  events, 25381 rounds, all pairings and colours identical.
- **The Dutch test cases published with bbpPairings**: all pass.
- **The independent checker of bbpPairings**: 1935 random tournaments, 15482
  rounds, no differences.

How these were run: [white paper of Ason Chess Manager, sections 7 and 8](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md#7-how-it-is-checked).
This library is not endorsed or certified by FIDE.

## Use

```toml
[dependencies]
ason-chess-engine = { git = "https://github.com/0x1428571429/Ason-Chess-Engine", tag = "v0.5.0" }
```

```rust
use ason_chess_engine::{pair_next, Color, Constraints};

// Eight players, nothing played yet: round 1 of 5.
let history = vec![Vec::new(); 8];
let boards = pair_next(&history, &Constraints::default(), 5, Color::White).unwrap();
for board in boards {
    println!("{} - {:?}", board.white, board.black);
}
```

- Input: every player's finished rounds, in starting-rank order.
- Constraints: absent players, pairs that must not meet, virtual points of
  accelerated pairings, and the point system (1/½/0 unless said otherwise).
- Output: boards in board order; the bye has no black player.
- `player_states`: colour preferences and floats, for an arbiter's checklist.
- `report`: the same input as TRF(x), for other pairing programs.

## Relation to bbpPairings

The pairing method and the Dutch system are ported from
[bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings) by Jeremy
Bierema. With the `reference` feature the two engines are compared round by
round:

```bash
git submodule update --init
```

```bash
cargo test --release --features reference
```

One intended difference: in accelerated rounds, boards are ordered by points
including virtual points (C.04.2 article 3.6).

## Used by

[Ason Chess Manager](https://github.com/0x1428571429/Ason-Chess-Manager), a free tournament
manager.

## Licence

[Apache-2.0](LICENSE), see [NOTICE](NOTICE).

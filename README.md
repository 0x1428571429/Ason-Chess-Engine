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

The full paper is available in [English](docs/paper/Ason-Chess-Engine-paper-en.pdf) and
[Chinese](docs/paper/Ason-Chess-Engine-paper-zh.pdf).

## Abstract

Ason-Chess-Engine is an open-source pairing engine for chess tournaments. It
implements the FIDE Dutch system (C.04.3) and determines the pairings and
colours of each round. It is not a chess-playing engine.

## 1. Features

- **Exact optimisation.** The criteria of the Dutch system are encoded, in their
  official order of priority, in a single weight for each possible pair. The
  pairing of the round is then obtained by maximum weight matching, using an
  incremental form of Edmonds' blossom algorithm.
- **Portability.** Written in Rust, without external dependencies. The same code
  runs in desktop applications and, compiled to WebAssembly, in web browsers.
  All computation is local; no server is required.
- **Tournament rules.** Supports Baku acceleration, absences, byes, forbidden
  pairs, and configurable point systems such as 3/1/0.
- **Determinism and safety.** Identical input always yields identical pairings.
  The library contains no unsafe code and does not process players' names.
- **Arbiter support.** Reports the colour preference and floats of each player
  for verification, and produces TRF data for use with other pairing programs.
- **Licence.** Apache License 2.0, which permits commercial use.

## 2. Performance

Compared with bbpPairings on an Apple-silicon MacBook, over 49 rounds with 64 to
2000 players. The pairings were identical in all 49 rounds, and this engine was
faster in each of them. For the slowest round of each field size, the speed-up
was between 2.6 and 8.3.
The figures are in [bench.csv](docs/intro/charts/bench.csv).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/intro/charts/rounds-dark.svg">
  <img src="docs/intro/charts/rounds-light.svg" alt="Time per round with 1000 players, in seconds" width="840">
</picture>

*Figure 1. Time per round with 1000 players, in seconds*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/intro/charts/event-dark.svg">
  <img src="docs/intro/charts/event-light.svg" alt="Total pairing time of an 11-round tournament with 1000 players" width="840">
</picture>

*Figure 2. Total pairing time of an 11-round tournament with 1000 players*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/intro/charts/speedup-dark.svg">
  <img src="docs/intro/charts/speedup-light.svg" alt="Speed-up over bbpPairings in the slowest round, by number of players" width="840">
</picture>

*Figure 3. Speed-up over bbpPairings in the slowest round, by number of players*

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/intro/charts/first-dark.svg">
  <img src="docs/intro/charts/first-light.svg" alt="Speed-up over bbpPairings in the first round, by number of players" width="840">
</picture>

*Figure 4. Speed-up over bbpPairings in the first round, by number of players*

## 3. Verification

- **Comparison with bbpPairings**, the open-source C++ engine from which this
  engine is ported: 4000 simulated tournaments, 25381 rounds; all pairings and
  colours identical.
- **Published test cases**: all Dutch-system test cases distributed with
  bbpPairings pass.
- **Independent checking**: 1935 randomly generated tournaments, 15482 rounds,
  examined by the checker of bbpPairings; no discrepancies.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/intro/charts/identical-dark.svg">
  <img src="docs/intro/charts/identical-light.svg" alt="Share of rounds with identical pairings: comparison with bbpPairings (left) and its checker (right)" width="840">
</picture>

*Figure 5. Share of rounds with identical pairings: comparison with bbpPairings (left) and its checker (right)*

The procedures are described in sections 7 and 8 of the
[Ason Chess Manager white paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md#7-how-it-is-checked).
This engine has not been endorsed or certified by FIDE.

## References

1. FIDE. *FIDE Handbook*, C.04.3: FIDE (Dutch) System.
2. J. Edmonds. Paths, trees, and flowers. *Canadian Journal of Mathematics*, 17:449–467, 1965.
3. J. Bierema. [bbpPairings](https://github.com/BieremaBoyzProgramming/bbpPairings), a Swiss-system chess tournament engine.
4. Ason Chess Manager. [White paper](https://github.com/0x1428571429/Ason-Chess-Manager/blob/main/docs/whitepaper.md) and benchmark data.

This project was named open-pairing-engine up to version 0.4.1.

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

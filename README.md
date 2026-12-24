# open-pairing-engine

FIDE Dutch Swiss pairing for chess tournaments, as a Rust library. No
dependencies, no C++ compiler needed.

```toml
[dependencies]
open-pairing-engine = { git = "https://github.com/0x1428571429/open-pairing-engine", tag = "v0.1.0" }
```

```rust
use open_pairing_engine::{pair_next, Color, Constraints};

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

中文：用 Rust 写的 FIDE Dutch 瑞士制编排库，无依赖，不需要 C++ 编译器。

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

This library is not endorsed or certified by FIDE.

## Used by

[Open Pairing](https://github.com/0x1428571429/open-pairing), a free tournament
manager.

## Licence

[Apache-2.0](LICENSE), see [NOTICE](NOTICE).

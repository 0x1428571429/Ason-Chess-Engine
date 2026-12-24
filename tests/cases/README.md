# Test cases · 测试用例

498 events, each stopped before a round, with the pairing that must come next.

498 个赛事局面，每个都停在某一轮编排之前，并给出这一轮应有的对阵。

## Files · 文件

- `<subject>/<number>.trf` — the event in the FIDE tournament report format
  (TRF16 with the XXR, XXC, XXA, XXP and BB? extension lines).
- `<subject>/<number>.expected` — the number of boards, then one `white black`
  pair of starting numbers per board, `0` for the bye. `no pairing` where the
  absolute criteria cannot all be met.

`.trf` 是 FIDE 赛事报告格式；`.expected` 第一行是台数，之后每行是白方、黑方的起始编号，`0` 表示轮空。

## How the expected results were made · 预期结果从哪里来

- **Up to 12 players (486 cases):** by `../rules/mod.rs`, a literal reading of
  FIDE C.04.3 (2025 rules, in force from February 2026) that lists every
  candidate pairing and compares them criterion by criterion. It shares no code
  with the engine. bbpPairings gives the same result.
- **30 to 140 players (12 cases, `large/`):** by bbpPairings.
- `leftover-weights/01` is an event on which engine 0.4.1 never finished and
  bbpPairings stops with a segmentation fault. It is checked against the rules
  only.

12 人以内的 486 个用例，由按 FIDE 规则原文写的独立核对程序给出预期结果，bbpPairings 的结果与之一致；30 到 140 人的 12 个用例以 bbpPairings 为准。

## What the folders cover · 各目录考什么

A case in a folder named after a rule comes out differently when that rule is
left out, so it really does exercise it.

以规则编号命名的目录里，每个用例去掉该规则后结果都会改变。

| Folder | Cases | Subject |
|---|---:|---|
| C1 – C5 | 60 | absolute criteria, completion, pairing-allocated bye |
| C6 – C21 | 184 | quality criteria: downfloaters, colours, floats |
| 4.2.2 – 4.4.2 | 61 | order of transpositions and exchanges |
| 5.2.1 – 5.2.5 | 60 | colour allocation |
| acceleration, bye and point systems, byes, forfeits, late entries, forbidden pairs, rounds and field sizes | 120 | tournament situations |
| large | 12 | 30 to 140 players |
| leftover-weights | 1 | a past defect |

FIDE has not certified or endorsed the engine, and these are not FIDE's own
test files. · 本引擎未获 FIDE 认证或认可，这些用例也不是 FIDE 官方测试文件。

## Run · 运行

```bash
cargo test --release --test cases
```

```bash
git submodule update --init && cargo test --release --features reference --test cases
```

# Measurements · 测量数据

`linux-xeon.csv`: one row per paired round, with its wall time in seconds, a
fingerprint of the boards and the peak memory in MB. Linux x86-64 virtual
machine, Intel Xeon at 2.1 GHz, 4 virtual cores (the engines use one), release
builds, one engine running at a time. 64 to 500 players: 9 rounds; 1000: 11
rounds; 2000: the first 4 of 11. Simulated random results from a fixed seed.

- `rust`: this engine, native. `bbp`: bbpPairings, built with the `reference`
  feature. Memory is the peak resident size of the process (`VmHWM`).
- `wasm`: this engine compiled to WebAssembly, in Node 22. Memory is the size of
  the module's linear memory, so it is not comparable with the other two.

The fingerprints agree between all three in every round: they paired every round
identically.

```bash
cargo run --release --features reference --example compare -- rust 1000 11 11
```

```bash
cd bench/wasm && cargo build --release --target wasm32-unknown-unknown && node run.mjs 1000 11 11
```

WebAssembly module: 1.2 MB, 356 KB gzipped (the engine with the benchmark
wrapper).

// Times the engine as WebAssembly in Node, one line per round, in the columns
// of `compare`. The last one is the size of the module's memory in MB.
// usage: node bench/wasm/run.mjs <players> <rounds to pair> [total rounds]
import { readFile } from 'node:fs/promises'

const [players = 1000, rounds = 3, total = 11] = process.argv.slice(2).map(Number)
const file = process.env.WASM ?? new URL('target/wasm32-unknown-unknown/release/engine_wasm_bench.wasm', import.meta.url)
const { instance } = await WebAssembly.instantiate(await readFile(file))
const engine = instance.exports
engine.start(players)
for (let round = 1; round <= rounds; round++) {
  const started = performance.now()
  engine.pair(total)
  const seconds = (performance.now() - started) / 1000
  const mark = BigInt.asUintN(64, engine.play()).toString(16).padStart(16, '0')
  const mb = engine.memory.buffer.byteLength / 1024 / 1024
  console.log(`wasm,${players},${round},${seconds.toFixed(4)},${mark},${mb.toFixed(1)}`)
}

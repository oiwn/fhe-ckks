# Wasm feasibility

Can fhe-ckks run in the browser? Research for task `5jjo`, measured 2026-12-21.

## Verdict

**Go.** The library builds for `wasm32-unknown-unknown` after two dependency changes. It runs under V8 with results bit-identical to native, and `N = 4096` ops take tens of milliseconds.

- **Open:** browser-only numbers (Chrome, Firefox, Safari) and the UI framework.

## Build blockers and fixes

The library compiles with `cargo build --lib --target wasm32-unknown-unknown` after these changes:

1. **`getrandom 0.4`** (pulled by `rand 0.10`) refuses this target without the `wasm_js` feature.
   - **Fix:** a wasm-only dependency, `getrandom = { version = "0.4", features = ["wasm_js"] }`, under `cfg(all(target_arch = "wasm32", target_os = "unknown"))`.
   - The library itself never calls OS entropy: callers pass `rng`. The browser seeds a `ChaCha20Rng` from `crypto.getRandomValues`.
2. **`comfy-table`** pulls `crossterm` through its default `tty` feature, which does not build here.
   - **Fix:** `default-features = false`. `src/table.rs` uses only `Table` and `presets`, and native `--all-targets` still builds.

Not blockers: `rustfft` was already removed, `tracing` and `crypto-bigint` are not dependencies, and `creusot-std` and `num-bigint` build.

## Stack size

**Risk:** the default wasm stack is **1 MB** (8 MB natively). `RnsPoly` channels and temporaries are `[u64; N]` arrays, so the stack overflows. The symptom is `RuntimeError: memory access out of bounds`, not a clear message.

- `N = 4096` runs with a 2 MB stack. `N = 8192` needs 4 MB.
- **Decision proposed:** link with `-C link-arg=-zstack-size=8388608` (8 MB), set in the repo-root `.cargo/config.toml`. The stack is ordinary linear memory, so this costs 8 MB.

## Timings

A throwaway harness ran the same code natively (Apple Silicon, release) and as `wasm32-wasip1` under Node 24 WASI (V8, Chrome's engine). It used 61-bit primes and scale 2^50. Times are medians of 3 runs, in ms, given as native / wasm.

**`N = 4096`, 8 primes:**

- Relin keygen: 52 / 106. Rotation keygen: 53 / 106.
- Encode + encrypt: 62 / 51. Decrypt + decode: 67 / 59.
- Mul + relin: 20 / 76. Rotate: 21 / 77. Rescale: 0.9 / 2.1.
- Peak wasm memory: **83 MB**.

**`N = 8192`, 8 primes:**

- Keygen per key: 108 / 220.
- Encode + encrypt: 244 / 190.
- Mul + relin: 43 / 158. Rotate: 45 / 161.
- Peak wasm memory: **150 MB**.

**`N = 8192`, 12 primes (demo.md chain):**

- Keygen per key: 237 / 485.
- Mul + relin: 95 / 353. Rotate: 98 / 357.
- Peak wasm memory: **311 MB**.

Errors match native exactly: `mul_err` 9.2e-8 (N=4096), 3.6e-7 (N=8192).

## Findings

- **Key switching is the wasm hotspot**, at about **3.7x** slower than native. Keygen is about 2x, and the O(N^2) encoder is slightly faster than native.
  - **Likely cause:** `u128` arithmetic is emulated on wasm. The 64-bit integers themselves are native.
  - **Fix if needed:** route key-switch decomposition through the Barrett path in `src/math/modular.rs`. Keep 61-bit primes (operator, 2026-12-21).
- **Memory:** each gadget key at 12 primes is about 75 MB. The demo.md plan (1 relin + 5 rotation keys) means roughly **450-500 MB** of linear memory. That is fine on desktop and **risky on mobile Safari**. `N = 4096` with 8 primes stays under 100 MB.
- **Binary size:** 377 KB for the WASI harness before `wasm-opt`.
- **Threads:** none. Run heavy ops in a Web Worker. GitHub Pages cannot send COOP/COEP headers, so no shared-memory threading.

## JS/TS interop

**Decision (operator, 2026-12-22):** no Rust UI framework. Leptos is too heavy, and Sycamore, Dioxus and Yew all need trunk and a UI written in Rust. Rust is the compute core and plain JavaScript ES modules drive the UI. **No JS build step** (operator, 2026-12-22): TypeScript was dropped to keep the GitHub Pages pipeline to cargo, `wasm-bindgen` and Zola. The generated `.d.ts` still gives editors types.

- **Crate `web/`** (workspace member, unpublished) exports `Ckks` and `Ciphertext` through `wasm-bindgen`. `wasm-bindgen --target web` emits an ES module and a typed `.d.ts`, with no bundler.
- **Fixed degree:** `const N` cannot cross the boundary, so `web/` fixes `N = 4096`, 8 x 61-bit primes, scale 2^50. The 8 MB stack is set in the repo-root `.cargo/config.toml`. A config inside `web/` is ignored when cargo runs from the root, as `just web-build` does.
- **Size:** 230 KB of wasm before `wasm-opt`, plus 11 KB of JS glue.
- **Node smoke test** of the browser module: keygen (sk, pk, relin, rotation) 164 ms, encrypt 84, mul + rescale 72, rotate 51, decrypt 92. `mul_err` is 4.2e-8.
- **Timing page:** `web/www/` (a worker plus a page) and `web/README.md`. **Open:** run it in Chrome, Firefox and Safari.

## Next

1. Build the `wasm-bindgen` harness for `wasm32-unknown-unknown` with an 8 MB stack, and time it in Chrome, Firefox and Safari.
2. Choose the UI: plain `wasm-bindgen` + JS, or Leptos (CSR) + trunk.
3. Optional: profile key switching on wasm and try the Barrett path for the `u128` reductions.

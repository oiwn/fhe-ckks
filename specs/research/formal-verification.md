# Formal verification for toy-heaan-ckks

Research note for task `h4hx` (`formal-verification-pick`). **Status:** desk review done, experiments not yet run. Versions below come from web sources in December 2026 and **must be pinned during the experiments**.

**Decision (operator, 2026-12-11):** use **Creusot + Kani** together. Creusot proves functional contracts; Kani checks bit-level arithmetic and hunts overflows. The project moves to the **Rust `1.100` toolchain**; both verifiers run on their own pinned toolchains beside it.

## What we want to prove

The verifiable core is **integer arithmetic and indexing**, not the scheme:

- **In scope:** modular arithmetic (`add_mod`, `sub_mod`, Shoup, Barrett), NTT index maps, automorphism index maps, gadget decomposition, CRT helpers; **no overflow, no out-of-bounds, functional results**.
- **Out of scope:** float encoding (special FFT), noise growth, randomness of sampling, RLWE security. These stay tests and documented assumptions.

## Candidates

### Creusot (first candidate)

- **What:** deductive verifier; contracts as attributes (`#[requires]`, `#[ensures]`, `#[invariant]`), proofs by SMT solvers through Why3. Ghost code and logic functions for specs.
- **Status:** very active; monthly releases with a devlog (0.9 in Jan 2026 through about 0.16 in Dec 2026), won VerifyThis 2026, POPL 2026 tutorial.
- **Fit:** code stays **plain Rust**; contracts are attributes that compile away under normal `rustc`, so our stable `1.99` build is untouched. Verification itself runs on Creusot's **pinned nightly**.
- **Weak spot:** **nonlinear arithmetic** (Shoup/Barrett quotient bounds) is hard for SMT; expect hand-written ghost lemmas. Const generics and `Arc` need checking.

### Kani (complement)

- **What:** bounded model checker (CBMC) from AWS; `#[kani::proof]` harnesses with symbolic inputs.
- **Status:** active, frequent releases, ASE 2026 paper.
- **Fit:** **bit-precise**, so it handles `wrapping_mul`, `u128` and shifts exactly, and finds counterexamples automatically. Harnesses live next to tests; no source changes.
- **Weak spot:** **bounded**: proofs over all `u64` inputs with 64x64 multiplies may time out; loops need unwind bounds, so NTT loops only at tiny `DEGREE` (4, 8). Proves "no panic/overflow and assertion holds", not general theorems.

### Verus

- **What:** SMT-based verifier from MSR/CMU, aimed at systems code; strong `by(bit_vector)` and `by(nonlinear_arith)` modes, exactly what Shoup/Barrett need.
- **Status:** active (FMCAD 2026, PLDI 2026 papers), industrial users.
- **Fit:** **intrusive**: verified code is written inside the `verus!` macro with its own toolchain. That forks our library code into a dialect. **Poor fit for an educational crate** whose readers read the plain Rust.

### Aeneas (+ Charon, Lean 4)

- **What:** translates safe Rust into a pure Lean 4 model; proofs are written in Lean.
- **Status:** active; used for **production crypto** (Microsoft SymCrypt, Google's Anneal tool, Cryspen's hax integration).
- **Fit:** source untouched; strongest proofs (full math library in Lean). **Cost:** proofs live in a separate Lean project and need Lean skills; heavy for a first step.

### Flux

- **What:** refinement types (`#[flux::sig(fn(x: u64{x < M}) -> ...)]`), SMT-backed, good at index safety.
- **Status:** active research (UCSD), 2026 preprint adds a Lean backend.
- **Fit:** nice for **bounds and index invariants**, weaker for functional correctness of arithmetic. Research-grade tooling.

### Prusti

- **Status:** effectively **unmaintained** (Docker path marked unmaintained, no recent releases). **Dropped.**

### Also noted

- **hax** (Cryspen): Rust to F*/Lean for crypto code; overlaps with Aeneas, aimed at a restricted Rust subset. Not shortlisted.

## Recommendation (accepted)

- **Creusot as the main framework**: non-intrusive, functional contracts, matches the task's first choice.
- **Kani as a cheap complement** for bit-level facts (Shoup/Barrett on bounded inputs, overflow hunting) where SMT struggles. Run Kani first on each target: it needs no lemmas and finds bugs fast.
- **Aeneas** stays the upgrade path if we ever want full Lean proofs of the NTT.
- **Open:** confirm both run beside the `1.100` toolchain pin, and their CI cost (Creusot needs Why3 + solvers).

## Where to start: proof targets

Ordered from first proof to hardest. Each target names its property.

1. **`add_mod` / `sub_mod`** (`src/math/modular.rs`): the "hello world". Preconditions are `debug_assert!`s today; turn them into `#[requires(a < m && b < m)]` and prove `result == (a + b) % m`, `result < m`.
   - **Finding:** `a + b` overflows when `modulus > 2^63`. Callers keep `q < 2^62`, but the function never states it; the contract must add `m <= 2^63`.

2. **`mul_shoup`** (`modular.rs`): the main arithmetic target. Given `m < 2^62`, `operand < m`, `companion == floor(operand * 2^64 / m)`, prove `result == value * operand % m`. Nonlinear: Kani on bounded or fixed moduli first, then a Creusot lemma that the estimate is off by at most one.

3. **`Barrett::new` + `reduce_u128`** (`modular.rs`): 256-bit product assembled from 64-bit words. Prove `result == value % m` for `value < m * 2^64`. **Hardest arithmetic target**; likely Kani on fixed moduli plus a Creusot proof of the word-level carry logic.

4. **`bit_reverse_permute` / `reverse_bits`** (`rns_ntt/poly.rs`): reverse is an involution, all indices `< DEGREE`, the result is a permutation. Pure indexing, good first Creusot loop-invariant exercise.

5. **`automorphism`** (`rns_ntt/poly.rs`): the map `i -> i * k mod 2N` with sign flip. Prove indices stay in range and the map is a **bijection for odd `k`**.
   - **Finding:** nothing checks that `exponent` is odd. An even exponent maps two coefficients onto one slot and silently drops data. Needs a precondition (and probably a runtime check).

6. **`decompose` / `digit_count` / `gadget_term`** (`rns_ntt/poly.rs`): gadget reconstruction, `sum_j digit_j * 2^(j * digit_bits) == c` per channel, digits `< 2^digit_bits`. Key-switching correctness rests on it.

7. **`crt_reconstruct` and `mod_inverse`** (`src/math/utils.rs`): a showcase for Kani finding real bugs.
   - **Finding:** `residue * partial_product * inverse` is plain `u64` multiplication; it overflows as soon as the prime product passes about 2^21 (panic in debug, wrong result in release). Public API (`math::crt_reconstruct`).
   - **Finding:** `mod_inverse` exists twice (`math/utils.rs` with `i64` casts, `rns_ntt/basis.rs` with `i128`); the `u64 as i64` cast is wrong for moduli >= 2^63.

**Suggested first slice:** targets 1, 2 and 7: one easy proof, one real arithmetic proof, one bug-hunting demo. This covers both tools on the same functions, as the task plan asks.

## Kani results (task `yihu`)

**Setup:** `cargo install --locked kani-verifier` then `cargo kani setup` (about 19 s; 353 MB in `~/.kani`). Versions: **Kani 0.68.0, CBMC 6.11.0**, Kani's own toolchain `nightly-2026-08-21`. Harnesses sit in `#[cfg(kani)] mod verification` next to the code; `Cargo.toml` registers `cfg(kani)` under `[lints.rust]`.

- **`add_mod_is_reduced_sum`:** proven for all `m <= 2^63`, in 0.14 s.
- **`sub_mod_is_reduced_difference`:** proven for all `m <= 2^63`, in 0.17 s.
  - **New finding:** `sub_mod` has the same unstated limit. Kani's counterexample `a = 2^63 - 4`, `b = 2^63 - 3`, `m = 2^64 - 2` overflows at `a + m`.
- **`add_mod_overflows_above_2_63`, `sub_mod_overflows_above_2_63`:** `should_panic` harnesses showing the overflow above the limit.
- **`crt_reconstruct_small_primes_is_correct`:** proven for primes 17 and 97, in 1 s.
- **`crt_reconstruct_overflows_with_22_bit_primes`:** `should_panic`; the only failure is `attempt to multiply with overflow` at `src/math/utils.rs:25`, confirming the finding. Fixed in `7oid`.
- **After the fix (`7oid`):** the harness became two no-overflow proofs for every residue pair: 22/23-bit primes (2 s) and two 32-bit primes with product above 2^63 (32 s). A full-correctness version at 22 bits (`value % p == residue`) ran over an hour without finishing: proving the CRT identity bit by bit is the same nonlinear weak spot as `mul_shoup`. Correctness stays proven for the small primes, and unit tests check large primes on concrete values. A Creusot proof of `crt_reconstruct` (a loop, needs an invariant) would close the gap.
- **`mul_shoup`: no result, Kani's weak spot confirmed.** Fixed 61-bit prime `2305843009213317121`, symbolic `value` and `operand`:
  - comparing with `mul_mod` (symbolic 128-bit `%`): timed out at 15 min;
  - division-free spec (companion assumed by `companion * m <= operand * 2^64 < (companion + 1) * m`; result `< m` and `value * operand` equals `estimate * m + result` or `(estimate + 1) * m + result`): timed out at 20 min.
  - **Decision:** no `mul_shoup` harness in the default `cargo kani` run. The division-free spec is the Creusot contract for `rvni`; a bounded Kani variant (small `value`) is optional later.
- **Whole run:** `cargo kani` verifies 6 harnesses in a few seconds after the build.

## Creusot results (task `rvni`)

**Setup:** opam 2.6.1 (Homebrew, `opam init --bare -n`), Creusot `v0.16.0` cloned at `~/code/creusot`, `opam var --global in-creusot-ci=true` (skips the GTK Why3 IDE), then `./INSTALL`. Versions: Creusot 0.16.0, toolchain `nightly-2026-10-26`, Why3 1.8.2, why3find 1.3.0, alt-ergo 2.6.4, z3, cvc4 1.8, cvc5 1.4.1. Switch in `~/.creusot`.

- **Dependency:** `creusot-std = { version = "0.16.0", default-features = false }`, a regular dependency (operator decision); the stable `1.100` build is unchanged.
- **Proven:** `add_mod` and `sub_mod`, with contracts `a < m`, `b < m`, `m <= 2^63`, and `result == (a + b) % m` / `(a - b + m) % m`. Same limit Kani found.
- **Quirk:** on normal rustc, `#[requires]` before `#[ensures]` makes rustc report the `ensures` import unused (reproduced in a minimal crate); `#[allow(unused_imports)]` on that import.
- **Imports:** `use creusot_std::prelude::*` breaks under Creusot (its `PartialEq` derive is ambiguous with std's); import names explicitly.

**`mul_shoup` proven** for `0 < m < 2^62`, `operand < m`, `companion == floor(operand * 2^64 / m)`, ensuring `result == value * operand % m`. How:

- **Proof kept out of the code** (reviewer feedback 2026-12-11: an in-body hint chain of 20 `proof_assert!`s hid the algorithm). The body is the plain algorithm plus one ghost call, `snapshot! { proofs::shoup_remainder(..) }`; the argument lives in `src/math/modular/proofs.rs` as integer lemmas. Creusot linked the wrapped `u64` steps to the integer lemma with no extra hints.
- **Lemma chain:** `shoup_estimate_bounds` (`e*m <= v*w < (e+2)*m`) is written like a pen-and-paper proof from four one-line facts (`scale_le`, `cancel_le`, `cancel_lt`, `division_identity`); `shoup_remainder` adds the exact-wrap bound and the two branches via `remainder_is_unique` (built on `multiple_below_modulus_is_zero`). Spec `%` on `Int` truncates like Rust, so they require `0 <= value`.
- **Not a `ring` identity:** the argument is floor division plus inequalities, so it needs these lemmas; SMT does not discharge nonlinear integer goals unaided, and Kani's bit-level route timed out.
- **Verify crate layout:** `lib.rs` mirrors `src/math` as an inline module (`#[path = "../../../src/math"] pub mod math { pub mod modular; }`) so `modular/proofs.rs` resolves as in the main crate.
- **`MAX_FAST_MODULUS`** is now the literal `0x4000_0000_0000_0000`: provers do not evaluate `1 << 62`.
- **One trusted fact:** `high_word(x) = (x >> 64) as u64` with contract `result == x / 2^64` is `#[trusted]` (provers do not link bit-vector `>>` to integer division, `#[bitwise_proof]` failed too). **Kani proves it** (`high_word_is_division`, 0.015 s), so nothing stays unchecked.
- **Combined result:** Kani covers what Creusot trusts, Creusot covers what Kani times out on.

**Blocker, whole crate:** `cargo creusot` in the repo compiles the whole crate for verification and fails before proving:

- 9 types with `#[derive(PartialEq)]` need a `DeepModel` (`Scale`, `ScaleError`, `BootstrapConfig`, `BootstrapStage`, `BootstrapKeyRequirements`, `RingError`, `RnsNttError`, `Barrett`; `Scale` wraps an `f64`);
- `RnsBasis` is an **illegal recursive type** for Creusot (`next: Option<Arc<RnsBasis>>`).

**Decided 2026-12-11 (operator): separate verify crate** `verification/creusot/` (not a workspace member, `publish = false`, excluded from `cargo package`) that includes verified files with `#[path]`; contracts stay in `src/`. Proof certificates in `why3find.proofs/` are committed. Cold run 18 s.

**CI (task `6hjw`, 2026-12-12):**
- The first CI run's strict `--replay` failed `vc_mul_shoup`, which cvc5 proves locally in 0.17 s; same tool versions on both sides.
- CI now runs prove mode (certificates first, other provers as fallback), and `why3find.json` `time` is 5 s.
- **Known noise, not fixed:**
  - why3's "inexistent file in source location" lines (std paths under `/rustc/<hash>/`);
  - cvc5's "bad CVC5 version" banner in `cargo creusot version`;
  - Kani's own `register_tool` "unstable feature" warning;
  - Kani's "unsupported constructs" (`caller_location`, a foreign function): std panic internals no harness reaches.
- **Fixed:**
  - `Barrett::new` uses plain comparisons, since `Range::contains` has no Creusot contract;
  - the verify crate allows the false `dead_code` on `Barrett`'s fields.

**How it was found:** a probe crate whose `lib.rs` is only `#[path = ".../src/math/modular.rs"] pub mod modular;`. `Barrett` got `#[derive(DeepModel)]`. **Every function** in a verified file gets safety goals; without contracts, `mul_mod`, `pow_mod`, `shoup_companion`, `mul_shoup`, `Barrett::*` fail (their `assert!`s and casts). Patterns limit the run: `cargo creusot 'modular/add_mod' 'modular/sub_mod'`.

## Next steps

- Install Creusot and Kani in disposable setups under `tmp/`; record exact versions and commands.
- Run targets 1, 2 and 7 with both tools; record runtime, lemmas needed, counterexamples.
- Decide the integration boundary (contracts in `src/` behind a feature or `cfg`, harnesses in a `verification/` dir) and propose the first integration task.

## Sources

- Creusot devlog: https://creusot-rs.github.io/devlog/2026-01-19 and https://creusot-rs.github.io/devlog/2026-02-24
- Creusot POPL 2026 tutorial: https://popl26.sigplan.org/details/POPL-2026-tutorials/6/Creusot-Formal-verification-of-Rust-programs
- Kani: https://model-checking.github.io/kani/ and https://arxiv.org/abs/2607.01504
- Verus: https://github.com/verus-lang/verus and https://www.microsoft.com/en-us/research/project/practical-system-verification/
- Aeneas: https://github.com/AeneasVerif/aeneas and https://www.microsoft.com/en-us/research/blog/verifying-rust-cryptography-in-symcrypt-from-standards-to-code/
- Flux: https://github.com/flux-rs/flux
- Prusti: https://github.com/viperproject/prusti-dev

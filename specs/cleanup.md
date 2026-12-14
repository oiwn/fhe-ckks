# Cleanup (code smells)

Read on demand — not session context.

## Review of `9d1f2f6` on 2026-12-14

Static review of the ring, CKKS operations, tests, package and release paths. The cases below follow from the source. No Rust or browser experiments were run. The task IDs are drafts.

**Keep the existing architecture.** The scheme already works through [`PolyRing`](../src/rings/traits.rs). The bootstrap executor checks planned levels and scales at each node. Those two choices make it practical to compare implementations and locate the first divergence.

### Correctness first

1. **Key switching can silently omit terms** (`k7ay`). [`KeySwitchingKey::switch`](../src/ckks/keys/key_switching.rs) checks only the length of `a`, only in debug builds. Both vectors are public. Shorten `b` by one and the nested `zip` skips the last contribution even in debug builds. Check both lengths and every term's context before arithmetic. Test malformed keys in release mode.

2. **A repeated prime can turn a successful construction into a panic** (`zhpt`). [`RnsBasis::new`](../src/rings/backends/rns_ntt/basis.rs) validates primes individually. At `N = 8`, both entries in `[17, 17]` pass. [Rescaling](../src/rings/backends/rns_ntt/poly.rs) then asks for the inverse of `0` modulo `17`. Reject repeats at construction, including nonadjacent duplicates.

3. **Accuracy checks can pass on missing or invalid output** (`3hau`). [`max_abs_err`](../tests/integration_mul.rs) and [`smoke`](../tests/bootstrap.rs) zip slices and fold from zero. An empty result reports zero error. [`f64::max`](https://doc.rust-lang.org/std/primitive.f64.html#method.max) also ignores a single `NaN`. Check the intended length and finite components first. Keep the existing tolerances.

4. **Equal levels can hide different rings.** [`Ciphertext::add`](../src/ckks/ops.rs) checks context identity. `mul` checks level only and `mul_plain` relies on the backend. The RNS operators use `debug_assert!` for basis identity. In release, multiplying across `[17, 97]` and `[17, 113]` can mix unrelated transform values. Test this separately from key validation, including mismatched `c1`. Multiplication can legitimately combine different scales.

### Reference backend with `crypto-bigint`

**Settle rescaling first** (`z2f4`). The [M2.6 roadmap](roadmap.md) specifies nearest rounding. [`RnsPoly::rescale`](../src/rings/backends/rns_ntt/poly.rs) subtracts a nonnegative remainder, giving floor division modulo the remaining product. With divisor `113`, inputs `[-1, 56, 57, 226]` yield `[-1, 0, 0, 2]` today and `[0, 0, 1, 2]` with nearest rounding. The exact-multiple test cannot distinguish them.

**Decided 2026-12-14:** the reference backend uses nearest rounding; `rns_ntt` keeps floor until a separate change validated on the numerical suite. The scale update is identical in either case. Contract and fixtures: [reference-ring.md](research/reference-ring.md).

- **Representation.** Start with an optional coefficient-domain backend at `N = 8, 16, 32`. Keep the ordered divisors and one product modulus per shared level. Use schoolbook multiplication with `X^N = -1`. [`BoxedUint`](https://docs.rs/crypto-bigint/latest/crypto_bigint/struct.BoxedUint.html) with `alloc` has fixed precision chosen at runtime. Widen products and reduce each accumulation modulo the product. Wrapping at the limb width gives a different ring.

- **Independent checks.** Compare exact arithmetic, automorphisms, mod switch, centered raise and rescale on shared input vectors. Include a product beyond `u128` and compare wide coefficients by exact residues, avoiding `to_coeffs`'s `i64` limit and `f64` rounding. Verify gadget reconstruction within each backend because digit layouts can differ. Compare decrypted slots against the same plaintext calculation with tolerances.

### Browser demo

Use existing draft `5jjo` and the [v0.3 track](tracks/version03.md). **Measure one encrypted score before choosing a UI framework.**

1. Build a small `wasm-bindgen` adapter for `wasm32-unknown-unknown`. The local, untracked `Cargo.lock` resolves `rand 0.10.3` and `getrandom 0.4.3`. Enable [`wasm_js`](https://docs.rs/getrandom/0.4.3/getrandom/) in the browser package for Web Crypto. Check the resolved target features. Neither `crypto-bigint` nor `tracing` is a current dependency.

2. Run the adapter in a [dedicated worker](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Using_web_workers) embedded in the Zola site. Keep one basis chain, keys and ciphertexts in the worker. Pass vectors, scores and timing data across the boundary. Validate lengths before `try_encode`, which can panic on excess slots. Label this a local simulation. [`LeveledEvaluator`](../src/ckks/evaluator.rs) owns the secret key, so a remote evaluator would need a separate interface taking only evaluation keys.

3. At `N = 4096`, encrypt two vectors, multiply, relinearize, rescale, then sum using rotation keys at the **lower level**. Compare decrypted slot zero with the plaintext dot product. Zero padding suffices for that slot. Measure cold setup, warm queries, peak memory and compressed download size in Chrome and Firefox. Report score error against the [demo target](research/similarity-search.md) of `1e-4`. Measure a small card batch before extrapolating to the full diagonal layout.

4. **Budget memory explicitly.** [`RnsBasis::new`](../src/rings/backends/rns_ntt/basis.rs) clones tables for every chain prefix. Each table contains twelve degree-sized `u64` arrays. At `N = 4096` and three primes, six tables occupy about `2.25 MiB` in arrays alone. Sharing one per prime halves that estimate. Profile keys and the quadratic [encoding transforms](../src/ckks/encoding/special_fft.rs) separately.

### Google Anneal verification

**Try a separate experiment** (`ckcw`). Keep Creusot and Kani as release checks. [Anneal](https://github.com/google/anneal) captures Rust MIR, checks proofs in Lean 4 and reports assumptions in a verification receipt. Upstream describes it as alpha. Its out-of-line specifications could keep the educational Rust readable, at the cost of another pinned toolchain and Lean proofs to maintain.

1. Reproduce the [`high_word`](../src/math/modular.rs) property that Creusot trusts and Kani checks. For every `u128` input, the high word equals integer division by `2^64`. Verify that a wrong shift fails in an isolated copy. Record the assumptions, proof effort and runtime.
2. If practical, target `Barrett::reduce_u128` for new coverage. Given the reciprocal from `Barrett::new`, `2 <= modulus < 2^62` and `value < modulus * 2^64`, prove the result equals `value % modulus` despite the wrapping operations. Identify whether the reciprocal invariant is assumed or proved.

### Repository rename and public API

**GitHub now hosts [`oiwn/fhe-ckks`](https://github.com/oiwn/fhe-ckks).** On 2026-12-14 the [new site](https://oiwn.github.io/fhe-ckks/) returned HTTP 200 but linked to the old canonical URL and stylesheet. The old homepage and stylesheet returned 404. [GitHub excludes project-site URLs from repository redirects](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository).

- **Git.** Verified with `git remote -v` that fetch and push both use `git@github.com:oiwn/fhe-ckks.git`. Draft `lqu6` covers the remaining Pages, branding and metadata work.

- **Pages.** Set [Zola](../site/config.toml) `base_url` to `https://oiwn.github.io/fhe-ckks` and `extra.repo_url` to `https://github.com/oiwn/fhe-ckks`. Update [clone instructions and example links](../site/content/getting-started.md), the [README](../README.md), [Cargo](../Cargo.toml) `homepage` and `repository`, and GitHub's About website. The [site workflow](../.github/workflows/site.yml) deploys site changes on `main`. Check the live stylesheet, canonical URL and Getting started link afterward.

- **Package.** Keep the published [`toy-heaan-ckks 0.2.0`](https://crates.io/crates/toy-heaan-ckks) dependency, Rust imports, crates.io and docs.rs links until a separate package migration. I favor `fhe-ckks` for v0.3. Recheck registry availability before release. Document `toy_heaan_ckks` to `fhe_ckks` and the [Cargo alias option](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#renaming-dependencies-in-cargotoml). Retain HEAAN in the description and the educational warning.

- **Dependencies.** Examples use [`narrate::table`](../examples/support/narrate.rs). The public [`table`](../src/table.rs) helper still brings in `comfy-table` and `crossterm`. Consider deprecation before removal. The only `rustfft` imports use `Complex64`, already available from direct dependency `num-complex`.

- **Teaching material.** Compile the ignored key examples that still use `RnsBasisBuilder` and `RnsNttPoly` after updating their imports. Correct the `u128` chain limit in [multiplication tests](../tests/integration_mul.rs). Basis reconstruction uses `BigUint`. The standalone [`crt_reconstruct`](../src/math/utils.rs) has a separate `u64` product limit. The [overview](overview.md) also still shows infallible addition and obsolete scale metadata.

## Encryption noise policy is inconsistent

Confirmed 2026-11-02: `CkksParams::error_variance` is passed directly to Gaussian sampling during encryption; relin/rotation key generation takes its square root, while public-key generation hardcodes 3.2. The previous "all call sites" observation was incomplete. A rename alone cannot resolve this; agree intended noise semantics and validate numerical behavior separately.

**Still present.** With a configured variance of `4`, the [engine](../src/ckks/engine.rs) supplies standard deviations of `4`, `2` and `3.2` respectively. Test a non-default value to expose the hardcoded path. [`PublicKeyParams::new`](../src/ckks/keys/public_key.rs) also accepts `NaN` and positive infinity. Require finite, positive input before sampling.

## Bootstrap readability

The [original review](research/file-review.md) covers the private validation and diagonal helpers, key indices, stage helpers and end-to-end tests. Its "exactly 18" diagnostic belongs to the earlier fixed profile.

## Generic bootstrap parameters

**The fixed-profile finding is superseded.** [`BootstrapPlan`](../src/ckks/algorithms/bootstrap.rs) now integrates configuration, derived schedules, keys and encrypted execution. [`general_configs` and `reference_128`](../tests/bootstrap.rs) cover other degrees, mixed prime widths, a longer chain and different polynomial settings. Schedule validation checks headroom and drift. Approximation accuracy still needs numerical evidence per profile. See the [original checklist](research/generic-bootstrap.md).

## Engine builder ignores its scale setter

Found in 0039: `CkksEngineBuilder::scale(Scale)` stores a value that `build(context, scale)` never reads, because `build` takes the scale as an argument. The builder is otherwise unused. Either drop the setter or make `build` use it (and require it), in a separate change.

## Recurrence

Do not split `step` solely for its complexity score: guards and error propagation explain much of it. Consider named helpers for the 127-line combined test scenario when reviewing tests.

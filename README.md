# Toy HEAAN-CKKS

Educational Rust implementation of CKKS (HEAAN): homomorphic encryption for
approximate arithmetic on encrypted real and complex numbers. Small, explicit
code; every step of the scheme, up to bootstrapping, has a runnable example.

**Website: <https://oiwn.github.io/toy-heaan-ckks/>** (overview and getting
started) · API docs: <https://docs.rs/toy-heaan-ckks> ·
[Changelog](CHANGELOG.md)

> [!WARNING]
> **Educational and experimental.** This library exists to learn how CKKS
> works. It is not production cryptography: parameters are toy-sized, the
> code is not audited or hardened against side channels, there is no security claim, and the
> API may change between releases. Do not use it to protect real data; use
> [OpenFHE](https://github.com/openfheorg/openfhe-development) or
> [Lattigo](https://github.com/tuneinsight/lattigo) instead.

```toml
[dependencies]
toy-heaan-ckks = "0.2"
```

Builds with the Rust toolchain pinned in `rust-toolchain.toml` (1.100).

## Quick start

```bash
cargo run --example encrypt_add             # encode, encrypt, add, decrypt
cargo run --release --example bootstrap_demo
```

## Examples

`cargo run --example <name>`; add `--release` for bootstrap and N=8192
examples. Each one narrates its step in color and checks itself against
plain f64 math.

| Step | Example | Shows |
|---|---|---|
| Encoding | `encode_decode` | Slots to polynomial and back, scale precision |
| Keys | `keys` | Secret, public and relinearization keys |
| Add | `encrypt_add` | Encrypt, add, decrypt, decode |
| Multiply | `encrypt_mul` | Multiply, relinearize, rescale |
| Levels | `mod_switch` | Mod switch vs rescale; align levels before adding |
| Key switch | `key_switch` | Move a ciphertext to another secret key |
| Rotate | `rotation_demo`, `rotation_stress` | Slot rotation; noise over many rotations |
| Conjugate | `conjugation` | Conjugate slots; split real and imaginary parts |
| Depth | `horner_chain` | Multi-level polynomial over 4096 slots |
| Bootstrap | `bootstrap_stages` | ModRaise, CoeffsToSlots, EvalMod, SlotsToCoeffs one by one |
| Bootstrap | `bootstrap_demo` | Refresh, multiply, refresh again (N=16/64) |
| Bootstrap | `bootstrap_large` | Large degrees up to N=8192 |
| Bootstrap | `recurrence_bootstrap_demo` | 32 rounds of a recurrence, with and without refresh |
| Application | `sensor_std_dev`, `sensor_std_plain`, `std_dev_8` | Encrypted standard deviation |
| Approximation | `sqrt_chebyshev_plain` | Chebyshev approximation of `sqrt(x)` |
| Arithmetic | `modmul_methods` | u128, Barrett and Shoup modular multiplication |

## Develop

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo bench          # see specs/benchmarks.md
```

Design notes: `specs/overview.md`. Backend: RNS-NTT over `Z_Q[X]/(X^N+1)`
(`src/rings/backends/rns_ntt/`), behind the `PolyRing` trait.

## Formal verification

The modular arithmetic under every ciphertext operation is machine-checked.

- **Creusot** proves the contracts of `add_mod`, `sub_mod` and `mul_shoup`
  (`src/math/modular.rs`) for every input. The integer argument for
  `mul_shoup` lives in separate lemmas (`src/math/modular/proofs.rs`).
- **Kani** model-checks the bit-level facts those proofs rely on and that
  `crt_reconstruct` never overflows.

```bash
just verify    # needs cargo-kani and Creusot installed; targets in Justfile
```

CI runs the full chain before every release. Details and limits:
`specs/research/formal-verification.md`.

## References

[CKKS paper](https://eprint.iacr.org/2016/421.pdf) ·
[FHE Textbook](https://fhetextbook.github.io) ·
[OpenFHE](https://github.com/openfheorg/openfhe-development) ·
[Lattigo](https://github.com/tuneinsight/lattigo)

[MIT License](LICENSE)

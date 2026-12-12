+++
title = "Getting started"
description = "Run the narrated CKKS examples, add the crate to a project, and run the formal proofs."
+++

## Run the examples

Every step of the scheme has a runnable example that narrates what happens and checks itself against plain `f64` math.

```bash
git clone https://github.com/oiwn/toy-heaan-ckks
cd toy-heaan-ckks
cargo run --example encrypt_add                 # encode, encrypt, add, decrypt
cargo run --release --example bootstrap_demo    # refresh a ciphertext
```

Add `--release` for the bootstrap examples and the large-degree ones (N = 8192).

| Step | Example | Shows |
|---|---|---|
| Encoding | `encode_decode` | Slots to polynomial and back, scale precision |
| Keys | `keys` | Secret, public and relinearization keys |
| Add | `encrypt_add` | Encrypt, add, decrypt, decode |
| Multiply | `encrypt_mul` | Multiply, relinearize, rescale |
| Levels | `mod_switch` | Mod switch vs rescale; align levels before adding |
| Key switch | `key_switch` | Move a ciphertext to another secret key |
| Rotate | `rotation_demo` | Slot rotation |
| Conjugate | `conjugation` | Split real and imaginary parts |
| Depth | `horner_chain` | Multi-level polynomial over 4096 slots |
| Bootstrap | `bootstrap_stages` | ModRaise, CoeffsToSlots, EvalMod, SlotsToCoeffs |
| Bootstrap | `bootstrap_demo` | Refresh, multiply, refresh again |
| Application | `sensor_std_dev` | Encrypted standard deviation |
| Approximation | `sqrt_chebyshev_plain` | Chebyshev approximation of `sqrt(x)` |
| Arithmetic | `modmul_methods` | `u128`, Barrett and Shoup modular multiplication |

## Use it in your code

```toml
[dependencies]
toy-heaan-ckks = "0.2"
rand = "0.10"
rand_chacha = "0.10"
```

Encrypt two vectors, add them without decrypting, then decrypt the sum:

```rust
use std::sync::Arc;

use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use toy_heaan_ckks::ckks::Scale;
use toy_heaan_ckks::ckks::encoding::ckks_encoder::CkksEncoder;
use toy_heaan_ckks::ckks::engine::{CkksEngine, CkksParams};
use toy_heaan_ckks::math::generate_primes;
use toy_heaan_ckks::rings::backends::rns_ntt::{RnsBasis, RnsPoly};

const N: usize = 16; // ring degree: 8 slots

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Three 31-bit NTT primes form the modulus chain.
    let basis = Arc::new(RnsBasis::<N>::new(generate_primes(31, 3, N as u64))?);
    let scale = Scale::power_of_two(30)?;
    let engine = CkksEngine::<RnsPoly<N>, N>::new(
        basis.clone(),
        CkksParams { error_variance: 3.2, hamming_weight: N / 2, scale },
    );
    let encoder = CkksEncoder::<N>::new(scale);

    let mut rng = ChaCha20Rng::seed_from_u64(42);
    let sk = engine.generate_secret_key(&mut rng)?;
    let pk = engine.generate_public_key(&sk, &mut rng)?;

    let a = engine.encrypt(&encoder.encode(&[1.0, 2.0, 3.0], basis.clone()), &pk, &mut rng);
    let b = engine.encrypt(&encoder.encode(&[0.5, -1.5, 0.25], basis), &pk, &mut rng);

    let sum = a.add(&b)?; // computed on ciphertexts only
    let decoded = encoder.decode(&CkksEngine::decrypt(&sum, &sk));
    println!("{:.4?}", &decoded[..3]); // [1.5000, 0.5000, 3.2500]
    Ok(())
}
```

## Run the proofs

The modular arithmetic under every ciphertext operation is formally verified. With [Kani](https://model-checking.github.io/kani/) and [Creusot](https://creusot.rs) installed:

```bash
just verify    # Kani harnesses, then Creusot proofs
```

- **Creusot** proves the contracts of `add_mod`, `sub_mod` and `mul_shoup` for every input. The arithmetic argument lives in separate integer lemmas, so the code stays readable.
- **Kani** proves bit-level facts the Creusot proofs rely on, and that CRT reconstruction never overflows.
- CI replays the full chain on every release tag.

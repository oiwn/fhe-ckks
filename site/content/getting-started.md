+++
title = "Getting started"
description = "Run the narrated CKKS examples, add the crate to a project, and run the formal proofs."
+++

## Run the examples

Every step of the scheme has a runnable example that narrates what happens and checks itself against plain `f64` math.

```bash
git clone https://github.com/oiwn/fhe-ckks
cd fhe-ckks
cargo run --example encrypt_add                 # encode, encrypt, add, decrypt
cargo run --release --example bootstrap_demo    # refresh a ciphertext
```

Add `--release` for the bootstrap examples and the large-degree ones (N = 8192).

| Step | Example | Shows |
|---|---|---|
| Encoding | [`encode_decode`](https://github.com/oiwn/fhe-ckks/blob/main/examples/encode_decode.rs) | Slots to polynomial and back, scale precision |
| Keys | [`keys`](https://github.com/oiwn/fhe-ckks/blob/main/examples/keys.rs) | Secret, public and relinearization keys |
| Add | [`encrypt_add`](https://github.com/oiwn/fhe-ckks/blob/main/examples/encrypt_add.rs) | Encrypt, add, decrypt, decode |
| Multiply | [`encrypt_mul`](https://github.com/oiwn/fhe-ckks/blob/main/examples/encrypt_mul.rs) | Multiply, relinearize, rescale |
| Levels | [`mod_switch`](https://github.com/oiwn/fhe-ckks/blob/main/examples/mod_switch.rs) | Mod switch vs rescale; align levels before adding |
| Key switch | [`key_switch`](https://github.com/oiwn/fhe-ckks/blob/main/examples/key_switch.rs) | Move a ciphertext to another secret key |
| Rotate | [`rotation_demo`](https://github.com/oiwn/fhe-ckks/blob/main/examples/rotation_demo.rs) | Slot rotation |
| Conjugate | [`conjugation`](https://github.com/oiwn/fhe-ckks/blob/main/examples/conjugation.rs) | Split real and imaginary parts |
| Depth | [`horner_chain`](https://github.com/oiwn/fhe-ckks/blob/main/examples/horner_chain.rs) | Multi-level polynomial over 4096 slots |
| Bootstrap | [`bootstrap_stages`](https://github.com/oiwn/fhe-ckks/blob/main/examples/bootstrap_stages.rs) | ModRaise, CoeffsToSlots, EvalMod, SlotsToCoeffs |
| Bootstrap | [`bootstrap_demo`](https://github.com/oiwn/fhe-ckks/blob/main/examples/bootstrap_demo.rs) | Refresh, multiply, refresh again |
| Application | [`sensor_std_dev`](https://github.com/oiwn/fhe-ckks/tree/main/examples/sensor_std_dev) | Encrypted standard deviation |
| Approximation | [`sqrt_chebyshev_plain`](https://github.com/oiwn/fhe-ckks/blob/main/examples/sqrt_chebyshev_plain.rs) | Chebyshev approximation of `sqrt(x)` |
| Arithmetic | [`modmul_methods`](https://github.com/oiwn/fhe-ckks/blob/main/examples/modmul_methods.rs) | `u128`, Barrett and Shoup modular multiplication |

## Use it in your code

FHE-CKKS is published on crates.io as `toy-heaan-ckks`, so the crate and import names below use that name.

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

//! Browser bindings: a fixed-degree CKKS context exported to JS, and the
//! staged std-dev demo ([`StdDevDemo`]).
//!
//! `const N` generics cannot cross the wasm-bindgen boundary, so the
//! degree is fixed per export: `Ckks` uses `N = 4096` (8 x 61-bit primes,
//! scale 2^50) for timings, `StdDevDemo` uses `N = 64`.
//! Ciphertexts are opaque handles; JS never sees ring data.
mod std_dev;

pub use std_dev::StdDevDemo;

use std::sync::Arc;

use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use toy_heaan_ckks::ckks::encoding::ckks_encoder::CkksEncoder;
use toy_heaan_ckks::ckks::engine::{CkksEngine, CkksParams};
use toy_heaan_ckks::ckks::keys::{
    PublicKey, RelinearizationKey, RotationKey, SecretKey,
};
use toy_heaan_ckks::ckks::{Ciphertext as RawCiphertext, Scale};
use toy_heaan_ckks::math::generate_primes;
use toy_heaan_ckks::rings::backends::rns_ntt::{RnsBasis, RnsPoly};
use wasm_bindgen::prelude::*;

const N: usize = 4096;
const PRIME_BITS: usize = 61;
const PRIME_COUNT: usize = 8;
const SCALE_BITS: i32 = 50;

type Poly = RnsPoly<N>;

/// An encrypted vector of `N / 2` real slots.
#[wasm_bindgen]
pub struct Ciphertext(RawCiphertext<Poly, N>);

#[wasm_bindgen]
impl Ciphertext {
    /// Remaining RNS level (primes left).
    #[must_use]
    pub fn level(&self) -> usize {
        self.0.level()
    }
}

/// Keys and engine for one session. Rotation key is for offset 1.
#[wasm_bindgen]
pub struct Ckks {
    basis: Arc<RnsBasis<N>>,
    engine: CkksEngine<Poly, N>,
    encoder: CkksEncoder<N>,
    rng: ChaCha20Rng,
    secret: SecretKey<Poly, N>,
    public: PublicKey<Poly, N>,
    relin: RelinearizationKey<Poly, N>,
    rotation: RotationKey<Poly, N>,
}

fn js_err(err: impl std::fmt::Display) -> JsError {
    JsError::new(&err.to_string())
}

#[wasm_bindgen]
impl Ckks {
    /// Generates all keys from a 32-byte seed (pass `crypto.getRandomValues`).
    ///
    /// # Errors
    /// Returns an error if the seed is not 32 bytes or key generation fails.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: &[u8]) -> Result<Ckks, JsError> {
        let seed: [u8; 32] = seed
            .try_into()
            .map_err(|_| JsError::new("seed must be 32 bytes"))?;
        let mut rng = ChaCha20Rng::from_seed(seed);
        let scale = Scale::power_of_two(SCALE_BITS).map_err(js_err)?;
        let primes = generate_primes(PRIME_BITS, PRIME_COUNT, N as u64);
        let basis = Arc::new(RnsBasis::<N>::new(primes).map_err(js_err)?);
        let engine = CkksEngine::<Poly, N>::new(
            basis.clone(),
            CkksParams {
                error_variance: 3.2,
                hamming_weight: N / 2,
                scale,
            },
        );
        let secret = engine.generate_secret_key(&mut rng).map_err(js_err)?;
        let public = engine
            .generate_public_key(&secret, &mut rng)
            .map_err(js_err)?;
        let relin = engine.generate_relin_key(&secret, &mut rng);
        let rotation = engine.generate_rotation_key(&secret, 1, &mut rng);
        Ok(Self {
            basis,
            engine,
            encoder: CkksEncoder::new(scale),
            rng,
            secret,
            public,
            relin,
            rotation,
        })
    }

    /// Number of slots (`N / 2`).
    #[must_use]
    pub fn slots(&self) -> usize {
        N / 2
    }

    /// Encodes and encrypts up to `slots()` values.
    ///
    /// # Errors
    /// Returns an error if there are too many values or one is too large.
    pub fn encrypt(&mut self, values: &[f64]) -> Result<Ciphertext, JsError> {
        let plain = self
            .encoder
            .try_encode::<Poly>(values, self.basis.clone())
            .map_err(js_err)?;
        Ok(Ciphertext(self.engine.encrypt(
            &plain,
            &self.public,
            &mut self.rng,
        )))
    }

    /// `a * b`, relinearized and rescaled (one level).
    ///
    /// # Errors
    /// Returns an error if the operands' levels or scales do not match.
    pub fn mul(
        &self,
        a: &Ciphertext,
        b: &Ciphertext,
    ) -> Result<Ciphertext, JsError> {
        let product = a.0.mul(&b.0, &self.relin);
        Ok(Ciphertext(product.rescale().map_err(js_err)?))
    }

    /// Rotates slots left by one.
    #[must_use]
    pub fn rotate(&self, ct: &Ciphertext) -> Ciphertext {
        Ciphertext(ct.0.rotate(&self.rotation))
    }

    /// Decrypts and decodes all slots.
    ///
    /// # Errors
    /// Returns an error if the ciphertext level is outside the chain.
    pub fn decrypt(&self, ct: &Ciphertext) -> Result<Vec<f64>, JsError> {
        let secret = self.secret.mod_switch_to(ct.0.level()).map_err(js_err)?;
        let encoder = CkksEncoder::<N>::new(ct.0.scale);
        Ok(encoder.decode(&CkksEngine::decrypt(&ct.0, &secret)))
    }
}

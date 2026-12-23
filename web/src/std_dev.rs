//! Staged encrypted standard deviation for the demo page.
//!
//! The same pipeline as `examples/sensor_std_dev`, run one stage per
//! `step()` call so the page can show and explain every intermediate value.
//! `N = 64` gives exactly 32 slots, one per reading, so nothing is tiled.
//! Each stage returns a [`Snapshot`]: what the server holds (ciphertext
//! excerpt, level, scale) and, for display only, the decrypted slots next to
//! the same quantity computed in plain f64.
//!
//! No `std::time::Instant` here: it panics on `wasm32-unknown-unknown`.
//! The page times each `step()` with `performance.now()`.
use std::sync::Arc;

use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha20Rng;
use serde::Serialize;
use toy_heaan_ckks::PolyRing;
use toy_heaan_ckks::ckks::algorithms::chebyshev::{
    eval_chebyshev_clenshaw, eval_chebyshev_encrypted, fit_chebyshev,
    to_chebyshev_domain,
};
use toy_heaan_ckks::ckks::algorithms::sum_slots::required_rotation_offsets;
use toy_heaan_ckks::ckks::encoding::ckks_encoder::CkksEncoder;
use toy_heaan_ckks::ckks::engine::{CkksEngine, CkksParams};
use toy_heaan_ckks::ckks::evaluator::LeveledEvaluator;
use toy_heaan_ckks::ckks::keys::{DIGIT_BITS, PublicKey, RotationKey, SecretKey};
use toy_heaan_ckks::ckks::{Ciphertext, Plaintext, Scale};
use toy_heaan_ckks::math::generate_primes;
use toy_heaan_ckks::rings::backends::rns_ntt::{RnsBasis, RnsPoly};
use wasm_bindgen::prelude::*;

// The client contract is shared with the native example, not copied.
#[allow(dead_code)]
#[path = "../../examples/sensor_std_dev/contract.rs"]
mod contract;
use contract::SensorContract;

const N: usize = 64;
const READINGS: usize = N / 2;
const SCALE_BITS: i32 = 61;
const CHEBYSHEV_DEGREE: usize = 7;
/// 6 levels for the statistics plus the Chebyshev sqrt depth.
/// Levels spent: mean 1, square 1, variance 1, sqrt 4 = 7; plus 2 that must
/// remain to hold the 2^61-scaled result with room for value and noise.
const PRIME_COUNT: usize = 9;
const ERROR_VARIANCE: f64 = 3.2;
/// Points of the sqrt-vs-polynomial chart on the fit interval.
const CHART_POINTS: usize = 48;
const STAGE_COUNT: usize = 12;

type Poly = RnsPoly<N>;
type Ct = Ciphertext<Poly, N>;

/// A labelled vector for the page to print (abbreviated) or chart.
#[derive(Serialize)]
struct Named {
    label: String,
    values: Vec<f64>,
}

/// A labelled scalar or short text, already formatted.
#[derive(Serialize)]
struct Fact {
    label: String,
    value: String,
}

/// One stage as the page sees it. Absent fields are omitted.
#[derive(Serialize, Default)]
struct Snapshot {
    id: &'static str,
    level: Option<usize>,
    log2_scale: Option<f64>,
    /// Centered coefficients of `c0` and `c1`: what the server holds.
    c0: Option<Vec<f64>>,
    c1: Option<Vec<f64>>,
    /// Slots decrypted with the secret key, for display only.
    decrypted: Option<Vec<f64>>,
    /// The same quantity in plain f64.
    expected: Option<Vec<f64>>,
    max_error: Option<f64>,
    /// The RNS primes `q_0 ..`, as decimal strings (u64 does not fit a JS
    /// number). Sent once, by the keys stage.
    primes: Option<Vec<String>>,
    vectors: Vec<Named>,
    facts: Vec<Fact>,
    done: bool,
}

impl Snapshot {
    fn new(id: &'static str) -> Self {
        Self {
            id,
            ..Self::default()
        }
    }

    fn vector(&mut self, label: impl Into<String>, values: Vec<f64>) {
        self.vectors.push(Named {
            label: label.into(),
            values,
        });
    }

    fn fact(&mut self, label: impl Into<String>, value: impl Into<String>) {
        self.facts.push(Fact {
            label: label.into(),
            value: value.into(),
        });
    }
}

fn js_err(err: impl std::fmt::Display) -> JsError {
    JsError::new(&err.to_string())
}

fn max_error(got: &[f64], want: &[f64]) -> f64 {
    got.iter()
        .zip(want)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Population variance (divide by n), matching the encrypted pipeline.
fn variance(values: &[f64]) -> f64 {
    let m = mean(values);
    values.iter().map(|x| (x - m).powi(2)).sum::<f64>() / values.len() as f64
}

fn kib(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

/// One random day: a diurnal curve with random base, swing and warmest
/// hour, plus up to 0.5 degC of jitter. Its std stays inside the demo
/// contract's [1, 8] degC.
fn random_day(rng: &mut ChaCha20Rng) -> Vec<f64> {
    let base = rng.random_range(5.0..25.0);
    let swing = rng.random_range(2.0..6.0);
    let warmest_hour = rng.random_range(13.0..17.0);
    (0..READINGS)
        .map(|i| {
            let hour = i as f64 * 24.0 / READINGS as f64;
            let phase = (hour - warmest_hour + 6.0) / 24.0 * std::f64::consts::TAU;
            base + swing * phase.sin() + rng.random_range(-0.5..0.5)
        })
        .collect()
}

/// Encrypted std-dev of one random day, one stage per [`StdDevDemo::step`].
#[wasm_bindgen]
pub struct StdDevDemo {
    rng: ChaCha20Rng,
    contract: SensorContract,
    readings: Vec<f64>,
    normalized: Vec<f64>,
    basis: Arc<RnsBasis<N>>,
    engine: CkksEngine<Poly, N>,
    params: CkksParams<N>,
    encoder: CkksEncoder<N>,
    secret: Option<SecretKey<Poly, N>>,
    public: Option<PublicKey<Poly, N>>,
    evaluator: Option<LeveledEvaluator<Poly, N>>,
    plain: Option<Plaintext<Poly, N>>,
    input: Option<Ct>,
    current: Option<Ct>,
    variance_ct: Option<Ct>,
    stage: usize,
}

#[wasm_bindgen]
impl StdDevDemo {
    /// A new random day from a 32-byte seed (`crypto.getRandomValues`).
    /// Builds the 13-prime chain; keys come later, in the keys stage.
    ///
    /// # Errors
    /// Returns an error if the seed is not 32 bytes or the chain fails.
    #[wasm_bindgen(constructor)]
    pub fn new(seed: &[u8]) -> Result<StdDevDemo, JsError> {
        let seed: [u8; 32] = seed
            .try_into()
            .map_err(|_| JsError::new("seed must be 32 bytes"))?;
        let mut rng = ChaCha20Rng::from_seed(seed);
        let contract = SensorContract::demo();
        let readings = random_day(&mut rng);
        let normalized = readings.iter().map(|&x| contract.normalize(x)).collect();
        let scale = Scale::power_of_two(SCALE_BITS).map_err(js_err)?;
        let primes = generate_primes(SCALE_BITS as usize, PRIME_COUNT, N as u64);
        let basis = Arc::new(RnsBasis::<N>::new(primes).map_err(js_err)?);
        let params = CkksParams {
            error_variance: ERROR_VARIANCE,
            hamming_weight: N / 2,
            scale,
        };
        Ok(Self {
            rng,
            contract,
            readings,
            normalized,
            engine: CkksEngine::new(basis.clone(), params.clone()),
            basis,
            params,
            encoder: CkksEncoder::new(scale),
            secret: None,
            public: None,
            evaluator: None,
            plain: None,
            input: None,
            current: None,
            variance_ct: None,
            stage: 0,
        })
    }

    /// The 32 generated readings, in degC.
    #[must_use]
    pub fn readings(&self) -> Vec<f64> {
        self.readings.clone()
    }

    /// Number of stages `step()` walks through.
    #[must_use]
    pub fn stage_count() -> usize {
        STAGE_COUNT
    }

    /// Runs the next stage and returns its snapshot as a plain JS object.
    ///
    /// # Errors
    /// Returns an error after the last stage or if a CKKS operation fails.
    pub fn step(&mut self) -> Result<JsValue, JsError> {
        let snapshot = match self.stage {
            0 => self.stage_readings(),
            1 => self.stage_normalize(),
            2 => self.stage_keys()?,
            3 => self.stage_encode()?,
            4 => self.stage_encrypt()?,
            5 => self.stage_sum()?,
            6 => self.stage_mean()?,
            7 => self.stage_center()?,
            8 => self.stage_square()?,
            9 => self.stage_variance()?,
            10 => self.stage_sqrt()?,
            11 => self.stage_result()?,
            _ => return Err(JsError::new("all stages already ran")),
        };
        self.stage += 1;
        serde_wasm_bindgen::to_value(&snapshot).map_err(js_err)
    }
}

// ---- Plain references ----
impl StdDevDemo {
    fn plain_mean(&self) -> f64 {
        mean(&self.normalized)
    }

    fn plain_centered(&self) -> Vec<f64> {
        let m = self.plain_mean();
        self.normalized.iter().map(|x| x - m).collect()
    }

    fn plain_variance(&self) -> f64 {
        variance(&self.normalized)
    }

    fn every_slot(value: f64) -> Vec<f64> {
        vec![value; READINGS]
    }

    fn missing(what: &str) -> JsError {
        JsError::new(&format!("stage order: {what} is not ready"))
    }

    fn evaluator(&self) -> Result<&LeveledEvaluator<Poly, N>, JsError> {
        self.evaluator.as_ref().ok_or_else(|| Self::missing("keys"))
    }

    fn current(&self) -> Result<&Ct, JsError> {
        self.current
            .as_ref()
            .ok_or_else(|| Self::missing("ciphertext"))
    }

    /// The first `READINGS` decoded slots of `ct`, decrypted for display.
    fn decrypt(&self, ct: &Ct) -> Result<Vec<f64>, JsError> {
        let plain = self.evaluator()?.decrypt(ct);
        let mut slots = CkksEncoder::<N>::new(ct.scale).decode(&plain);
        slots.truncate(READINGS);
        Ok(slots)
    }

    /// Fills the server view and the debug comparison for `ct`.
    fn show_ct(
        &self,
        snap: &mut Snapshot,
        ct: &Ct,
        expected: Vec<f64>,
    ) -> Result<(), JsError> {
        let got = self.decrypt(ct)?;
        snap.level = Some(ct.level());
        snap.log2_scale = Some(ct.scale.log2());
        snap.c0 = Some(ct.c0.to_centered_f64().to_vec());
        snap.c1 = Some(ct.c1.to_centered_f64().to_vec());
        snap.max_error = Some(max_error(&got, &expected));
        snap.decrypted = Some(got);
        snap.expected = Some(expected);
        Ok(())
    }
}

// ---- Stages ----
impl StdDevDemo {
    fn stage_readings(&self) -> Snapshot {
        let mut snap = Snapshot::new("readings");
        snap.vector("readings (degC)", self.readings.clone());
        snap.fact("readings", format!("{READINGS}, one every 45 min"));
        let min = self.readings.iter().copied().fold(f64::INFINITY, f64::min);
        let max = self
            .readings
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        snap.fact("range of the day", format!("[{min:.2}, {max:.2}] degC"));
        snap.fact("mean (plain)", format!("{:.3} degC", mean(&self.readings)));
        snap.fact(
            "std_dev (plain)",
            format!("{:.4} degC", variance(&self.readings).sqrt()),
        );
        snap
    }

    fn stage_normalize(&self) -> Snapshot {
        let c = &self.contract;
        let (var_lo, var_hi) = c.variance_interval();
        let mut snap = Snapshot::new("normalize");
        snap.vector("normalized x_n = (x - lo) / W", self.normalized.clone());
        snap.fact("reading range", format!("[{}, {}] degC", c.lo, c.hi));
        snap.fact("W = hi - lo", format!("{} degC", c.width()));
        snap.fact(
            "std_dev range",
            format!("[{}, {}] degC", c.std_min, c.std_max),
        );
        snap.fact(
            "sqrt fit interval",
            format!("[{var_lo:.6}, {var_hi:.6}] (normalized variance)"),
        );
        snap
    }

    fn stage_keys(&mut self) -> Result<Snapshot, JsError> {
        let secret = self
            .engine
            .generate_secret_key(&mut self.rng)
            .map_err(js_err)?;
        let public = self
            .engine
            .generate_public_key(&secret, &mut self.rng)
            .map_err(js_err)?;
        let poly_bytes = self.basis.channel_count() * N * 8;
        let gadget_terms = Poly::gadget_len(&self.basis, DIGIT_BITS);
        let switch_key_bytes = 2 * gadget_terms * poly_bytes;
        let offsets = required_rotation_offsets(READINGS);

        let mut snap = Snapshot::new("keys");
        snap.primes =
            Some(self.basis.moduli().iter().map(u64::to_string).collect());
        snap.vector(
            "secret key s (coefficients)",
            secret.poly.to_centered_f64().to_vec(),
        );
        // The public key itself, and the check b + a*s = e that only the
        // owner of s can do: it shows the hidden small noise.
        let mut noise = public.a.clone();
        noise *= &secret.poly;
        noise += &public.b;
        snap.vector(
            "a (uniform random mod Q)",
            public.a.to_centered_f64().to_vec(),
        );
        snap.vector("b = -a*s + e mod Q", public.b.to_centered_f64().to_vec());
        snap.vector(
            "b + a*s = e (needs s: small noise)",
            noise.to_centered_f64().to_vec(),
        );
        snap.fact("ring", format!("Z_Q[X]/(X^{N} + 1), {} slots", N / 2));
        snap.fact(
            "modulus Q",
            format!(
                "{PRIME_COUNT} primes x 61 bits = {} bits",
                self.basis.total_bits()
            ),
        );
        snap.fact(
            "secret key",
            format!(
                "{} nonzero of {N} coefficients in {{-1, 0, 1}}",
                self.params.hamming_weight
            ),
        );
        snap.fact("public key (b, a)", kib(2 * poly_bytes));
        snap.fact(
            "relinearization key",
            format!(
                "{} ({gadget_terms} gadget digits x 2 polys)",
                kib(switch_key_bytes)
            ),
        );
        snap.fact(
            "rotation keys",
            format!("offsets {offsets:?}, {} each", kib(switch_key_bytes)),
        );
        snap.fact(
            "note",
            "relin and rotation keys are regenerated per level, on first use",
        );

        self.evaluator =
            Some(LeveledEvaluator::new(self.params.clone(), secret.clone()));
        self.secret = Some(secret);
        self.public = Some(public);
        Ok(snap)
    }

    fn stage_encode(&mut self) -> Result<Snapshot, JsError> {
        let plain = self
            .encoder
            .try_encode::<Poly>(&self.normalized, self.basis.clone())
            .map_err(js_err)?;
        let mut snap = Snapshot::new("encode");
        snap.vector("slots (normalized readings)", self.normalized.clone());
        snap.vector(
            "plaintext polynomial coefficients",
            plain.poly.to_centered_f64().to_vec(),
        );
        snap.fact("scale", format!("2^{SCALE_BITS}"));
        snap.fact(
            "coefficients",
            format!("{N} integers carry {READINGS} real slots"),
        );
        self.plain = Some(plain);
        Ok(snap)
    }

    fn stage_encrypt(&mut self) -> Result<Snapshot, JsError> {
        let plain = self
            .plain
            .as_ref()
            .ok_or_else(|| Self::missing("plaintext"))?;
        let public = self
            .public
            .as_ref()
            .ok_or_else(|| Self::missing("public key"))?;
        let ct = self.engine.encrypt(plain, public, &mut self.rng);
        let mut snap = Snapshot::new("encrypt");
        self.show_ct(&mut snap, &ct, self.normalized.clone())?;
        self.input = Some(ct.clone());
        self.current = Some(ct);
        Ok(snap)
    }

    /// The rotation tree, step by step: after rotating by `2^k` and adding,
    /// slot `i` holds the sum of the `2^(k+1)` readings starting at `i`.
    fn stage_sum(&mut self) -> Result<Snapshot, JsError> {
        let secret = self
            .secret
            .as_ref()
            .ok_or_else(|| Self::missing("secret key"))?;
        let mut acc = self.current()?.clone();
        let secret_at_level = secret.mod_switch_to(acc.level()).map_err(js_err)?;
        let key_std = ERROR_VARIANCE.sqrt();
        let mut snap = Snapshot::new("sum");
        let mut window = 1;
        for offset in required_rotation_offsets(READINGS) {
            let key = RotationKey::generate(
                &secret_at_level,
                offset,
                key_std,
                &mut self.rng,
            );
            acc = acc.add(&acc.rotate(&key)).map_err(js_err)?;
            window *= 2;
            let last = window - 1;
            let label = if window == READINGS {
                format!("+ rot {offset}: every slot = sum of all {READINGS}")
            } else if window == 2 {
                format!("+ rot {offset}: slot 0 = x0+x1 (2 readings)")
            } else {
                format!(
                    "+ rot {offset}: slot 0 = x0+..+x{last} ({window} readings)"
                )
            };
            snap.vector(label, self.decrypt(&acc)?);
        }
        let total: f64 = self.normalized.iter().sum();
        self.show_ct(&mut snap, &acc, Self::every_slot(total))?;
        snap.fact(
            "rotations",
            format!("{} (log2 of {READINGS})", READINGS.ilog2()),
        );
        snap.fact("levels used", "0: rotations and additions are free");
        self.current = Some(acc);
        Ok(snap)
    }

    fn stage_mean(&mut self) -> Result<Snapshot, JsError> {
        let input_scale = self
            .input
            .as_ref()
            .ok_or_else(|| Self::missing("input"))?
            .scale;
        let before = self.current()?.level();
        let mean_ct = self
            .current()?
            .mul_const_to_scale(1.0 / READINGS as f64, input_scale)
            .map_err(js_err)?;
        let mut snap = Snapshot::new("mean");
        self.show_ct(&mut snap, &mean_ct, Self::every_slot(self.plain_mean()))?;
        snap.fact("constant", format!("1/{READINGS}, encoded at scale 2^61"));
        snap.fact("levels", format!("{before} -> {}", mean_ct.level()));
        self.current = Some(mean_ct);
        Ok(snap)
    }

    fn stage_center(&mut self) -> Result<Snapshot, JsError> {
        let input = self.input.as_ref().ok_or_else(|| Self::missing("input"))?;
        let mean_ct = self.current()?;
        let aligned = input.match_level(mean_ct).map_err(js_err)?;
        let centered = aligned.sub(mean_ct).map_err(js_err)?;
        let mut snap = Snapshot::new("center");
        self.show_ct(&mut snap, &centered, self.plain_centered())?;
        snap.fact(
            "level alignment",
            format!(
                "input dropped {} -> {} primes before subtracting",
                input.level(),
                aligned.level()
            ),
        );
        self.current = Some(centered);
        Ok(snap)
    }

    fn stage_square(&mut self) -> Result<Snapshot, JsError> {
        let centered = self.current()?.clone();
        let evaluator = self
            .evaluator
            .as_mut()
            .ok_or_else(|| Self::missing("keys"))?;
        let squared = evaluator.mul(&centered, &centered, &mut self.rng);
        let expected = self.plain_centered().iter().map(|d| d * d).collect();
        let mut snap = Snapshot::new("square");
        self.show_ct(&mut snap, &squared, expected)?;
        snap.fact(
            "scale before rescale",
            format!("2^{:.1}", 2.0 * centered.scale.log2()),
        );
        snap.fact(
            "levels",
            format!("{} -> {}", centered.level(), squared.level()),
        );
        self.current = Some(squared);
        Ok(snap)
    }

    fn stage_variance(&mut self) -> Result<Snapshot, JsError> {
        let squared = self.current()?.clone();
        let evaluator = self
            .evaluator
            .as_mut()
            .ok_or_else(|| Self::missing("keys"))?;
        let summed = evaluator.sum_slots(&squared, READINGS, &mut self.rng);
        let variance_ct = summed
            .mul_const(1.0 / READINGS as f64, squared.scale)
            .rescale()
            .map_err(js_err)?;
        let mut snap = Snapshot::new("variance");
        self.show_ct(
            &mut snap,
            &variance_ct,
            Self::every_slot(self.plain_variance()),
        )?;
        snap.fact(
            "levels",
            format!("{} -> {}", squared.level(), variance_ct.level()),
        );
        self.variance_ct = Some(variance_ct.clone());
        self.current = Some(variance_ct);
        Ok(snap)
    }

    fn stage_sqrt(&mut self) -> Result<Snapshot, JsError> {
        let (lower, upper) = self.contract.variance_interval();
        let coeffs = fit_chebyshev(f64::sqrt, lower, upper, CHEBYSHEV_DEGREE);
        let variance_ct = self.current()?.clone();
        let evaluator = self
            .evaluator
            .as_mut()
            .ok_or_else(|| Self::missing("keys"))?;
        let std_ct = eval_chebyshev_encrypted(
            &variance_ct,
            &coeffs,
            lower,
            upper,
            evaluator,
            &mut self.rng,
        )
        .map_err(js_err)?;
        let poly = |x: f64| {
            eval_chebyshev_clenshaw(to_chebyshev_domain(x, lower, upper), &coeffs)
        };
        let xs: Vec<f64> = (0..CHART_POINTS)
            .map(|i| lower + (upper - lower) * i as f64 / (CHART_POINTS - 1) as f64)
            .collect();
        let true_variance = self.plain_variance();

        let mut snap = Snapshot::new("sqrt");
        self.show_ct(&mut snap, &std_ct, Self::every_slot(true_variance.sqrt()))?;
        snap.vector("chebyshev coefficients c_0 .. c_7", coeffs.clone());
        snap.vector("chart x", xs.clone());
        snap.vector("chart sqrt(x)", xs.iter().map(|&x| x.sqrt()).collect());
        snap.vector("chart polynomial", xs.iter().map(|&x| poly(x)).collect());
        snap.fact("degree", CHEBYSHEV_DEGREE.to_string());
        snap.fact("fit interval", format!("[{lower:.6}, {upper:.6}]"));
        snap.fact(
            "approximation error at this variance",
            format!("{:.2e}", (poly(true_variance) - true_variance.sqrt()).abs()),
        );
        snap.fact(
            "levels",
            format!("{} -> {}", variance_ct.level(), std_ct.level()),
        );
        self.current = Some(std_ct);
        Ok(snap)
    }

    fn stage_result(&mut self) -> Result<Snapshot, JsError> {
        let width = self.contract.width();
        let std_ct = self.current()?.clone();
        let variance_ct = self
            .variance_ct
            .as_ref()
            .ok_or_else(|| Self::missing("variance"))?;
        let std_got = self.contract.restore_std(self.decrypt(&std_ct)?[0]);
        let variance_got = self.decrypt(variance_ct)?[0] * width * width;
        let std_plain = variance(&self.readings).sqrt();
        let variance_plain = variance(&self.readings);

        let mut snap = Snapshot::new("result");
        self.show_ct(
            &mut snap,
            &std_ct,
            Self::every_slot(self.plain_variance().sqrt()),
        )?;
        snap.fact(
            "W = hi - lo",
            format!("{width} degC (std_n x W = std in degC)"),
        );
        snap.fact(
            "primes left",
            format!("{} (minimum to hold a 2^61-scaled value)", std_ct.level()),
        );
        snap.fact("std_dev (encrypted)", format!("{std_got:.6} degC"));
        snap.fact("std_dev (plain f64)", format!("{std_plain:.6} degC"));
        snap.fact(
            "std_dev error",
            format!("{:.2e} degC", (std_got - std_plain).abs()),
        );
        snap.fact("variance (encrypted)", format!("{variance_got:.6} degC^2"));
        snap.fact(
            "variance (plain f64)",
            format!("{variance_plain:.6} degC^2"),
        );
        snap.fact(
            "variance error",
            format!("{:.2e} degC^2", (variance_got - variance_plain).abs()),
        );
        snap.done = true;
        Ok(snap)
    }
}

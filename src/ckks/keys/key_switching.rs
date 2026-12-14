//! Gadget key switching: the one operation behind relinearization and
//! rotation (fhetextbook D-3.8; OpenFHE `EvalKey`, BV variant).
//!
//! A polynomial `d` whose decryption contribution is `d * s_old` is turned
//! into a pair `(c0', c1')` with `c0' + c1' * s ~ d * s_old`. The key holds
//! one encryption of `s_old` per gadget term, so `d` can be split into small
//! digits before it meets the key noise.

use rand::Rng;

use crate::PolyRing;
use crate::ckks::errors::{CkksError, CkksResult};
use crate::ckks::keys::SecretKey;
use crate::rings::RingError;

/// Digit width for base-2^`DIGIT_BITS` gadget decomposition.
///
/// Each key-switch digit is bounded by `2^DIGIT_BITS`, so the noise added per
/// accumulated term is ~`2^DIGIT_BITS · σ` instead of ~`q_i · σ` (the old
/// CRT-channel-as-digit scheme). With 61-bit primes this gives
/// `ceil(61 / 20) = 4` digits per channel (one fewer gadget key entry than
/// DIGIT_BITS = 15) at moderately higher noise per switch; demo params
/// (12 primes) have headroom for it.
pub const DIGIT_BITS: u32 = 20;

/// Switches `d * s_old` to a ciphertext under `s`.
///
/// Entry `k` of the key satisfies
///
/// ```text
/// b[k] + a[k] * s ~ s_old.gadget_term(k)   (mod Q)
/// ```
///
/// For RNS, term `k = (i, j)` is digit `j` of channel `i` and the gadget
/// factor is `e_i * 2^(j * DIGIT_BITS)` (`e_i`: the CRT basis element).
/// The key is bound to the level it was generated at.
#[derive(Clone, Debug)]
pub struct KeySwitchingKey<P, const DEGREE: usize>
where
    P: PolyRing<DEGREE>,
{
    /// Uniformly random polynomials, one per gadget term.
    pub a: Vec<P>,
    /// `b[k] = -(a[k] * s) + e_k + s_old.gadget_term(k)`.
    pub b: Vec<P>,
}

impl<P: PolyRing<DEGREE>, const DEGREE: usize> KeySwitchingKey<P, DEGREE> {
    /// Encrypts every gadget term of `s_old` under `sk`, at `sk`'s level.
    pub fn generate<R: Rng>(
        sk: &SecretKey<P, DEGREE>,
        s_old: &P,
        error_std: f64,
        rng: &mut R,
    ) -> Self {
        let context = sk.poly.context();
        let terms = P::gadget_len(context, DIGIT_BITS);
        let mut a = Vec::with_capacity(terms);
        let mut b = Vec::with_capacity(terms);

        for k in 0..terms {
            let a_k = P::sample_uniform(context, rng);
            let e_k = P::sample_gaussian(error_std, context, rng);

            // b = -(a · s) + e + s_old scaled by gadget factor k
            let mut a_times_s = a_k.clone();
            a_times_s *= &sk.poly;
            let mut b_k = -a_times_s;
            b_k += &e_k;
            b_k += &s_old.gadget_term(k, DIGIT_BITS);

            a.push(a_k);
            b.push(b_k);
        }

        Self { a, b }
    }

    /// Returns `(c0', c1')` with `c0' + c1' * s ~ d * s_old`:
    ///
    /// ```text
    /// c0' = sum_k decompose(d)[k] * b[k]
    /// c1' = sum_k decompose(d)[k] * a[k]
    /// ```
    ///
    /// Every digit coefficient is below `2^DIGIT_BITS`, which keeps the noise
    /// picked up from the key errors small regardless of the modulus size.
    /// `d` must sit at the key's level.
    ///
    /// This is a fail-fast wrapper around [`Self::try_switch`].
    ///
    /// # Panics
    /// Panics if the key's gadget vectors are malformed (wrong length or a
    /// foreign context) or if `d` sits at another level. Call
    /// [`Self::try_switch`] to handle those cases as errors.
    pub fn switch(&self, d: &P) -> (P, P) {
        self.try_switch(d)
            .expect("key switch: level, context or gadget length mismatch")
    }

    /// Fallible form of [`Self::switch`]; returns the same output.
    ///
    /// Before decomposing `d` or doing any ring arithmetic, this checks that
    /// `a.len()` and `b.len()` both equal
    /// `P::gadget_len(d.context(), DIGIT_BITS)` and that every key component
    /// shares `d`'s context. Adjacent levels can have the same gadget count,
    /// so the context check -- not the length check -- is what rejects a key
    /// from another level. The backend contract for [`PolyRing::decompose`]
    /// guarantees exactly `gadget_len` terms; if a backend violates it, the
    /// mismatch is reported instead of silently dropping terms.
    ///
    /// # Errors
    /// - [`CkksError::GadgetLengthMismatch`] if either gadget vector has the
    ///   wrong number of terms for `d`'s level.
    /// - [`RingError::IncompatibleContext`] if any `a[k]` or `b[k]` lives in
    ///   another context.
    /// - [`CkksError::InvalidParameter`] if the backend's `decompose`
    ///   returns the wrong number of terms.
    pub fn try_switch(&self, d: &P) -> CkksResult<(P, P)> {
        let expected = P::gadget_len(d.context(), DIGIT_BITS);
        if self.a.len() != expected || self.b.len() != expected {
            return Err(CkksError::GadgetLengthMismatch {
                expected,
                a_len: self.a.len(),
                b_len: self.b.len(),
            });
        }
        if !self
            .a
            .iter()
            .chain(&self.b)
            .all(|key_poly| d.same_context(key_poly))
        {
            return Err(RingError::IncompatibleContext.into());
        }

        let digits = d.decompose(DIGIT_BITS);
        if digits.len() != expected {
            return Err(CkksError::InvalidParameter {
                message: format!(
                    "backend decompose returned {} terms, expected {expected}",
                    digits.len()
                ),
            });
        }

        let mut c0 = P::zero(d.context());
        let mut c1 = P::zero(d.context());
        for ((digit, a_k), b_k) in digits.iter().zip(&self.a).zip(&self.b) {
            let mut tb = digit.clone();
            tb *= b_k;
            c0 += &tb;

            let mut ta = digit.clone();
            ta *= a_k;
            c1 += &ta;
        }
        Ok((c0, c1))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rand::SeedableRng;
    use rand_chacha::ChaCha20Rng;

    use super::*;
    use crate::ckks::keys::SecretKeyParams;
    use crate::math::generate_primes;
    use crate::rings::backends::rns_ntt::{RnsBasis, RnsPoly};

    const N: usize = 16;

    /// Three 30-bit primes (Q ~ 2^90), a secret key and a seeded RNG.
    fn setup() -> (Arc<RnsBasis<N>>, SecretKey<RnsPoly<N>, N>, ChaCha20Rng) {
        let basis =
            Arc::new(RnsBasis::new(generate_primes(30, 3, N as u64)).unwrap());
        let mut rng = ChaCha20Rng::seed_from_u64(1);
        let params = SecretKeyParams::new(N / 2).unwrap();
        let sk = SecretKey::generate(&params, &basis, &mut rng).unwrap();
        (basis, sk, rng)
    }

    /// Max |coeff| of `c0 + c1 * s - d * s_old` for a uniform `d`.
    fn switch_residual(
        basis: &Arc<RnsBasis<N>>,
        sk: &SecretKey<RnsPoly<N>, N>,
        s_old: &RnsPoly<N>,
        rng: &mut ChaCha20Rng,
    ) -> i64 {
        let ksk = KeySwitchingKey::generate(sk, s_old, 3.2, rng);
        let d = RnsPoly::sample_uniform(basis, rng);
        let (c0, mut lhs) = ksk.try_switch(&d).expect("generated key is valid");
        lhs *= &sk.poly;
        lhs += &c0;
        let mut want = d;
        want *= s_old;
        lhs -= &want;
        lhs.to_coeffs().iter().map(|c| c.abs()).max().unwrap()
    }

    /// A generated key and a uniform `d` at the key's level.
    fn key_and_input(
        basis: &Arc<RnsBasis<N>>,
        sk: &SecretKey<RnsPoly<N>, N>,
        rng: &mut ChaCha20Rng,
    ) -> (KeySwitchingKey<RnsPoly<N>, N>, RnsPoly<N>) {
        let ksk = KeySwitchingKey::generate(sk, &sk.poly, 3.2, rng);
        let d = RnsPoly::sample_uniform(basis, rng);
        (ksk, d)
    }

    fn expected_terms(basis: &Arc<RnsBasis<N>>) -> usize {
        RnsPoly::gadget_len(basis, DIGIT_BITS)
    }

    /// Asserts `try_switch` reports the exact gadget counts.
    fn assert_length_error(
        ksk: &KeySwitchingKey<RnsPoly<N>, N>,
        d: &RnsPoly<N>,
        expected: usize,
        a_len: usize,
        b_len: usize,
    ) {
        match ksk.try_switch(d) {
            Err(CkksError::GadgetLengthMismatch {
                expected: got_expected,
                a_len: got_a,
                b_len: got_b,
            }) => {
                assert_eq!(
                    (got_expected, got_a, got_b),
                    (expected, a_len, b_len),
                    "GadgetLengthMismatch fields"
                );
            }
            other => panic!("expected GadgetLengthMismatch, got {other:?}"),
        }
    }

    fn assert_incompatible_context(
        ksk: &KeySwitchingKey<RnsPoly<N>, N>,
        d: &RnsPoly<N>,
    ) {
        match ksk.try_switch(d) {
            Err(CkksError::Ring(RingError::IncompatibleContext)) => {}
            other => panic!("expected IncompatibleContext, got {other:?}"),
        }
    }

    // Noise bound: 6 terms * N * 2^20 (digit) * ~20 (error) < 2^32, far
    // below Q ~ 2^90; a wrong switch leaves Q-sized coefficients.
    const NOISE_BOUND: i64 = 1 << 40;

    #[test]
    fn switch_from_s_squared_leaves_small_noise() {
        let (basis, sk, mut rng) = setup();
        let mut s_sq = sk.poly.clone();
        s_sq *= &sk.poly;
        let residual = switch_residual(&basis, &sk, &s_sq, &mut rng);
        assert!(residual < NOISE_BOUND, "residual {residual}");
    }

    #[test]
    fn switch_from_rotated_key_leaves_small_noise() {
        let (basis, sk, mut rng) = setup();
        let s_rot = sk.poly.rotate_slots(3);
        let residual = switch_residual(&basis, &sk, &s_rot, &mut rng);
        assert!(residual < NOISE_BOUND, "residual {residual}");
    }

    #[test]
    fn try_switch_matches_switch_on_generated_key() {
        let (basis, sk, mut rng) = setup();
        let (ksk, d) = key_and_input(&basis, &sk, &mut rng);
        let checked = ksk.try_switch(&d).expect("generated key is valid");
        let fail_fast = ksk.switch(&d);
        // Raw components can exceed i64; subtracting makes the centered
        // coefficients small, so the difference is exactly zero.
        let mut diff0 = checked.0.clone();
        diff0 -= &fail_fast.0;
        assert_eq!(diff0.to_coeffs(), [0i64; N]);
        let mut diff1 = checked.1.clone();
        diff1 -= &fail_fast.1;
        assert_eq!(diff1.to_coeffs(), [0i64; N]);
    }

    // Release-mode regressions: malformed vectors must never be silently
    // zipped short. These also run without debug assertions.
    #[test]
    fn short_or_long_gadget_vectors_report_lengths() {
        let (basis, sk, mut rng) = setup();
        let (ksk, d) = key_and_input(&basis, &sk, &mut rng);
        let expected = expected_terms(&basis);

        let mut short_a = ksk.clone();
        short_a.a.pop();
        assert_length_error(&short_a, &d, expected, expected - 1, expected);

        let mut long_a = ksk.clone();
        long_a.a.push(RnsPoly::sample_uniform(&basis, &mut rng));
        assert_length_error(&long_a, &d, expected, expected + 1, expected);

        let mut short_b = ksk.clone();
        short_b.b.pop();
        assert_length_error(&short_b, &d, expected, expected, expected - 1);

        let mut long_b = ksk.clone();
        long_b.b.push(RnsPoly::sample_uniform(&basis, &mut rng));
        assert_length_error(&long_b, &d, expected, expected, expected + 1);

        let message = short_a.try_switch(&d).unwrap_err().to_string();
        assert!(message.contains("expected"), "{message}");
        assert!(message.contains("a.len() ="), "{message}");
        assert!(message.contains("b.len() ="), "{message}");
    }

    #[test]
    fn foreign_equal_parameters_context_in_later_term_is_rejected() {
        let (basis, sk, mut rng) = setup();
        let (ksk, d) = key_and_input(&basis, &sk, &mut rng);
        let foreign =
            Arc::new(RnsBasis::new(generate_primes(30, 3, N as u64)).unwrap());
        assert_eq!(foreign.moduli(), basis.moduli());
        assert!(!Arc::ptr_eq(&foreign, &basis));

        let mut foreign_a = ksk.clone();
        let last = foreign_a.a.len() - 1;
        foreign_a.a[last] = RnsPoly::sample_uniform(&foreign, &mut rng);
        assert_incompatible_context(&foreign_a, &d);

        let mut foreign_b = ksk.clone();
        let last = foreign_b.b.len() - 1;
        foreign_b.b[last] = RnsPoly::sample_uniform(&foreign, &mut rng);
        assert_incompatible_context(&foreign_b, &d);
    }

    #[test]
    fn key_generated_at_another_level_is_rejected() {
        let (basis, sk, mut rng) = setup();
        let (ksk, _) = key_and_input(&basis, &sk, &mut rng);
        let expected = expected_terms(&basis);

        // Key at three channels, input at two: both vectors are too long.
        let lower = basis.at_level(2).expect("level 2 exists");
        let d_low = RnsPoly::sample_uniform(&lower, &mut rng);
        assert_length_error(
            &ksk,
            &d_low,
            expected_terms(&lower),
            expected,
            expected,
        );

        // Key at two channels, input at three: both vectors are too short.
        let params = SecretKeyParams::new(N / 2).unwrap();
        let sk_low = SecretKey::generate(&params, &lower, &mut rng).unwrap();
        let ksk_low =
            KeySwitchingKey::generate(&sk_low, &sk_low.poly, 3.2, &mut rng);
        let low_terms = expected_terms(&lower);
        let d_high = RnsPoly::sample_uniform(&basis, &mut rng);
        assert_length_error(&ksk_low, &d_high, expected, low_terms, low_terms);
    }

    #[test]
    #[should_panic(
        expected = "key switch: level, context or gadget length mismatch"
    )]
    fn switch_wrapper_panics_on_malformed_key() {
        let (basis, sk, mut rng) = setup();
        let (mut ksk, d) = key_and_input(&basis, &sk, &mut rng);
        ksk.b.pop();
        let _ = ksk.switch(&d);
    }
}

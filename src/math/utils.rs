use super::modular::mul_mod;
use super::primes::get_first_prime_down;

/// Inverse of `value` modulo `modulus`: the `x` in `[0, modulus)` with
/// `value * x mod modulus == 1`.
///
/// Extended Euclid on `i128`, so every `u64` input is exact (the Bezout
/// coefficients stay below `modulus` in absolute value).
///
/// # Panics
/// Panics if `modulus < 2`, or if `value` and `modulus` are not coprime.
#[must_use]
pub fn mod_inverse(value: u64, modulus: u64) -> u64 {
    assert!(modulus >= 2, "mod_inverse: modulus must be at least 2");
    // Invariant: each remainder == its coefficient * value (mod modulus).
    let (mut old_remainder, mut remainder) =
        (i128::from(value % modulus), i128::from(modulus));
    let (mut old_coeff, mut coeff) = (1i128, 0i128);
    while remainder != 0 {
        let quotient = old_remainder / remainder;
        (old_remainder, remainder) =
            (remainder, old_remainder - quotient * remainder);
        (old_coeff, coeff) = (coeff, old_coeff - quotient * coeff);
    }
    assert_eq!(old_remainder, 1, "mod_inverse: values must be coprime");
    // `rem_euclid` lands in [0, modulus), which fits in a u64.
    old_coeff.rem_euclid(i128::from(modulus)) as u64
}

/// Chinese remaindering: the unique `x` in `[0, P)` with
/// `x mod primes[i] == residues[i]`, where `P` is the product of `primes`.
///
/// Each term `residue * (P / p) * inverse` is formed as
/// `((residue * inverse) mod p) * (P / p)`. The first factor is below `p`,
/// so the term is below `P`, and the running sum is reduced without ever
/// exceeding `P`. Nothing overflows as long as `P` itself fits in a `u64`.
///
/// # Panics
/// Panics if the slices differ in length, if the product of `primes`
/// overflows `u64`, or if the primes are not pairwise coprime.
#[must_use]
pub fn crt_reconstruct(residues: &[u64], primes: &[u64]) -> u64 {
    assert_eq!(
        residues.len(),
        primes.len(),
        "crt_reconstruct: one residue per prime"
    );
    let product = primes
        .iter()
        .try_fold(1u64, |acc, &prime| acc.checked_mul(prime))
        .expect("crt_reconstruct: product of primes must fit in a u64");

    let mut result = 0u64;
    for (&residue, &prime) in residues.iter().zip(primes) {
        let partial_product = product / prime;
        let inverse = mod_inverse(partial_product, prime);
        // digit < prime, so digit * partial_product < product.
        let digit = mul_mod(residue, inverse, prime);
        let term = digit * partial_product;
        // (result + term) mod product, with both summands below product.
        let room = product - result;
        result = if term >= room {
            term - room
        } else {
            result + term
        };
    }

    result
}

/// Generate `count` distinct NTT-friendly primes with the requested bit width.
///
/// The search starts from the largest `bit_size`-wide integer and walks
/// downward in steps of `2 * degree`, ensuring every returned prime satisfies
/// the NTT constraint `p ≡ 1 (mod 2 * degree)`.
///
/// ```
/// use toy_heaan_ckks::math::{generate_primes, is_ntt_friendly_prime};
///
/// let degree = 1024;
/// let primes = generate_primes(32, 3, degree);
/// assert_eq!(primes.len(), 3);
/// for p in primes {
///     assert!(is_ntt_friendly_prime(p, degree as u64));
/// }
/// ```
pub fn generate_primes(bit_size: usize, count: usize, degree: u64) -> Vec<u64> {
    assert!((4..=63).contains(&bit_size));
    assert!(count > 0, "prime count must be positive");
    assert!(degree > 0, "degree must be positive");

    let upper_bound = (1u64 << bit_size).saturating_sub(1);
    let lower_bound = 1u64 << (bit_size - 1);

    let mut primes = Vec::with_capacity(count);
    let mut cursor = get_first_prime_down(upper_bound.saturating_add(1), degree)
        .unwrap_or_else(|| {
            panic!(
                "Failed to find NTT prime below {bit_size} bits for degree {degree}"
            )
        });

    while primes.len() < count {
        if cursor < lower_bound {
            break;
        }
        primes.push(cursor);
        match get_first_prime_down(cursor, degree) {
            Some(next) => cursor = next,
            None => break,
        }
    }

    assert!(
        primes.len() == count,
        "Unable to find {count} NTT primes with {bit_size}-bit ceiling for degree {degree}"
    );

    primes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::primes::is_ntt_friendly_prime;

    #[test]
    fn generates_ntt_primes_in_range() {
        let degree = 1024;
        let primes = generate_primes(20, 3, degree);
        assert_eq!(primes.len(), 3);

        for &prime in &primes {
            assert!(prime >= (1u64 << 19));
            assert!(prime < (1u64 << 20));
            assert!(is_ntt_friendly_prime(prime, degree));
        }
    }

    /// Residues of `value` per prime, reconstructed back to `value`.
    fn assert_round_trip(value: u64, primes: &[u64]) {
        let residues: Vec<u64> = primes.iter().map(|&p| value % p).collect();
        assert_eq!(crt_reconstruct(&residues, primes), value);
    }

    #[test]
    fn crt_reconstruct_22_bit_primes_that_used_to_overflow() {
        let primes = [4_194_301u64, 8_388_593]; // 2^22 - 3, 2^23 - 15
        let product = primes[0] * primes[1];
        for value in [0, 1, 123_456_789_012, product / 2, product - 1] {
            assert_round_trip(value, &primes);
        }
    }

    #[test]
    fn crt_reconstruct_product_above_2_63() {
        // (2^32 - 5) * (2^32 - 17) is about 2^64 - 2^36: the running sum
        // would overflow if it were added before reducing.
        let primes = [4_294_967_291u64, 4_294_967_279];
        let product = primes[0] * primes[1];
        assert!(product > 1 << 63);
        for value in [0, 1, (1 << 63) + 12_345, product - 1] {
            assert_round_trip(value, &primes);
        }
    }

    #[test]
    fn crt_reconstruct_three_ntt_primes() {
        let primes = generate_primes(20, 3, 1024);
        let product: u64 = primes.iter().product();
        for value in [0, 42, product / 3, product - 1] {
            assert_round_trip(value, &primes);
        }
    }

    #[test]
    #[should_panic(expected = "product of primes must fit")]
    fn crt_reconstruct_rejects_product_above_u64() {
        let primes = [(1u64 << 61) - 1, 31];
        let _ = crt_reconstruct(&[0, 0], &primes);
    }

    #[test]
    fn mod_inverse_above_i64_range() {
        // 2^64 - 59 is prime and above i64::MAX: the old `as i64` cast
        // wrapped it to a negative number.
        let modulus = 18_446_744_073_709_551_557u64;
        for value in [2, 3, (1 << 63) + 1, modulus - 1] {
            let inverse = mod_inverse(value, modulus);
            assert!(inverse < modulus);
            assert_eq!(mul_mod(value, inverse, modulus), 1);
        }
    }

    #[test]
    #[should_panic(expected = "must be coprime")]
    fn mod_inverse_rejects_common_factor() {
        let _ = mod_inverse(6, 9);
    }

    #[test]
    #[should_panic(expected = "Unable to find")]
    fn panics_when_not_enough_primes() {
        // Too many primes requested for small bit range should panic
        let _ = generate_primes(4, 10, 2);
    }
}

/// Kani proof harnesses: run with `cargo kani`.
#[cfg(kani)]
mod verification {
    use super::*;

    /// Small primes: the CRT result has the right residue in each channel.
    #[kani::proof]
    #[kani::unwind(16)]
    fn crt_reconstruct_small_primes_is_correct() {
        let primes = [17u64, 97];
        let residues: [u64; 2] = kani::any();
        kani::assume(residues[0] < primes[0] && residues[1] < primes[1]);

        let value = crt_reconstruct(&residues, &primes);

        assert!(value < primes[0] * primes[1]);
        assert_eq!(value % primes[0], residues[0]);
        assert_eq!(value % primes[1], residues[1]);
    }

    /// The former overflow case (`7oid`): with a 22-bit and a 23-bit prime
    /// (product about 2^45) no step overflows or panics, for every pair of
    /// residues. Before the fix, `residue * partial_product * inverse`
    /// overflowed `u64` here.
    #[kani::proof]
    #[kani::unwind(64)]
    fn crt_reconstruct_22_bit_primes_does_not_overflow() {
        let primes = [4_194_301u64, 8_388_593]; // 2^22 - 3, 2^23 - 15
        let residues: [u64; 2] = kani::any();
        kani::assume(residues[0] < primes[0] && residues[1] < primes[1]);

        let value = crt_reconstruct(&residues, &primes);

        assert!(value < primes[0] * primes[1]);
    }

    /// Product above 2^63 (two 32-bit primes): the running sum is reduced
    /// without overflowing, for every pair of residues.
    #[kani::proof]
    #[kani::unwind(80)]
    fn crt_reconstruct_product_above_2_63_does_not_overflow() {
        let primes = [4_294_967_291u64, 4_294_967_279]; // 2^32 - 5, 2^32 - 17
        let residues: [u64; 2] = kani::any();
        kani::assume(residues[0] < primes[0] && residues[1] < primes[1]);

        let value = crt_reconstruct(&residues, &primes);

        assert!(value < primes[0] * primes[1]);
    }
}

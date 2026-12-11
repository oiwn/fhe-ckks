//! Integer lemmas behind the Creusot contracts in [`super`].
//!
//! Creusot only: these are logic functions over mathematical integers
//! (`Int`), checked by `cargo creusot` and never run. Normal rustc erases
//! them. `word()` is the u64 word base `2^64`.
//!
//! The code in `modular.rs` keeps only its contracts and one ghost call per
//! proof; the arithmetic argument lives here.

#[allow(unused_imports)]
use creusot_std::prelude::{Int, ensures, logic, pearlite, requires};

/// The u64 word base, `2^64`.
#[logic(open, inline)]
pub fn word() -> Int {
    pearlite! { u64::MAX@ + 1 }
}

/// Shoup's quotient estimate `floor(v * c / 2^64)`.
#[logic(open, inline)]
pub fn shoup_estimate(v: Int, c: Int) -> Int {
    pearlite! { v * c / word() }
}

/// Shoup's estimate undershoots the true quotient by at most one:
/// `e * m <= v * w < (e + 2) * m` for `e = shoup_estimate(v, c)` and the
/// companion `c = floor(w * 2^64 / m)`.
///
/// Proof: scale the two floor bounds (`c * m <= w * B < c * m + m` and
/// `e * B <= v * c < e * B + B`) by `v` and `m`, add them, and cancel `B`.
#[logic(opaque)]
#[requires(0 < m && 0 <= w && w < m && 0 <= v && v < word())]
#[requires(c == w * word() / m)]
#[ensures(shoup_estimate(v, c) * m <= v * w)]
#[ensures(v * w < (shoup_estimate(v, c) + 2) * m)]
pub fn shoup_estimate_bounds(v: Int, w: Int, c: Int, m: Int) {
    pearlite! {
        division_identity(w * word(), m);
        division_identity(v * c, word());
        // Lower bound: e*B*m <= v*c*m <= v*w*B, then cancel B.
        scale_le(shoup_estimate(v, c) * word(), v * c, m);
        scale_le(c * m, w * word(), v);
        cancel_le(shoup_estimate(v, c) * m, v * w, word());
        // Upper bound: v*w*B <= v*c*m + v*m <= (e*B + B - 1)*m + (B - 1)*m.
        scale_le(w * word(), c * m + m, v);
        scale_le(v * c, shoup_estimate(v, c) * word() + word() - 1, m);
        scale_le(v, word() - 1, m);
        cancel_lt(v * w, (shoup_estimate(v, c) + 2) * m, word())
    }
}

/// The whole `mul_shoup` argument over integers. For the true difference
/// `d = v * w - e * m` (with `e = shoup_estimate(v, c)`): `0 <= d < 2 * m`,
/// `d` is below `2^64` (so wrapped u64 arithmetic computes it exactly), and
/// one conditional subtraction of `m` gives `v * w % m`.
#[logic(opaque)]
#[requires(0 < m && m < 0x4000_0000_0000_0000 && 0 <= w && w < m)]
#[requires(0 <= v && v < word())]
#[requires(c == w * word() / m)]
#[ensures(0 <= v * w - shoup_estimate(v, c) * m)]
#[ensures(v * w - shoup_estimate(v, c) * m < 2 * m)]
#[ensures(2 * m < word())]
#[ensures(v * w - shoup_estimate(v, c) * m >= m ==>
    v * w - shoup_estimate(v, c) * m - m == v * w % m)]
#[ensures(v * w - shoup_estimate(v, c) * m < m ==>
    v * w - shoup_estimate(v, c) * m == v * w % m)]
pub fn shoup_remainder(v: Int, w: Int, c: Int, m: Int) {
    pearlite! {
        shoup_estimate_bounds(v, w, c, m);
        // Each branch: v * w = quotient * m + rest with rest in [0, m).
        if v * w - shoup_estimate(v, c) * m >= m {
            remainder_is_unique(
                v * w, shoup_estimate(v, c) + 1, m,
                v * w - shoup_estimate(v, c) * m - m,
            )
        } else {
            remainder_is_unique(
                v * w, shoup_estimate(v, c), m,
                v * w - shoup_estimate(v, c) * m,
            )
        }
    }
}

/// The Euclidean remainder is unique. If
/// `value = quotient * modulus + rest` with `0 <= rest < modulus`, then
/// `value % modulus == rest`.
#[logic(opaque)]
#[requires(0 <= value && 0 < modulus && 0 <= rest && rest < modulus)]
#[requires(value == quotient * modulus + rest)]
#[ensures(value % modulus == rest)]
pub fn remainder_is_unique(value: Int, quotient: Int, modulus: Int, rest: Int) {
    // Both `quotient` and `value / modulus` give a remainder in
    // [0, modulus), so they differ by a multiple of `modulus` below it.
    pearlite! {
        division_identity(value, modulus);
        multiple_below_modulus_is_zero(quotient - value / modulus, modulus)
    }
}

/// `value = (value / modulus) * modulus + value % modulus` with the
/// remainder in `[0, modulus)`. Spec `%` truncates like Rust's, so it needs
/// `0 <= value`.
#[logic(opaque)]
#[requires(0 <= value && 0 < modulus)]
#[ensures(value == value / modulus * modulus + value % modulus)]
#[ensures(0 <= value % modulus && value % modulus < modulus)]
pub fn division_identity(value: Int, modulus: Int) {}

/// `count * modulus` strictly inside `(-modulus, modulus)` forces
/// `count == 0`.
#[logic(opaque)]
#[requires(0 < modulus)]
#[requires(-modulus < count * modulus && count * modulus < modulus)]
#[ensures(count == 0)]
pub fn multiple_below_modulus_is_zero(count: Int, modulus: Int) {}

/// Multiplying both sides by `k >= 0` keeps `<=`.
#[logic(opaque)]
#[requires(a <= b && 0 <= k)]
#[ensures(a * k <= b * k)]
pub fn scale_le(a: Int, b: Int, k: Int) {}

/// Dividing both sides of `<=` by `k > 0`.
#[logic(opaque)]
#[requires(0 < k && a * k <= b * k)]
#[ensures(a <= b)]
pub fn cancel_le(a: Int, b: Int, k: Int) {}

/// Dividing both sides of `<` by `k > 0`.
#[logic(opaque)]
#[requires(0 < k && a * k < b * k)]
#[ensures(a < b)]
pub fn cancel_lt(a: Int, b: Int, k: Int) {}

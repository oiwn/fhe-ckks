# Reference ring contract (crypto-bigint backend)

Task `z2f4`, input to [0022](../tasks/0022-reference-backend.md) and roadmap M2.6. Describes a second `PolyRing` backend that stores each coefficient as one big integer modulo the full product modulus, and the checks that compare it with `rns_ntt`.

**Decided 2026-12-14 (operator):** the reference backend rescales with **nearest rounding**, `round(c / q_last)`, as M2.6 specifies. `rns_ntt` keeps floor division until a separate task moves it (see Rescale).

## Representation

- **Chain.** Built from the same ordered primes `q_1, ..., q_L` as [`RnsBasis`](../../src/rings/backends/rns_ntt/basis.rs). Level `l` has one product modulus `Q_l = q_1 * ... * q_l`. Each level is an `Arc` context that links to level `l - 1` (`next`) and can look up any lower level (`at_level`), so every polynomial at level `l` shares one context. `same_context` compares pointers, as in `rns_ntt`.
- **Coefficients.** `DEGREE` values of `crypto_bigint::BoxedUint`, each kept in `[0, Q_l)`. Precision is chosen at runtime once per chain: `coeff_bits = bits(Q_L)` rounded up to whole limbs. Enable the `alloc` feature. `crypto-bigint 0.7` uses `rand_core 0.10`, matching our `rand 0.10`.
- **Widening.** A product of two coefficients needs `2 * coeff_bits` bits, and a negacyclic sum of `DEGREE` products needs `2 * coeff_bits + log2(DEGREE)` plus one bit for the sign trick below. Use `concatenating_mul` (the `mul` name is deprecated in 0.7), widen the accumulator to that precision, and reduce with `rem` by `NonZero<BoxedUint>` at the end of each output coefficient. Never use `wrapping_mul` or a fixed-width `Uint`: wrapping at the limb width computes in `Z_(2^w)`, a different ring.
- **Constant time** is not a goal. Vartime operations (`rem_vartime`) are acceptable; this is a test oracle at toy `N`.

## Operations

`Q` is the modulus of the operand's level, `c` a coefficient in `[0, Q)`, `centered(c)` the representative in `(-Q/2, Q/2]`.

| `PolyRing` item | Reference semantics |
|---|---|
| `zero`, `context` | all-zero coefficients; the level's `Arc` |
| `same_context` | `Arc::ptr_eq` |
| `+=`, `-=`, `neg` | `add_mod`, `sub_mod`, `neg_mod` per coefficient |
| `*=` | schoolbook: `r[k] = sum_{i+j=k} a_i b_j - sum_{i+j=k+N} a_i b_j`; accumulate the two sums separately in widened integers, then `(pos mod Q) sub_mod (neg mod Q)` |
| `from_coeffs` | `c = v mod Q` for `i64 v` (`-1 -> Q - 1`) |
| `to_coeffs` | `centered(c)` as `i64`; panic if out of range (trait contract) |
| `from_rounded_f64` | error `CoefficientTooLarge` unless finite and `abs(v) < 2^(modulus_bits - 1)`; convert exactly (f64 integers above 2^63 via mantissa and shift), then reduce mod `Q` |
| `to_centered_f64` | `centered(c)` converted to `f64` (round to nearest) |
| `sample_uniform` | `random_mod_vartime(rng, Q)` per coefficient |
| `sample_gaussian`, `sample_ternary` | same `i64` sampling as `rns_ntt` (shared helpers), then `from_coeffs` |
| `automorphism(e)` | coefficient `i` moves to `j = i*e mod 2N`; negate (`Q - c`) when `j >= N` |
| `rotate_slots` | trait default |
| `level` | `l` |
| `modulus_bits` | `sum_i floor(log2 q_i)`, the **same** lower bound as `RnsBasis::total_bits`, so encoding limits agree between backends (not `floor(log2 Q_l)`) |
| `rescale_bits`, `rescale_divisor` | `bits(q_l)`, `q_l` (top prime) |
| `rescale` | nearest rounding, see below; result at level `l - 1` |
| `mod_switch_to(k)` | `c mod Q_k`; error `InvalidLevel` if `k == 0` or `k > l` |
| `mod_raise(target)` | only from level 1 into a chain whose level 1 is this context; lift `centered(c)` and reduce mod the target `Q` |
| `gadget_len`, `decompose`, `gadget_term` | see Gadget |

`mod_switch_to` and `mod_raise` match `rns_ntt` exactly: dropping channels is reduction modulo `Q_k` because `Q_k` divides `Q_l`.

## Rescale

The divisor is the top prime `q = q_l`. Two rules:

```text
floor:   r = floor(centered(c) / q)              mod Q_(l-1)
nearest: r = floor((centered(c) + (q - 1)/2) / q) mod Q_(l-1)
```

Primes are odd, so `c / q` is never exactly half an integer and nearest has no ties. Since `q` divides `Q_l`, both rules give the same result on the `[0, Q_l)` representative as on the centered one, so the implementation can work with unsigned `BoxedUint` directly: `r = (c + (q - 1)/2) div q`, then reduce mod `Q_(l-1)`. The scale update (`scale / q`) is identical under both rules.

**Which backend uses which.** `rns_ntt` uses **floor**: [`RnsPoly::rescale`](../../src/rings/backends/rns_ntt/poly.rs) computes `(c_i - (c_l mod q_i)) * q_l^-1 mod q_i`, subtracting the nonnegative remainder. The reference uses **nearest**. A floor-to-nearest change in `rns_ntt` is a separate follow-up: add `(q_l - 1)/2` to every residue before the division (the OpenFHE approach) and validate it on the numerical suite.

**Fixture R1.** Primes `[17, 97, 113]`, `Q_3 = 186337`, `Q_2 = 1649`, `q = 113`, `(q - 1)/2 = 56`.

| input | `c mod Q_3` | `c mod 113` | floor (rns_ntt) | nearest (reference) |
|---:|---:|---:|---:|---:|
| -1 | 186336 | 112 | (186336 - 112)/113 = 1648 -> **-1** | floor(55/113) = **0** |
| 56 | 56 | 56 | 0 -> **0** | floor(112/113) = **0** |
| 57 | 57 | 57 | 0 -> **0** | floor(113/113) = **1** |
| 226 | 226 | 0 | 2 -> **2** | floor(282/113) = **2** |

Results are centered modulo `Q_2 = 1649`. The existing test `rescale_is_exact_division_by_last_prime` uses exact multiples (`226`), where the rules agree, so it cannot tell them apart.

**Cross-backend rescale check.** For the same input, centered outputs satisfy `nearest - floor` in `{0, 1}` per coefficient, and the two agree exactly when the remainder `c mod q`, taken in `[0, q)`, is at most `(q - 1)/2`. Tests assert this relation exactly (compute both from the input), not a loose tolerance.

## Gadget

The two backends decompose differently, so **only the invariant is shared**:

```text
sum_k decompose(x)[k] * gadget_term(t, k) == x * t      (exactly, mod Q)
```

- Reference: base `2^d` digits of `c in [0, Q)`. `gadget_len = ceil(bits(Q) / d)`; digit `k` is `(c >> (d*k)) & (2^d - 1)`; `gadget_term(t, k) = t * 2^(d*k) mod Q`.
- `rns_ntt`: digits of each residue, terms ordered by (channel, digit), `gadget_len = sum_i ceil(bits(q_i) / d)`, terms are CRT basis elements.

`gadget_len` and the digits differ, so never compare `decompose` outputs or key material across backends. Check the invariant inside each backend, with `x = [5, -3, 40, 7, -60, 2, 0, 11]`, `t = [1, 0, -2, 3, 0, 1, -1, 4]` at `[17, 97, 113]` and `d = 4` (reference: `bits(186337) = 18`, so 5 terms; `rns_ntt`: 2 + 2 + 2 = 6 terms). Every digit lies in `[0, 16)`.

## Test vectors

All at `N = 8`, primes `[17, 97, 113]`, coefficients centered. Each vector runs on both backends and must match exactly.

- **M1 multiplication** (`x`, `t` from Gadget): `x * t = [44, -74, -93, 270, -168, 124, 89, -110]` at level 3 and 2 (no wrap); at level 1 (mod 17): `[-7, -6, -8, -2, 2, 5, 4, -8]`.
- **R2 rescale of M1** at level 3: floor `[0, -1, -1, 2, -2, 1, 0, -1]`, nearest `[0, -1, -1, 2, -1, 1, 1, -1]` (coefficients `-168` and `89` differ).
- **A1 automorphism** of `x`: `e = 5` gives `[5, -2, -40, 11, -60, -3, 0, -7]`; `e = 15` (conjugation, `2N - 1`) gives `[5, -11, 0, -2, 60, -7, -40, 3]`; `e = 1` and `e = 16` are the identity.
- **S1 mod switch** of M1 from level 3 to 1 equals the level-1 product above.
- **U1 mod raise**: `[8, -8, 3, 0, -1, 5, -7, 2]` at level 1 (all within `(-17/2, 17/2]`) raised to level 3 keeps the same centered coefficients.
- **R1 rescale**: the table above.

**Wide vector W1 (beyond u128).** Primes are the three largest `q < 2^50` with `q = 1 mod 16`: `[1125899906842273, 1125899906842177, 1125899906842033]`, `bits(Q) = 150`. Constant polynomials `a = floor(Q/3)`, `b = floor(Q/5)`; `a * b` has 297 bits before reduction. Expected residues of `a * b mod Q`: `[675539944105364, 450359962736871, 675539944105220]`. Build inputs from residues (not `from_coeffs`, which takes `i64`) and compare by residues: the reference reduces each coefficient mod `q_i`, `rns_ntt` exposes channels. Do not compare through `to_coeffs` (`i64` panic) or `to_centered_f64` (rounds above 53 bits). A test-only accessor returning per-prime residues is enough.

## CKKS checks

Deterministic ring checks above compare exactly. Scheme checks compare each backend against the **plaintext** result, not against each other, because sampling consumes randomness differently.

- Degrees `N = 8, 16, 32`; the same `CkksParams` and prime chain per degree.
- Core set: encrypt/decrypt, add, `mul` + relinearize + rescale, rotate, `sum_slots`, one Chebyshev evaluation.
- Pass criterion: `max |decrypted_slot - plaintext_slot|` below the tolerance already used by the `rns_ntt` test for that operation. The reference may use the same tolerance: nearest rounding only lowers rescale error.

## Open items

- Generic test scope: core set above, or all scheme tests (0022 question).
- `num-bigint` stays for basis reconstruction; whether `crypto-bigint` replaces it is decided in 0022.
- Research `di2v` measures whether nearest rounding helps `rns_ntt`; if `rns_ntt` switches, R1 and R2 compare with equality across backends.

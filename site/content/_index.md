+++
title = "Toy HEAAN-CKKS"
description = "Experimental Rust framework for CKKS homomorphic encryption: compute on encrypted real numbers, with a formally verified arithmetic core."

[extra]
tagline = "Experimental Rust framework for CKKS homomorphic encryption"
pipeline = "encode -> encrypt -> mul -> rescale -> decrypt"

works = [
  "Encoding and decoding of real and complex vectors into slots",
  "Secret, public, relinearization and rotation keys",
  "Encryption and decryption",
  "Addition, multiplication with relinearization, explicit rescale",
  "Modulus switching and level matching",
  "Slot rotation and conjugation",
  "Slot sums and Chebyshev approximation",
  "Bootstrapping (full-complex), tested up to N = 8192",
]

ckks = [
  "**Approximate by design.** A message is a vector of real or complex numbers, scaled by a large factor and rounded into a polynomial. Encryption adds a small error, and CKKS treats that error like floating-point rounding instead of fighting it.",
  "**SIMD slots.** One ciphertext of ring degree `N` holds `N/2` numbers. Addition and multiplication act on all slots at once; rotations move values between slots.",
  "**Levels and rescaling.** Each multiplication doubles the scale; rescaling divides it back by one prime of the modulus chain. When the chain runs out, bootstrapping refreshes the ciphertext.",
  "**Security from lattices.** A ciphertext is indistinguishable from random under the Ring Learning With Errors (RLWE) assumption, a lattice problem believed hard even for quantum computers.",
]

[extra.manifesto]
text = "Privacy is necessary for an open society in the electronic age."
author = "Eric Hughes"
source = "A Cypherpunk's Manifesto (1993)"
url = "https://www.activism.net/cypherpunk/manifesto.html"

[[extra.references]]
title = "Homomorphic Encryption for Arithmetic of Approximate Numbers"
note = "Cheon, Kim, Kim, Song (ASIACRYPT 2017): the original CKKS paper"
url = "https://eprint.iacr.org/2016/421"

[[extra.references]]
title = "Bootstrapping for Approximate Homomorphic Encryption"
note = "Cheon, Han, Kim, Kim, Song (EUROCRYPT 2018)"
url = "https://eprint.iacr.org/2018/153"

[[extra.references]]
title = "A Full RNS Variant of Approximate Homomorphic Encryption"
note = "Cheon, Han, Kim, Kim, Song (SAC 2018): the RNS form this library uses"
url = "https://eprint.iacr.org/2018/931"

[[extra.references]]
title = "FHE Textbook"
note = "A free, step-by-step introduction to FHE schemes, CKKS included"
url = "https://fhetextbook.github.io"

[[extra.references]]
title = "HEAAN"
note = "The authors' original C++ implementation (ASIACRYPT 2017 version)"
url = "https://github.com/kimandrik/HEAAN"

[[extra.references]]
title = "OpenFHE"
note = "Production C++ library; reference for this project's design"
url = "https://github.com/openfheorg/openfhe-development"

[[extra.references]]
title = "Lattigo"
note = "Go library for lattice-based multiparty HE, CKKS included"
url = "https://github.com/tuneinsight/lattigo"

[[extra.decisions]]
title = "Readability before optimization"
text = "Clear, explicit code first. Every step of the scheme has a runnable, narrated example that checks itself against plain f64 math."

[[extra.decisions]]
title = "One ring trait"
text = "The scheme sees polynomials only through the `PolyRing` trait: arithmetic, sampling, automorphisms, the modulus chain and gadget decomposition. Backends are pluggable."

[[extra.decisions]]
title = "RNS-NTT backend"
text = "Ring `Z_Q[X]/(X^N + 1)` over a chain of NTT-friendly primes. Polynomials stay in NTT form at rest (as in OpenFHE) and convert only where coefficients are needed."

[[extra.decisions]]
title = "Degree at compile time"
text = "The ring degree is a `const N` generic, so mismatched degrees are type errors, not runtime surprises."

[[extra.decisions]]
title = "Explicit levels"
text = "Each level's context is built once and shared. `rescale`, `mod_switch_to` and `match_level` are ciphertext methods, and nothing rescales on its own."

[[extra.decisions]]
title = "Division-free arithmetic"
text = "Shoup and Barrett modular multiplication for the hot paths, checked bit for bit against a plain `u128` reference."

[[extra.decisions]]
title = "Formal verification"
text = "Creusot proves the modular arithmetic contracts (`add_mod`, `sub_mod`, `mul_shoup`); Kani model-checks bit-level facts and CRT reconstruction."

[[extra.decisions]]
title = "Established references"
text = "Algorithms follow the CKKS paper, the FHE Textbook, OpenFHE and Lattigo. No external crypto library in the core math."
+++

Toy HEAAN-CKKS implements the whole CKKS scheme in plain Rust: encoding, keys, encryption, ciphertext arithmetic, rotations and **bootstrapping**, on top of a pluggable polynomial-ring backend. The core math uses no external crypto library, and its modular arithmetic is **formally verified**.

"Toy" means experimental status, not reduced functionality: the library goes all the way to bootstrapping. It is built to be read and learned from. The parameters used in the examples are below 128-bit security, and there is no security claim, so it is not production cryptography.

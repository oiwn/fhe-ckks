+++
title = "Live demo"
description = "Encrypted standard deviation of a day of sensor readings, computed step by step in your browser with CKKS compiled to WebAssembly."
template = "demo.html"
+++

<!-- Not rendered by demo.html; this text feeds the site search index. -->
Interactive CKKS demo in WebAssembly: encrypted standard deviation (std_dev) of
32 sensor readings. Steps: normalize, key generation (secret key, public key,
relinearization and rotation keys), encoding into slots, encryption, slot sum
with rotations, mean, centering, squaring, relinearization, rescale, variance,
Chebyshev polynomial square root, decryption. Shows ciphertexts, RNS primes,
levels, scale and error at every step.

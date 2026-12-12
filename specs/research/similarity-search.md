# Encrypted similarity search over 32x32 cards

Research input for the v0.2/v0.3 showcase demo. Source: operator discussion, 2026-12-11. Nothing here is decided until it moves to a track's `## Decisions`.

## Goal

A database of small **32x32 images** ("cards", generated in ComfyUI and other tools). Given a query card, find similar ones while the vectors stay protected by CKKS (`toy-heaan-ckks`).

**Core idea:** every option below reduces similarity to **inner products**. One inner product costs **one multiplicative level**, cheap enough for `N = 4096` at 128-bit security. Comparisons, `abs`, `max` or thresholds on the server are expensive.

## 1. Representation

The embedding is computed **on the client, in plaintext, before encryption**; its cost never touches the encrypted part. Both sides must use the exact same pipeline.

- **Raw pixels, grayscale** (1024 dims), mean-removed and L2-normalized: robust to brightness and contrast only. Simplest baseline; breaks under shifts, rotations, style changes.
- **Raw pixels, RGB** (3072 dims): same robustness; exceeds one ciphertext (2048 slots), needs projection or several ciphertexts.
- **2D DFT magnitude** (<= 1024 dims): cheap invariance to cyclic shifts.
- **Perceptual hash** (pHash: DCT, 64 bits, encoded as +-1): robust to mild edits and compression. Hamming distance = `(d - <a,b>) / 2`, still an inner product. Very cheap.
- **Learned embedding** (CLIP / DINOv2 on the upscaled image, 384-1024 dims): robust to style, color, re-generation, semantic similarity. Needs a model on the client.

**Optional reduction:** a seeded random projection (public seed, safe) or PCA (fit on the database, leaks some statistics) down to 128-256 dims; cuts compute and storage 4-8x.

## 2. Similarity metric

- **Cosine** (default): normalize both, then `<q, y>`. 1 level.
- **Euclidean L2^2:** `|q|^2 + |y|^2 - 2<q, y>`; same ranking as cosine on normalized vectors. 1 level.
- **Hamming** (binary hashes): +-1 encoding, then inner product. 1 level.
- **Weighted / Mahalanobis:** `<q, W y>`, with `W` folded into the database ahead of time. 1 level.
- **L1, max, min, server-side thresholds:** polynomial approximations, deep. **Avoid.**

## 3. Deployment modes

Who is encrypted, and who holds the key.

- **A. Lookup service:** encrypted query, plaintext server DB, user holds the key. Server computes `DB x Enc(q)` plus rotations. Protects the query; **leaks the DB through the scores** unless outputs are restricted (section 4).
- **B. Encrypted store, open query:** plaintext query, encrypted DB, DB owner holds the key. `Enc(DB) x q`, no rotation keys. Protects contents and scores; leaks every query.
- **C. Private vector DB (recommended):** both encrypted, DB owner = querier holds the key. `Enc(DB) x Enc(q)` plus rotations. Leaks only metadata: DB size, query timing, which records are fetched afterwards.
- **D. Mutual distrust:** split (threshold) keys, multi-party protocol. **Out of scope.**

**Why C:** the client owns the DB, so it may see all scores. It decrypts them and takes top-k in plaintext: no server comparisons, depth 1, `N = 4096`, real 128-bit parameters. **B** is the same pipeline without query encryption, a cheap comparison toggle.

## 4. What the client gets back

- **Modes B and C:** all cosine scores, encrypted; the client decrypts and computes the exact top-k.
- **Mode A with a secret DB:** raw scores leak it (a one-hot query returns one coordinate of every record). The server must restrict output:
  - sharpening `((s+1)/2)^(2^k)`;
  - a Chebyshev step function;
  - an aggregate count;
  - an encrypted match id `sum_i f(s_i) * id_i`;
  - re-randomizing with `Enc(0)` plus noise flooding.

  About 6 more levels, so `N = 16384`. Phase 2 at the earliest.

## 5. Packing and parameters (Mode C, d = 1024)

- **Slots:** `N = 4096` gives 2048 slots; the query is tiled twice (`q | q`).
- **DB layout:** blocks of 2048 records, stored as 1024 encrypted **diagonals** (Halevi-Shoup). Slot `i` of the result is `cos(q, y_i)`.
- **BSGS:** with baby = giant = 32, about 62 rotation keys. Per query, 31 baby-step rotations shared across blocks; per block, 1024 ct x ct multiplies plus 31 giant-step rotations.
- **Lazy relinearization:** sum the degree-2 products, relinearize once per block. **Needs a `mul` variant without relinearization** (library gap).
- **Storage:** about 64 KB per record at d = 1024 vs 4 KB as f32 (**about 16x**); about 16 KB per record at d = 256.
- **Precision:** CKKS error about 1e-6, far below typical gaps between ranked scores.

## 6. Test data and acceptance

1. **Data:** generate base objects in ComfyUI at normal resolution, downscale to 32x32. Per object, a group of variants: other seeds with the same prompt, shifts, color and lighting changes, noise, style changes. Add unrelated distractors. **Groups are the ground truth for "similar".**
2. **Plaintext first:** compare section 1 representations on recall@k and ROC/threshold. **Choose the representation before writing any FHE code.**
3. **Encrypted:** encrypted top-k must equal plaintext top-k. Report max score error (target < 1e-4), latency per query and per block, ciphertext and key sizes, and the server's view (ciphertext bytes and levels only).

## Open decisions

- **Representation:** raw pixels, pHash or a learned embedding; depends on how much variants differ.
- **Dimension:** 1024, or projected to 128-256.
- **Mode:** C only, or C with a B toggle.
- **Mode A with DB protection:** in scope at all? It forces `N = 16384`.
- **Storage backend:** Fjall (native LSM, `specs/demo.md` notes it cannot run in a browser), plain files, or in-memory. Server side only.

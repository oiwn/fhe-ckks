# Track: version02

## Goal

Release **v0.2**: a public face for the project (a basic, Google-indexable website), a **chosen formal-verification framework**, and the **research groundwork** for the encrypted similarity-search demo. Mostly decisions, little library code.

## State

- Crate is already `0.2.0` in `Cargo.toml`; no website yet.
- Research input for the demo: [similarity-search.md](../research/similarity-search.md).
- Framework pick `h4hx` done: Creusot + Kani.
- Done for 0.2.0: Rust `1.100` (`brix`); Kani harnesses (`yihu`); Creusot proofs of `add_mod`, `sub_mod`, `mul_shoup` in `verification/creusot/` (`rvni`); `crt_reconstruct` overflow fixed, one `mod_inverse` (`7oid`). `just verify` runs both tools; CI runs them on tag push.
- Left for 0.2.0: `bxyz` (landing website), then `6hjw` (release). 0.2.x: `h7kq`, `2idv`. `y3xk` dropped (stack decided directly).

## Decisions

- **Release 0.2.0 = verification setup** (toolchain, Kani, Creusot, the crt fix) **plus a basic landing website** (moved in 2026-12-12); demo research ships as **0.2.x patch releases** (operator, 2026-12-11).
- **Website:** Zola with Zola-compiled SCSS (no Tailwind), two pages (Home, Getting started), `site/` in this repo, GitHub Pages deployed by Actions on push to `main`; scanlines, CSS animations, tiny JS (operator, 2026-12-12). See [website.md](../research/website.md).
- **Two tracks:** v0.2 = website + verification pick + demo research; v0.3 = wasm + demo implementation ([version03.md](version03.md)).
- **Formal verification: Creusot + Kani** (`h4hx`, 2026-12-11); Creusot for functional contracts, Kani for bit-level arithmetic. See [formal-verification.md](../research/formal-verification.md).
- **Toolchain:** move to Rust `1.100`; verifiers run on their own pinned toolchains.
- **Open:** representation, dimension, mode and storage backend for the demo (`2idv`, after `h7kq`).

## Units

### 0.2.0: Landing website

Goal: one-page Zola site in `site/`, deployed to GitHub Pages by Actions. Task `bxyz` (`landing-website`).

### 0.2.0: release

Goal: CHANGELOG, README verification section and site link, operator tags. Task `6hjw` (`release-0-2-0`), after `bxyz`.

### 0.2.x: Card dataset and plaintext baseline

Goal: generated card set with variant groups; representation chosen on recall@k. Task `h7kq` (`card-dataset-baseline`).

### 0.2.x: Similarity demo research

Goal: every open decision in `similarity-search.md` answered; v0.3 implementation tasks split. Task `2idv` (`similarity-demo-research`), after `h7kq`.

## Acceptance

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo test --all-features`
- [ ] `specdev check`

## Learned

## Checkpoints

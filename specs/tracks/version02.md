# Track: version02

## Goal

Release **v0.2**: a public face for the project (a basic, Google-indexable website), a **chosen formal-verification framework**, and the **research groundwork** for the encrypted similarity-search demo. Mostly decisions, little library code.

## State

- Crate is already `0.2.0` in `Cargo.toml`; no website, no verification tooling.
- Research input for the demo: [similarity-search.md](../research/similarity-search.md).
- Framework pick `h4hx` done: Creusot + Kani.
- Done for 0.2.0: Rust `1.100` (`brix`); Kani harnesses (`yihu`); Creusot proofs of `add_mod`, `sub_mod`, `mul_shoup` in `verification/creusot/` (`rvni`). `just verify` runs both; CI runs them on tag push.
- Draft tasks, label `version02`: 0.2.0 `brix`, `yihu`, `rvni`, `7oid`, `6hjw`; 0.2.x `y3xk`, `bxyz`, `h7kq`, `2idv`.

## Decisions

- **Release 0.2.0 = verification setup** (toolchain, Kani, Creusot, the crt fix); website and demo research ship as **0.2.x patch releases** (operator, 2026-12-11).
- **Two tracks:** v0.2 = website + verification pick + demo research; v0.3 = wasm + demo implementation ([version03.md](version03.md)).
- **Formal verification: Creusot + Kani** (`h4hx`, 2026-12-11); Creusot for functional contracts, Kani for bit-level arithmetic. See [formal-verification.md](../research/formal-verification.md).
- **Toolchain:** move to Rust `1.100`; verifiers run on their own pinned toolchains.
- **Open:** site stack and hosting (`y3xk`).
- **Open:** representation, dimension, mode and storage backend for the demo (`2idv`, after `h7kq`).

## Units

### 0.2.0: crt_reconstruct fix

Goal: the overflow Kani finds is fixed and proven. Task `7oid` (`crt-overflow-fix`), after `yihu`.

### 0.2.0: release

Goal: CHANGELOG, README verification section, operator tags. Task `6hjw` (`release-0-2-0`), after `yihu`, `rvni`, `7oid`.

### 0.2.x: Website stack pick

Goal: choose generator, hosting and repo location for the site. Task `y3xk` (`website-stack-pick`).

- [ ] Draft reviewed and approved
- [ ] `specs/research/website.md` written, stack decided

### 0.2.x: Landing website

Goal: landing page live and submitted to Google. Task `bxyz` (`landing-website`), after `y3xk`.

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

# Track: version02

## Goal

Finish **v0.2** with the library **running in the browser**: prove it builds and runs on wasm, ship a runnable wasm example, and host it on a **separate page of the website**. Released as **0.2.x** patches.

## State

- **0.2.0 released:** landing website (`bxyz`), verification setup with Creusot + Kani (`h4hx`, `yihu`, `rvni`, `7oid`, `brix`), release (`6hjw`). Live at `oiwn.github.io/fhe-ckks`.
- **Wasm not started.** Task `5jjo` is a draft (label `version02`). `rustfft` is already gone (`2wbv`), so one listed blocker is resolved.
- Site: Zola in `site/`, two pages (`_index.md`, `getting-started.md`), deployed by Actions on push to `main`.

## Decisions

- **Release 0.2.0 = verification setup + basic landing website** (operator, 2026-12-11, 2026-12-12).
- **Website:** Zola with Zola-compiled SCSS (no Tailwind), `site/` in this repo, GitHub Pages via Actions; see [website.md](../research/website.md).
- **Formal verification: Creusot + Kani** (`h4hx`); see [formal-verification.md](../research/formal-verification.md).
- **Wasm moves into v0.2** (operator, 2026-12-15): feasibility, an example, and a website page that runs it. The **card dataset (`h7kq`) and similarity research (`2idv`) move to v0.3**, since they depend on wasm.
- **Open:** UI approach for the wasm page (plain wasm-bindgen + JS vs Leptos), decided in `5jjo`.

## Units

### 0.2.x: Wasm feasibility

Goal: the library builds for `wasm32-unknown-unknown`, with measured timings at `N = 4096` and a go/no-go in `specs/research/wasm.md`. Task `5jjo` (`wasm-feasibility`).

### 0.2.x: Wasm example

Goal: a runnable example showing the CKKS flow (keygen, encode, encrypt, an op, decrypt) compiled to wasm, with build instructions. After `5jjo`; task to be created when it starts.

### 0.2.x: Wasm demo page

Goal: a separate site page that loads the wasm example and runs it in the browser, built and deployed by the site workflow. After the example; task to be created when it starts.

## Acceptance

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo test --all-features`
- [ ] `cargo build --target wasm32-unknown-unknown`
- [ ] `specdev check`

## Learned

## Checkpoints

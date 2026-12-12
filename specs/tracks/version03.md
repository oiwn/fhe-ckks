# Track: version03

## Goal

Release **v0.3**: the headline demo. An **encrypted similarity search over cards** in the library, and an **interactive browser (wasm) walkthrough** on the website: pick a card, see it encoded and encrypted, watch the search over a demo database, get matching cards back.

## State

- Nothing started; depends on the v0.2 research ([version02.md](version02.md)).
- Draft tasks in the store, label `version03`: `5jjo`, `abad`, `hd7y`. `abad` and `hd7y` are placeholders to split later.
- Prior browser-demo design: [demo.md](../demo.md) (Leptos CSR + trunk, std-dev story at `N = 8192`).

## Decisions

- **Mode C first** (private vector DB, client holds the key), per [similarity-search.md](../research/similarity-search.md); final call in `2idv`.
- **Fjall runs server side only**; it cannot run in a browser, so the web demo keeps its demo DB in memory.
- **Open:** UI framework confirmation (Leptos vs alternatives) in `5jjo`.
- **Open:** Mode A (DB protection, `N = 16384`) in or out.

## Units

### Wasm feasibility

Goal: the library builds for `wasm32-unknown-unknown` with measured timings at `N = 4096`. Task `5jjo` (`wasm-feasibility`); supersedes legacy draft 0015.

### Encrypted similarity search

Goal: Mode C pipeline as a narrated example plus test (encrypted top-k == plaintext top-k). Task `abad` (`encrypted-similarity-search`), after `2idv`.

### Web card demo

Goal: the interactive walkthrough embedded in the site. Task `hd7y` (`web-card-demo`), after `5jjo`, `abad`, `bxyz`.

## Acceptance

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo test --all-features`
- [ ] `specdev check`

## Learned

## Checkpoints

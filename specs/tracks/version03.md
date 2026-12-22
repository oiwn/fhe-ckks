# Track: version03

## Goal

Release **v0.3**: the headline demo. An **encrypted similarity search over cards** in the library, and an **interactive browser (wasm) walkthrough** on the website: pick a card, see it encoded and encrypted, watch the search over a demo database, get matching cards back.

## State

- Nothing started; depends on wasm landing in v0.2 ([version02.md](version02.md)).
- Draft tasks in the store, label `version03`: `h7kq`, `2idv`, `abad`, `hd7y`. `abad` and `hd7y` are placeholders to split later.
- Prior browser-demo design: [demo.md](../demo.md) (Leptos CSR + trunk, std-dev story at `N = 8192`).

## Decisions

- **Mode C first** (private vector DB, client holds the key), per [similarity-search.md](../research/similarity-search.md); final call in `2idv`.
- **Fjall runs server side only**; it cannot run in a browser, so the web demo keeps its demo DB in memory.
- **Card dataset and similarity research moved here from v0.2** (operator, 2026-12-15): they depend on wasm.
- **UI framework** follows the choice made in `5jjo` (v0.2).
- **Open:** Mode A (DB protection, `N = 16384`) in or out.

## Units

### Card dataset and plaintext baseline

Goal: generated card set with variant groups; representation chosen on recall@k. Task `h7kq` (`card-dataset-baseline`).

### Similarity demo research

Goal: every open decision in `similarity-search.md` answered; implementation tasks split. Task `2idv` (`similarity-demo-research`), after `h7kq`.

### Encrypted similarity search

Goal: Mode C pipeline as a narrated example plus test (encrypted top-k == plaintext top-k). Task `abad` (`encrypted-similarity-search`), after `2idv`.

### Web card demo

Goal: the interactive walkthrough embedded in the site. Task `hd7y` (`web-card-demo`), after `abad` and the v0.2 wasm demo page.

## Acceptance

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo test --all-features`
- [ ] `specdev check`

## Learned

## Checkpoints

# fhe-ckks-web

wasm-bindgen bindings for the in-browser demo, plus its scripts in `www/`
(plain JavaScript ES modules, no build step).

- `src/std_dev.rs`: `StdDevDemo`, the encrypted std-dev of a random day at
  `N = 64`, one stage per `step()`. Shares the client contract with
  `examples/sensor_std_dev`.
- `src/lib.rs`: `Ckks`, a fixed `N = 4096` context for the timing page.
- `www/demo.js`, `www/demo-worker.js`: the demo page logic. The page shell
  is the Zola page `site/content/demo.md` with `site/templates/demo.html`.
- `www/timings.js`, `www/timings-worker.js`: scripts of the timing page
  (Zola page `site/content/timings.md`, served at `/demo/timings/`).

```bash
just web-serve        # build into site/static/demo, then zola serve
just web-build        # build only
```

Open http://127.0.0.1:1024/demo/ (timings at `/demo/timings/`). Needs
`wasm-bindgen-cli` at the version pinned in `Cargo.toml`
(`cargo install wasm-bindgen-cli --version 0.2.130`).

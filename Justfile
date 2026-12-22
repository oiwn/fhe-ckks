set shell := ["bash", "-cu"]

# Determine clipboard command
clipboard-cmd := if os() == "macos" {
    "pbcopy"
} else if os() == "linux" {
    "xclip -selection clipboard"
} else {
    "cat"
}

clippy:
    cargo clippy --all-targets -- -D warnings

copy-check:
    cargo check 2>&1 | {{clipboard-cmd}}

copy-test:
    cargo test 2>&1 | {{clipboard-cmd}}

lines:
    tokei

# Functions with Creusot contracts, as `cargo creusot` patterns.
creusot-targets := "'modular/add_mod' 'modular/sub_mod' 'modular/mul_shoup' 'modular/proofs/*'"

# Kani proof harnesses (`#[cfg(kani)]` modules)
verify-kani:
    cargo kani --output-format terse

# Creusot proofs, run from the standalone verify crate
# (`--replay` checks the committed proof certificates only; CI uses
# prove mode, which falls back to other provers if a replay fails)
verify-creusot *flags:
    cd verification/creusot && cargo creusot {{flags}} {{creusot-targets}}

# All formal verification: Kani, then Creusot
verify: verify-kani verify-creusot

# Project website (Zola, compiles site/sass itself) with live reload:
# `just site-serve` (port 1024) or `just site-serve 8080`
site-serve port="1024":
    cd site && zola serve --port {{port}}

# Wasm demo assets into site/static/demo (gitignored). The page itself is
# site/content/demo.md (/demo/); its scripts and the timing page
# (/demo/timings/) come from web/www. Needs wasm-bindgen-cli matching
# Cargo.lock; the scripts are plain JS.
web-build:
    cargo build -p fhe-ckks-web --target wasm32-unknown-unknown --release
    wasm-bindgen --target web --out-dir site/static/demo/pkg \
        target/wasm32-unknown-unknown/release/fhe_ckks_web.wasm
    mkdir -p site/static/demo
    cp -R web/www/. site/static/demo/
    just _web-assets-json

# Writes site/static/demo/assets.json: raw and gzip sizes of what the demo
# page downloads, shown in its "What your browser downloaded" panel.
_web-assets-json:
    #!/usr/bin/env bash
    set -euo pipefail
    cd site/static/demo
    entry() { printf '{"name":"%s","what":"%s","bytes":%d,"gzip":%d}' \
        "$1" "$2" "$(wc -c < "$3")" "$(gzip -9c "$3" | wc -c)"; }
    {
        echo "["
        entry fhe_ckks_web_bg.wasm "CKKS library + demo, compiled Rust" pkg/fhe_ckks_web_bg.wasm; echo ","
        entry fhe_ckks_web.js "wasm-bindgen glue" pkg/fhe_ckks_web.js; echo ","
        entry demo.js "page script" demo.js; echo ","
        entry demo-worker.js "worker script" demo-worker.js
        echo "]"
    } > assets.json

# Build the wasm demo, then serve the site with it:
# http://127.0.0.1:1024/demo/
web-serve port="1024": web-build
    just site-serve {{port}}

# Build the website into site/public (what the Pages workflow deploys)
site-build:
    cd site && zola build

# Check the website's internal links
site-check:
    cd site && zola check --skip-external-links

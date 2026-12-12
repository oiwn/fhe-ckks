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
# `just site-serve` (port 1111) or `just site-serve 8080`
site-serve port="1111":
    cd site && zola serve --port {{port}}

# Build the website into site/public (what the Pages workflow deploys)
site-build:
    cd site && zola build

# Check the website's internal links
site-check:
    cd site && zola check --skip-external-links

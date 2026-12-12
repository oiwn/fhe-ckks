# Project website

Decided with the operator on 2026-12-12 (task `bxyz`; the stack comparison `y3xk` was dropped). The first site ships with release 0.2.0 and stays small.

## Decisions

- **Generator:** Zola (0.23.6 locally and in CI), in `site/` in this repository.
- **Styling:** SCSS compiled by Zola itself (`compile_sass = true`); no Tailwind, no node. The layering follows the operator's `imscraping-ninja` site:
  - `_palette.scss`: color tokens and effect knobs, the only place with raw colors;
  - `_utilities.scss`: a few Tailwind-style helper classes;
  - `_effects.scss`: scanlines, sweep, grid drift, glow, typewriter;
  - `main.scss`: layout.
- **Look:** dark neon "lab" theme, CRT scanlines, CSS keyframe animations; a tiny vanilla JS file for fade-in on scroll and the hero's "ciphertext" hex stream. Everything stops under `prefers-reduced-motion`.
- **Pages:** Home (what it is, what works, key decisions) and Getting started (quick start, examples, verification).
- **Hosting:** GitHub Pages at `https://oiwn.github.io/toy-heaan-ckks/`, deployed by `.github/workflows/site.yml` on push to `main` touching `site/**` (or by hand). The operator sets Settings > Pages > Source to GitHub Actions once.
- **SEO basics:** title, description, canonical, OG/Twitter tags, Zola sitemap, `robots.txt`. An OG image is left for later.
- **Content source:** `README.md` and `specs/overview.md`. The Getting started snippet was compiled and run against the crate (prints `[1.5, 0.5, 3.25]`).

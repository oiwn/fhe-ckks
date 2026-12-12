// Generates site/static/img/voronoi.svg: a seamless Voronoi tile with a
// soft glow, used as a backdrop layer (see site/sass/_figure.scss).
//
//   node site/tools/voronoi.mjs [seed]
//
// The output is committed; rerun only to change the pattern. Colors
// follow site/sass/_palette.scss ($accent, $accent-2); the layer's
// strength is set in CSS ($voronoi-alpha), not here.
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const TILE = 640; // tile size in px (also its CSS background-size)
const GRID = 6; // sites on a jittered GRID x GRID lattice
const JITTER = 0.8; // 0 = square grid, 1 = cell-wide jitter
const ACCENT = "#34e7ff"; // $accent
const ACCENT_2 = "#b67cff"; // $accent-2
const NODE_SHARE = 0.25; // share of sites drawn as a glowing node

// Small seeded PRNG (mulberry32), so a seed always gives the same tile.
const seed = Number(process.argv[2] ?? 1337);
let state = seed >>> 0;
const random = () => {
  state = (state + 0x6d2b79f5) >>> 0;
  let t = state;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};

// Sites on a jittered lattice: even cell sizes, no clumps.
const step = TILE / GRID;
const sites = [];
for (let row = 0; row < GRID; row++) {
  for (let col = 0; col < GRID; col++) {
    sites.push([
      (col + 0.5 + (random() - 0.5) * JITTER) * step,
      (row + 0.5 + (random() - 0.5) * JITTER) * step,
    ]);
  }
}

// The tile repeats, so every site also exists in the 8 neighbor tiles.
const periodic = [];
for (const dx of [-TILE, 0, TILE]) {
  for (const dy of [-TILE, 0, TILE]) {
    for (const [x, y] of sites) periodic.push([x + dx, y + dy]);
  }
}

// Keep the part of `poly` closer to `site` than to `other`
// (Sutherland-Hodgman clip against their perpendicular bisector).
function clip(poly, site, other) {
  const nx = other[0] - site[0];
  const ny = other[1] - site[1];
  const mid = ((other[0] + site[0]) * nx + (other[1] + site[1]) * ny) / 2;
  const inside = ([x, y]) => x * nx + y * ny <= mid;
  const out = [];
  for (let i = 0; i < poly.length; i++) {
    const a = poly[i];
    const b = poly[(i + 1) % poly.length];
    const aIn = inside(a);
    const bIn = inside(b);
    if (aIn) out.push(a);
    if (aIn !== bIn) {
      const da = a[0] * nx + a[1] * ny - mid;
      const db = b[0] * nx + b[1] * ny - mid;
      const t = da / (da - db);
      out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
    }
  }
  return out;
}

// Voronoi cell of each site of the base tile.
const reach = step * 3; // neighbors farther than this never shape a cell
const cells = sites.map((site) => {
  let poly = [
    [site[0] - reach, site[1] - reach],
    [site[0] + reach, site[1] - reach],
    [site[0] + reach, site[1] + reach],
    [site[0] - reach, site[1] + reach],
  ];
  for (const other of periodic) {
    if (other === site) continue;
    if (other[0] === site[0] && other[1] === site[1]) continue;
    if (Math.hypot(other[0] - site[0], other[1] - site[1]) > reach) continue;
    poly = clip(poly, site, other);
  }
  return poly;
});

const fmt = (n) => Math.round(n * 10) / 10;
const paths = cells
  .map((poly) => `M${poly.map(([x, y]) => `${fmt(x)} ${fmt(y)}`).join("L")}Z`)
  .join("");
const nodes = sites
  .filter(() => random() < NODE_SHARE)
  .map(([x, y]) => `<circle cx="${fmt(x)}" cy="${fmt(y)}" r="1.6"/>`)
  .join("");

// Cells and nodes drawn in all 9 tile positions, so lines and glow cross
// the tile edge seamlessly; the viewBox crops to the base tile.
const offsets = [-TILE, 0, TILE].flatMap((dx) =>
  [-TILE, 0, TILE].map((dy) => `<use href="#v" x="${dx}" y="${dy}"/>`),
);
const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${TILE} ${TILE}" width="${TILE}" height="${TILE}">
<defs>
<filter id="glow" x="-10%" y="-10%" width="120%" height="120%">
<feGaussianBlur stdDeviation="2.5" result="blur"/>
<feMerge><feMergeNode in="blur"/><feMergeNode in="SourceGraphic"/></feMerge>
</filter>
<g id="v">
<path d="${paths}" fill="none" stroke="${ACCENT}" stroke-width="0.8" stroke-opacity="0.7"/>
<g fill="${ACCENT_2}">${nodes}</g>
</g>
</defs>
<g filter="url(#glow)">${offsets.join("")}</g>
</svg>
`;

const out = join(dirname(fileURLToPath(import.meta.url)), "../static/img/voronoi.svg");
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, svg);
console.log(`wrote ${out}: ${sites.length} cells, seed ${seed}, ${svg.length} bytes`);

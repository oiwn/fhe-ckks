// Std-dev demo page: drives the worker and renders one card per CKKS stage.
// Plain ES module, no framework, no build step. Stage data comes from
// `StdDevDemo::step` (web/src/std_dev.rs); the explanations live here.

// ---- What each stage means, keyed by snapshot id ----
const STAGES = {
  readings: {
    title: "One day of sensor readings",
    who: "client",
    text: `A sensor logged one day of temperatures, one reading every 45 minutes.
      The owner wants the day's standard deviation computed by a server that must
      never see the readings. These are the only plaintext inputs.`,
  },
  normalize: {
    title: "Normalize with the contract",
    who: "client",
    text: `Before encrypting, readings are mapped to [0, 1] with
      <code>x_n = (x - lo) / W</code>. The client also promises the std lies in
      [1, 8] degC; the square root is later approximated only on that range,
      which keeps the polynomial short.`,
  },
  keys: {
    title: "Generate keys",
    who: "client",
    text: `The secret key <code>s</code> is a small polynomial with coefficients
      in <code class="set">{-1, 0, 1}</code>. It never leaves the browser. The public key encrypts, the
      relinearization key shrinks products back, and rotation keys shift slots.
      The server gets those three kinds, never <code>s</code>.`,
  },
  encode: {
    title: "Encode 32 numbers into one polynomial",
    who: "client",
    text: `CKKS packs 32 real numbers (slots) into one polynomial with 64
      coefficients, through the canonical embedding (an FFT-like transform).
      Each coefficient is multiplied by the scale <code>2^61</code> and rounded,
      so about 61 bits of precision survive.`,
  },
  encrypt: {
    title: "Encrypt",
    who: "client",
    text: `The polynomial <code>m</code> becomes a pair <code>(c0, c1)</code>
      with fresh randomness and small noise. The coefficients look uniformly
      random; only <code>c0 + c1*s</code> gives back <code>m</code> plus a tiny
      error. From here on the server sees only ciphertexts like this.`,
  },
  sum: {
    title: "Sum all readings with rotations",
    who: "server",
    text: `To add the slots without decrypting, the server rotates the
      ciphertext and adds it to itself. After rotating by 1, 2, 4, 8 and 16,
      every slot holds the sum of all 32 readings: 5 rotations instead of 31
      additions. Rotations spend no levels.`,
  },
  mean: {
    title: "Mean: multiply by 1/32",
    who: "server",
    text: `Multiplying by the encoded constant 1/32 puts the result at scale
      <code>2^122</code>. A rescale divides by the last prime and drops it:
      one level spent, scale back near <code>2^61</code>.`,
  },
  center: {
    title: "Center: subtract the mean",
    who: "server",
    text: `Both ciphertexts must carry the same primes, so the fresh input first
      drops one prime (a mod switch, with no division) to match the mean's
      level. Then every slot holds <code>x_n - mean</code>. After the last
      step every slot held the same number, the mean; the input still holds a
      different reading in each slot, so the differences differ slot by slot:
      some readings are below the mean (negative), some above. Values are in
      normalized units: <code>-0.025</code> times <code>W = 100</code> means
      2.5 degC below the mean.`,
  },
  square: {
    title: "Square the deviations",
    who: "server",
    text: `One ciphertext-by-ciphertext multiplication. The raw product
      decrypts with <code>s^2</code>; the relinearization key switches it back
      to a normal pair under <code>s</code>. A rescale brings the scale from
      <code>2^122</code> back to <code>2^61</code>.`,
  },
  variance: {
    title: "Variance: sum the squares, divide by 32",
    who: "server",
    text: `The same rotation tree sums the squares, then a multiplication by
      1/32 and a rescale. Every slot now holds the variance of the normalized
      readings. Rotation keys for this lower level are made on first use.`,
  },
  sqrt: {
    title: "Square root as a polynomial",
    who: "server",
    text: `CKKS can only add and multiply, so the square root becomes a
      degree-7 polynomial, fitted in the Chebyshev basis on the interval the
      contract promised and evaluated on the ciphertext with 4 levels. The
      chart compares <code>sqrt(x)</code> with the polynomial on that interval.`,
  },
  result: {
    title: "Decrypt and restore degC",
    who: "client",
    text: `The client decrypts with <code>s</code> and multiplies by
      <code>W = hi - lo = 100 degC</code>, the contract width from the
      normalize step. Normalizing divided every reading by <code>W</code>
      (and shifted by <code>lo</code>, which a spread ignores), so the
      normalized std times <code>W</code> is the std in degC. Two primes are
      left on purpose: the result is scaled by <code>2^61</code>, and a single
      61-bit prime would leave no room for the value and its noise, so the
      chain was sized to end exactly here. Most of the remaining error comes from the polynomial
      approximation of the square root, not from encryption noise: compare the
      variance error.`,
  },
};

// ---- Number and vector formatting ----
const HEAD = 4;
const TAIL = 2;

function fmt(v) {
  const a = Math.abs(v);
  if (v === 0) return "0";
  if (a >= 1e5 || a < 1e-3) return v.toExponential(2);
  return String(Number(v.toPrecision(4)));
}

/** A vector printed as head .... tail; a click toggles the full list. */
function vectorEl(values, className = "") {
  const el = document.createElement("code");
  el.className = `vec ${className}`;
  const all = `[${Array.from(values, fmt).join(", ")}]`;
  const short =
    values.length > HEAD + TAIL + 1
      ? `[${Array.from(values.slice(0, HEAD), fmt).join(", ")}, .... ` +
        `${Array.from(values.slice(-TAIL), fmt).join(", ")}]`
      : all;
  el.textContent = short;
  if (short !== all) {
    el.classList.add("vec--toggle");
    el.title = `${values.length} values; click to expand`;
    el.onclick = () => {
      el.textContent = el.textContent === short ? all : short;
    };
  }
  return el;
}

// ---- Small SVG line chart ----
const SVG = "http://www.w3.org/2000/svg";

function lineChart(xs, series, { unit = "", xTicks = [] } = {}) {
  const w = 640;
  const h = 170;
  const pad = unit ? 64 : 30;
  const ys = series.flatMap((s) => s.values);
  const [x0, x1] = [Math.min(...xs), Math.max(...xs)];
  const [y0, y1] = [Math.min(...ys), Math.max(...ys)];
  const px = (x) => pad + ((x - x0) / (x1 - x0 || 1)) * (w - 2 * pad);
  const py = (y) => h - pad - ((y - y0) / (y1 - y0 || 1)) * (h - 2 * pad);
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", `0 0 ${w} ${h}`);
  svg.setAttribute("class", "chart");
  const add = (tag, attrs, text) => {
    const node = document.createElementNS(SVG, tag);
    for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
    if (text) node.textContent = text;
    svg.appendChild(node);
  };
  add("line", { x1: pad, y1: h - pad, x2: w - pad, y2: h - pad, class: "chart__axis" });
  const suffix = unit ? ` ${unit}` : "";
  add("text", { x: 2, y: py(y1) + 4, class: "chart__label" }, `max ${fmt(y1)}${suffix}`);
  add("text", { x: 2, y: py(y0) + 4, class: "chart__label" }, `min ${fmt(y0)}${suffix}`);
  for (const [x, label] of xTicks) {
    add("text", { x: px(x), y: h - pad + 16, class: "chart__label", "text-anchor": "middle" }, label);
  }
  for (const s of series) {
    const points = s.values.map((y, i) => `${px(xs[i])},${py(y)}`).join(" ");
    add("polyline", { points, class: `chart__line ${s.className}` });
  }
  series.forEach((s, i) => {
    add("text", { x: w - pad - 150, y: 14 + 14 * i, class: `chart__legend ${s.className}` }, s.label);
  });
  return svg;
}

// ---- Cards ----
const cards = document.getElementById("demo-cards");
const status = document.getElementById("demo-status");
const buttons = {
  fresh: document.getElementById("demo-new"),
  next: document.getElementById("demo-next"),
  all: document.getElementById("demo-all"),
};

function el(tag, className, text) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function labelled(label, child) {
  const row = el("div", "stage__row");
  row.append(el("span", "stage__label", label), child);
  return row;
}

function renderStage(snap, ms, index, total) {
  const meta = STAGES[snap.id];
  const card = el("article", "card stage");
  const head = el("header", "stage__head");
  head.append(
    el("span", `stage__who stage__who--${meta.who}`, meta.who),
    el("span", "stage__step", `step ${index}/${total}`),
    el("h3", "", meta.title),
  );
  const badges = el("div", "stage__badges");
  if (snap.level !== undefined) {
    badges.append(el("span", "badge", `${snap.level} primes`));
    badges.append(el("span", "badge", `scale 2^${snap.log2_scale.toFixed(1)}`));
  }
  badges.append(el("span", "badge badge--time", `${ms.toFixed(1)} ms`));
  head.append(badges);
  card.append(head);

  const text = el("p", "stage__text");
  text.innerHTML = meta.text; // static strings above, not data
  card.append(text);

  if (snap.facts.length) {
    const dl = el("dl", "stage__facts");
    for (const f of snap.facts) dl.append(el("dt", "", f.label), el("dd", "", f.value));
    card.append(dl);
  }

  const vectors = snap.vectors.filter((v) => !v.label.startsWith("chart"));
  if (snap.id === "readings") {
    const xs = snap.vectors[0].values.map((_, i) => (i * 24) / 32);
    card.append(lineChart(xs, [{ label: "degC over 24 h", values: snap.vectors[0].values, className: "chart__line--a" }], {
      unit: "degC",
      xTicks: [0, 6, 12, 18].map((t) => [t, `${t}h`]),
    }));
  }
  if (snap.id === "sqrt") {
    const get = (label) => snap.vectors.find((v) => v.label === label).values;
    card.append(lineChart(get("chart x"), [
      { label: "sqrt(x)", values: get("chart sqrt(x)"), className: "chart__line--a" },
      { label: "degree-7 polynomial", values: get("chart polynomial"), className: "chart__line--b" },
    ]));
  }
  for (const v of vectors) card.append(labelled(v.label, vectorEl(v.values)));

  if (snap.c0) {
    const box = el("div", "stage__box stage__box--server");
    box.append(el("h4", "", "server sees (ciphertext coefficients mod Q)"));
    box.append(labelled("c0", vectorEl(snap.c0, "vec--cipher")));
    box.append(labelled("c1", vectorEl(snap.c1, "vec--cipher")));
    card.append(box);
  }
  if (snap.decrypted) {
    const box = el("div", "stage__box stage__box--debug");
    box.append(el("h4", "", "debug: decrypted with s (the server cannot do this)"));
    box.append(labelled("decrypted", vectorEl(snap.decrypted)));
    box.append(labelled("plain f64", vectorEl(snap.expected)));
    const good = snap.max_error < 1e-3;
    box.append(labelled("max error", el("code", `vec ${good ? "is-good" : "is-warn"}`, snap.max_error.toExponential(2))));
    card.append(box);
  }
  cards.append(card);
  if (index > 1) card.scrollIntoView({ behavior: "smooth", block: "start" });
}

// ---- Asset statistics (assets.json is written by `just web-build`) ----
const assetsEl = document.getElementById("demo-assets");

function size(bytes) {
  return bytes >= 1024 * 1024
    ? `${(bytes / 1024 / 1024).toFixed(1)} MiB`
    : `${(bytes / 1024).toFixed(1)} KiB`;
}

async function showAssets() {
  if (!assetsEl) return;
  try {
    const res = await fetch(new URL("./assets.json", import.meta.url));
    const list = await res.json();
    const table = el("table", "demo__assets-table");
    const head = el("tr");
    for (const h of ["file", "what", "size", "gzip"]) head.append(el("th", "", h));
    table.append(head);
    let raw = 0;
    let gz = 0;
    for (const a of list) {
      raw += a.bytes;
      gz += a.gzip;
      const row = el("tr");
      row.append(el("td", "", a.name), el("td", "", a.what), el("td", "", size(a.bytes)), el("td", "", size(a.gzip)));
      table.append(row);
    }
    const sum = el("tr", "demo__assets-total");
    sum.append(el("td", "", "total"), el("td", "", ""), el("td", "", size(raw)), el("td", "", size(gz)));
    table.append(sum);
    assetsEl.append(table);
  } catch {
    assetsEl.append(el("p", "", "asset sizes unavailable"));
  }
  assetsEl.append(el("p", "demo__assets-mem", "wasm memory: measured after the first step"));
}

function showMemory(bytes) {
  const node = assetsEl?.querySelector(".demo__assets-mem");
  if (node && bytes) node.textContent = `wasm memory in the worker now: ${size(bytes)}`;
}

showAssets();

// ---- Worker plumbing ----
const worker = new Worker(new URL("./demo-worker.js", import.meta.url), { type: "module" });
let total = 0;
let index = 0;
let runAll = false;
let busy = false;

function setBusy(value) {
  busy = value;
  buttons.fresh.disabled = value;
  buttons.next.disabled = value || index >= total;
  buttons.all.disabled = value || index >= total;
}

function step() {
  setBusy(true);
  status.textContent = `running step ${index + 1} of ${total}...`;
  worker.postMessage({ type: "step" });
}

worker.onmessage = ({ data }) => {
  if (data.type === "ready") {
    total = data.stages;
    index = 0;
    cards.replaceChildren();
    step(); // show the readings right away
  } else if (data.type === "stage") {
    index += 1;
    renderStage(data.snap, data.ms, index, total);
    showMemory(data.memory);
    setBusy(false);
    status.textContent = data.snap.done
      ? "done: the standard deviation was computed on encrypted data"
      : `step ${index} of ${total} done`;
    if (data.snap.done) runAll = false;
    if (runAll) setTimeout(step, 350);
  } else if (data.type === "error") {
    runAll = false;
    setBusy(false);
    status.textContent = `error: ${data.message}`;
  }
};
worker.onerror = (e) => {
  setBusy(false);
  status.textContent = `worker error: ${e.message}`;
};

buttons.fresh.onclick = () => {
  runAll = false;
  setBusy(true);
  status.textContent = "loading wasm and generating a random day...";
  worker.postMessage({ type: "new" });
};
buttons.next.onclick = () => !busy && step();
buttons.all.onclick = () => {
  runAll = true;
  if (!busy) step();
};

buttons.fresh.click();

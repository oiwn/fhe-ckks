// Timing page script: starts the worker on Run and fills the results list.
// Plain ES module, no build step. The worker URL is built from this module's
// own URL, so it works with or without a trailing slash on the page.
const button = document.getElementById("timings-run");
const statusLine = document.getElementById("timings-status");
const rows = document.getElementById("timings-rows");

function addRow(name, value, className = "") {
  const tr = document.createElement("tr");
  const td1 = document.createElement("td");
  const td2 = document.createElement("td");
  td1.textContent = name;
  td2.textContent = value;
  if (className) td2.className = className;
  tr.append(td1, td2);
  rows.appendChild(tr);
}

// ---- Correctness cards: input, expected (plain f64), decrypted, error ----
const checks = document.getElementById("timings-checks");

function fmt(v) {
  if (v === 0) return "0";
  const a = Math.abs(v);
  if (a >= 1e5 || a < 1e-3) return v.toExponential(2);
  return String(Number(v.toPrecision(5)));
}

/** head .... tail of a 2048-slot vector; a click shows the first 64 values. */
function vec(values) {
  const code = document.createElement("code");
  code.className = "vec vec--toggle";
  const short = `[${values.slice(0, 4).map(fmt).join(", ")}, .... ` +
    `${values.slice(-2).map(fmt).join(", ")}]  (${values.length} slots)`;
  const longer = `[${values.slice(0, 64).map(fmt).join(", ")}, ....]`;
  code.textContent = short;
  code.title = "click for the first 64 values";
  code.onclick = () => {
    code.textContent = code.textContent === short ? longer : short;
  };
  return code;
}

function row(label, child) {
  const div = document.createElement("div");
  div.className = "stage__row";
  const span = document.createElement("span");
  span.className = "stage__label";
  span.textContent = label;
  div.append(span, child);
  return div;
}

function showCheck(m) {
  const card = document.createElement("article");
  card.className = "card stage";
  const h = document.createElement("h3");
  h.textContent = m.op;
  const err = document.createElement("code");
  err.className = `vec ${m.error < 1e-3 ? "is-good" : "is-warn"}`;
  err.textContent = m.error.toExponential(2);
  card.append(
    h,
    row("input x", vec(m.input)),
    row("expected (f64)", vec(m.expected)),
    row("decrypted", vec(m.decrypted)),
    row("max error", err),
  );
  checks.append(card);
}

button.onclick = () => {
  button.disabled = true;
  rows.replaceChildren();
  checks.replaceChildren();
  statusLine.textContent = "loading wasm and generating keys...";
  const worker = new Worker(new URL("./timings-worker.js", import.meta.url), {
    type: "module",
  });
  const finish = (text) => {
    statusLine.textContent = text;
    button.disabled = false;
    worker.terminate();
  };
  worker.onmessage = ({ data: m }) => {
    if (m.kind === "result") {
      addRow(m.op, `${m.ms.toFixed(1)} ms`);
      statusLine.textContent = `measured ${m.op}...`;
    } else if (m.kind === "check") {
      showCheck(m);
    } else if (m.kind === "done") {
      addRow("wasm memory", `${(m.memory / 1024 / 1024).toFixed(0)} MiB`);
      finish("done");
    } else if (m.kind === "error") finish(`error: ${m.message}`);
  };
  worker.onerror = (e) => finish(`worker error: ${e.message}`);
  worker.postMessage("run");
};

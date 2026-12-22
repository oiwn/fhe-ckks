// Module worker for the timing page: loads the wasm, times each CKKS op at
// N = 4096 and checks the results, so the page stays responsive.
// Plain ES module, no build step.
//
// Messages in:  "run"
// Messages out: { kind: "result", op, ms }, { kind: "check", op, input, expected,
//               decrypted, error },
//               { kind: "done", memory }, { kind: "error", message }
import init, { Ckks } from "./pkg/fhe_ckks_web.js";

// encrypt/mul/rotate/decrypt are timed as the median of RUNS runs.
const RUNS = 5;

function median(xs) {
  const s = [...xs].sort((a, b) => a - b);
  return s[Math.floor(s.length / 2)];
}

function timeOp(op) {
  const times = [];
  for (let i = 0; i < RUNS; i++) {
    const t0 = performance.now();
    const out = op();
    times.push(performance.now() - t0);
    if (!(out instanceof Float64Array)) out.free();
  }
  return median(times);
}

function maxAbsError(got, want) {
  let err = 0;
  for (let i = 0; i < want.length; i++) {
    err = Math.max(err, Math.abs(got[i] - want[i]));
  }
  return err;
}

async function run() {
  const post = (msg) => self.postMessage(msg);
  let t0 = performance.now();
  const wasm = await init();
  post({ kind: "result", op: "init (wasm load)", ms: performance.now() - t0 });
  t0 = performance.now();
  const ckks = new Ckks(crypto.getRandomValues(new Uint8Array(32)));
  post({ kind: "result", op: "keygen", ms: performance.now() - t0 });
  const n = ckks.slots();
  const x = Array.from({ length: n }, () => Math.random() * 2 - 1);
  const ct = ckks.encrypt(x);
  post({ kind: "result", op: "encrypt", ms: timeOp(() => ckks.encrypt(x)) });
  post({ kind: "result", op: "mul + relin + rescale", ms: timeOp(() => ckks.mul(ct, ct)) });
  post({ kind: "result", op: "rotate by 1", ms: timeOp(() => ckks.rotate(ct)) });
  post({ kind: "result", op: "decrypt", ms: timeOp(() => ckks.decrypt(ct)) });
  // Correctness: decrypt each result and compare with plain f64 math.
  const check = (op, out, expected) => {
    const decrypted = ckks.decrypt(out);
    out.free();
    post({
      kind: "check",
      op,
      input: x,
      expected,
      decrypted: Array.from(decrypted),
      error: maxAbsError(decrypted, expected),
    });
  };
  check("encrypt -> decrypt", ckks.encrypt(x), x);
  check("x * x (mul + relin + rescale)", ckks.mul(ct, ct), x.map((v) => v * v));
  check("rotate by 1", ckks.rotate(ct), x.map((_, i) => x[(i + 1) % n]));
  ct.free();
  ckks.free();
  post({ kind: "done", memory: wasm.memory.buffer.byteLength });
}

self.onmessage = (e) => {
  if (e.data !== "run") return;
  run().catch((err) => self.postMessage({ kind: "error", message: String(err) }));
};

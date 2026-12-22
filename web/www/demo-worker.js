// Module worker for the std-dev demo: owns the wasm and runs one CKKS stage
// per "step" message, so the page stays responsive. Plain ES module.
//
// Messages in:  { type: "new" } (fresh random day), { type: "step" }
// Messages out: { type: "ready", stages, ms }, { type: "stage", snap, ms, memory },
//               { type: "error", message }
import init, { StdDevDemo } from "./pkg/fhe_ckks_web.js";

let loaded = null;
let demo = null;

async function handle(message) {
  if (message.type === "new") {
    const t0 = performance.now();
    loaded ??= init();
    await loaded;
    demo?.free();
    demo = new StdDevDemo(crypto.getRandomValues(new Uint8Array(32)));
    self.postMessage({
      type: "ready",
      stages: StdDevDemo.stage_count(),
      ms: performance.now() - t0,
    });
  } else if (message.type === "step") {
    const t0 = performance.now();
    const snap = demo.step();
    const memory = (await loaded).memory.buffer.byteLength;
    self.postMessage({ type: "stage", snap, ms: performance.now() - t0, memory });
  }
}

self.onmessage = (event) => {
  handle(event.data).catch((err) =>
    self.postMessage({ type: "error", message: String(err) })
  );
};

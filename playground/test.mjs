// Runs the compiler inside the finished page, as a browser would.
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";

const page = readFileSync(process.argv[2] ?? "target/playground/index.html", "utf8");
const part = (id) => page.split(`id="${id}">`)[1].split("</script>")[0];
const { instance } = await WebAssembly.instantiate(Buffer.from(part("wasm"), "base64"));
const m = instance.exports;
const ask = (request) => {
  const bytes = new TextEncoder().encode(JSON.stringify(request));
  const at = m.room(bytes.length);
  new Uint8Array(m.memory.buffer, at, bytes.length).set(bytes);
  const length = m.answer();
  return JSON.parse(new TextDecoder().decode(new Uint8Array(m.memory.buffer, m.result(), length)));
};
for (const { name, source } of JSON.parse(part("examples"))) {
  const checked = ask({ do: "check", source });
  assert.equal(checked.proved, name !== "rejected", name);
  if (!checked.proved) continue;
  const run = ask({ do: "run", source, ticks: 60, world: "worst", intuition: "random" });
  assert.ok(run.held && run.steps.length === 60, name);
}
console.log("every example works in the page");

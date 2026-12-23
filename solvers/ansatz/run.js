// The gcsbench runner for Ansatz, through its WebAssembly build.
//
//     node solvers/ansatz/run.js CASE        a session over standard input and output (SPEC.md)
//     node solvers/ansatz/run.js --version
//
// A case's module states the case with an `Assembly` (assembly.js).
import { existsSync } from "node:fs";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";
import { version } from "ansatz-wasm";
import { Assembly } from "./assembly.js";

const say = (message) => process.stdout.write(JSON.stringify(message) + "\n");

const [asked] = process.argv.slice(2);
if (asked === "--version") {
  console.log(`Ansatz, ansatz-wasm ${version()}`);
  process.exit(0);
}
const file = fileURLToPath(new URL(`cases/${asked}.js`, import.meta.url));
if (!existsSync(file)) {
  console.error(`no implementation of ${asked}`);
  process.exit(2);
}
const { default: state } = await import(pathToFileURL(file));
say({ status: "ready" });

const lines = createInterface({ input: process.stdin })[Symbol.asyncIterator]();
const hear = async () => { const { value, done } = await lines.next(); return done ? null : JSON.parse(value); };
const { start } = await hear();
let assembly;

for (let asks = await hear(); asks; asks = await hear()) {
  const began = performance.now();
  if (!assembly) state(assembly = new Assembly(start));
  const answer = assembly.answer(asks.numbers);
  say({ ...answer, seconds: (performance.now() - began) / 1000 });
}
process.exit(0);

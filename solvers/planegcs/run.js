// The gcsbench runner for PlaneGCS, FreeCAD's sketch solver, through its WebAssembly build.
//
//     node solvers/planegcs/run.js CASE        a session over standard input and output (SPEC.md)
//     node solvers/planegcs/run.js --version
//
// A case's module gives `sketch(start)`, the list of primitives PlaneGCS is handed, and, where the case
// moves, `frame(gcs, numbers)`, what is changed before each solve. The solver keeps its own state from
// one frame to the next.
import { readFileSync, existsSync } from "node:fs";
import { createInterface } from "node:readline";
import { fileURLToPath, pathToFileURL } from "node:url";
import { init_planegcs_module, GcsWrapper, SolveStatus } from "@salusoft89/planegcs";

const here = new URL(".", import.meta.url);
const say = (message) => process.stdout.write(JSON.stringify(message) + "\n");

const [asked] = process.argv.slice(2);
if (asked === "--version") {
  const { version } = JSON.parse(readFileSync(new URL("node_modules/@salusoft89/planegcs/package.json", here)));
  console.log(`PlaneGCS (FreeCAD), @salusoft89/planegcs ${version}`);
  process.exit(0);
}
const file = fileURLToPath(new URL(`cases/${asked}.js`, here));
if (!existsSync(file)) {
  console.error(`no implementation of ${asked}`);
  process.exit(2);
}
const implementation = await import(pathToFileURL(file));
const module = await init_planegcs_module();
const gcs = new GcsWrapper(new module.GcsSystem(), module);
// 100 by default, which a sketch with a redundant tangency can need more than; it costs the others nothing
gcs.set_max_iterations(2000);
say({ status: "ready" });

const lines = createInterface({ input: process.stdin })[Symbol.asyncIterator]();
const hear = async () => { const { value, done } = await lines.next(); return done ? null : JSON.parse(value); };
const { start } = await hear();
let built = false;

for (let asks = await hear(); asks; asks = await hear()) {
  const began = performance.now();
  if (!built) {
    for (const o of implementation.sketch(start)) {
      if (o.type === "param") gcs.push_sketch_param(o.name, o.value, !o.free);
      else gcs.push_primitive(o);
    }
  }
  built = true;
  implementation.frame?.(gcs, asks.numbers);
  const status = gcs.solve();
  // as FreeCAD does: a solve that fails leaves the sketch where it was
  if (status <= SolveStatus.Converged) gcs.apply_solution();
  const solved = status === SolveStatus.Success || status === SolveStatus.Converged;
  const found = implementation.diagnose?.(gcs);
  // a sketch it could not solve, and in which it finds no conflict, it has not explained
  const answer = found && (solved || found.conflict)
    ? { status: "ok", ...found }
    : solved
      ? { status: "ok", at: placed(start) }
      : { status: "unsolved", reason: `solve() returned ${Object.keys(SolveStatus).find((k) => SolveStatus[k] === status)}` };
  say({ ...answer, seconds: (performance.now() - began) / 1000 });
}
process.exit(0);

/** Where each named thing stands: a point by its id, a number by the case's own `measures`. */
function placed(names) {
  const at = {};
  for (const name of Object.keys(names)) {
    if (names[name].length === 1) at[name] = [implementation.measures[name](gcs)];
    else {
      const { x, y } = gcs.sketch_index.get_sketch_point(name);
      at[name] = [x, y];
    }
  }
  return at;
}

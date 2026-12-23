import { fixed, point, param, distance } from "../../sketch.js";

const SQUARES = [[881, 3281, 6161, 3761], [3281, 881, 3761, 6161], [6161, 3761, 881, 3281], [3761, 6161, 3281, 881]];

export const sketch = (start) => [
  param("w", 80),
  ...Object.keys(start).map((p) => (p === "A0" ? fixed : point)(p, start[p])),
  { id: "level", type: "horizontal_pp", p1_id: "A0", p2_id: "A1" },
  distance("A0", "A1", "w"),
  ...SQUARES.flatMap((row, i) => row.map((square, j) => distance(`A${i}`, `B${j}`, Math.sqrt(square)))),
];

export const frame = (gcs, { w }) => gcs.set_sketch_param("w", w);

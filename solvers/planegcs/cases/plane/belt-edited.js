import { fixed, point, line, param, arc } from "../../sketch.js";

export const sketch = (start) => [
  param("r", 6),
  ...[..."OPQ"].map((p) => fixed(p, start[p])),
  ...[..."ABCDEF"].map((p) => point(p, start[p])),
  line("A", "B"),
  line("C", "D"),
  line("E", "F"),
  ...arc(start, "P", "B", "C", "r", "AB", "CD"),
  ...arc(start, "Q", "D", "E", 6, "CD", "EF"),
  ...arc(start, "O", "F", "A", 10, "EF", "AB"),
];

export const frame = (gcs, { r }) => gcs.set_sketch_param("r", r);

import { fixed, point, param, distance } from "../../sketch.js";

export const sketch = ({ A, B, C, D, E }) => [
  param("w", 10),
  fixed("A", A),
  point("B", B),
  point("C", C),
  point("D", D),
  point("E", E),
  { id: "level", type: "horizontal_pp", p1_id: "A", p2_id: "B" },
  distance("A", "B", "w"),
  distance("A", "C", 10),
  distance("B", "C", 10),
  distance("C", "D", 10),
  distance("B", "D", 10),
  distance("D", "E", 10),
  distance("B", "E", 10),
];

export const frame = (gcs, { w }) => gcs.set_sketch_param("w", w);

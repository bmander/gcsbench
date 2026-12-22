import { fixed, point, line } from "../../sketch.js";

export const sketch = ({ A, B, C, I, r }) => [
  fixed("A", A),
  fixed("B", B),
  fixed("C", C),
  line("A", "B"),
  line("B", "C"),
  line("C", "A"),
  point("I", I),
  { id: "circle", type: "circle", c_id: "I", radius: r[0] },
  { id: "touches AB", type: "tangent_lc", l_id: "AB", c_id: "circle" },
  { id: "touches BC", type: "tangent_lc", l_id: "BC", c_id: "circle" },
  { id: "touches CA", type: "tangent_lc", l_id: "CA", c_id: "circle" },
];

export const measures = { r: (gcs) => gcs.sketch_index.get_primitive("circle").radius };

import { fixed, point } from "../../sketch.js";

const COINS = { A: 23, B: 46, C: 69 };

export const sketch = (start) => [
  point("P", start.P),
  { id: "coin", type: "circle", c_id: "P", radius: start.r[0] },
  ...Object.keys(COINS).flatMap((center) => [
    fixed(center, start[center]),
    { id: `touches ${center}`, type: "tangent_circumf", p1_id: "P", p2_id: center,
      rd1: { o_id: "coin", prop: "radius" }, rd2: COINS[center], internal: false },
  ]),
];

export const measures = { r: (gcs) => gcs.sketch_index.get_primitive("coin").radius };

import { fixed, point, line } from "../../sketch.js";

// each circle, and the two sides it touches
const CIRCLES = { P: ["AB", "CA"], Q: ["AB", "BC"], R: ["BC", "CA"] };
const radius = { P: "r1", Q: "r2", R: "r3" };

export const sketch = (start) => [
  ...["A", "B", "C"].map((p) => fixed(p, start[p])),
  line("A", "B"),
  line("B", "C"),
  line("C", "A"),
  ...Object.entries(CIRCLES).flatMap(([p, sides]) => [
    point(p, start[p]),
    { id: radius[p], type: "circle", c_id: p, radius: start[radius[p]][0] },
    ...sides.map((l_id) => ({ id: `${p} on ${l_id}`, type: "tangent_lc", l_id, c_id: radius[p] })),
  ]),
  ...["PQ", "QR", "RP"].map((id) => (
    { id, type: "tangent_circumf", p1_id: id[0], p2_id: id[1], rd1: { o_id: radius[id[0]], prop: "radius" },
      rd2: { o_id: radius[id[1]], prop: "radius" }, internal: false })),
];

export const measures = Object.fromEntries(
  ["r1", "r2", "r3"].map((r) => [r, (gcs) => gcs.sketch_index.get_primitive(r).radius]));

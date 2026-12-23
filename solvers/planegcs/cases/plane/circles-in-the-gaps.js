import { fixed, point, circle } from "../../sketch.js";

const touch = (p, q, internal = false) => ({ id: `${p} ${q}`, type: "tangent_circumf", p1_id: p, p2_id: q,
  rd1: { o_id: `${p}c`, prop: "radius" }, rd2: { o_id: `${q}c`, prop: "radius" }, internal });

export const sketch = (start) => {
  const held = { O: [[0, 0], 60], L: [[-30, 0], 30], R: [[30, 0], 30] };
  const gaps = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => `P${i}`);
  // each touches the three before it
  const row = ["O", "L", "R", ...gaps];
  return [
    ...Object.entries(held).flatMap(([p, [at, r]]) => [fixed(p, at), ...circle(`${p}c`, p, r)]),
    ...gaps.flatMap((p, i) => [point(p, start[p]), { id: `${p}c`, type: "circle", c_id: p, radius: start[`r${i}`][0] }]),
    ...gaps.flatMap((p, i) => row.slice(i, i + 3).map((q) => touch(q, p, q === "O"))),
  ];
};

export const measures = Object.fromEntries([0, 1, 2, 3, 4, 5, 6, 7].map(
  (i) => [`r${i}`, (gcs) => gcs.sketch_index.get_primitive(`P${i}c`).radius]));

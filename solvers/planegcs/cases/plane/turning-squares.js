import { fixed, point, param, distance } from "../../sketch.js";

export const sketch = (start) => {
  const square = (r, c) => {
    const [left, top, right, bottom] =
      [`A${11 * r + c}`, `B${10 * r + c + 10}`, `A${11 * r + c + 1}`, `B${10 * r + c}`];
    return [distance(left, top, 10), distance(top, right, 10), distance(right, bottom, 10),
      distance(bottom, left, 10), distance(left, right, Math.sqrt(200))];
  };
  const ten = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
  return [
    param("w", 21.7),
    ...Object.keys(start).map((p) => (p === "A0" ? fixed : point)(p, start[p])),
    { id: "level", type: "horizontal_pp", p1_id: "A0", p2_id: "A2" },
    distance("A0", "A2", "w"),
    ...ten.flatMap((r) => ten.flatMap((c) => square(r, c))),
  ];
};

export const frame = (gcs, { w }) => gcs.set_sketch_param("w", w);

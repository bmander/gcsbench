import { fixed, point, param, distance } from "../../sketch.js";

export const sketch = (start) => {
  const joints = Object.keys(start).sort((p, q) => p.slice(1) - q.slice(1));
  return [
    param("w", 10),
    ...joints.map((p, i) => (i ? point : fixed)(p, start[p])),
    { id: "level", type: "horizontal_pp", p1_id: "P0", p2_id: "P2" },
    ...joints.slice(1).map((p, i) => distance(joints[i], p, 10)),
    ...joints.slice(2).map((p, i) => distance(joints[i], p, i % 2 ? "w" : 10)),
  ];
};

export const frame = (gcs, { w }) => gcs.set_sketch_param("w", w);

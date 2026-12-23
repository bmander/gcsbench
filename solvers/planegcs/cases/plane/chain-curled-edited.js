import { fixed, point, line, param, distance } from "../../sketch.js";

export const sketch = (start) => {
  const joints = Object.keys(start).sort((p, q) => p.slice(1) - q.slice(1));
  const links = joints.slice(1).map((p, i) => line(joints[i], p));
  return [
    param("a", 0),
    ...joints.map((p, i) => (i ? point : fixed)(p, start[p])),
    ...links,
    ...links.map(({ p1_id, p2_id }) => distance(p1_id, p2_id, 10)),
    { id: "level", type: "horizontal_l", l_id: links[0].id },
    ...links.slice(1).map((l, i) => (
      { id: `turn ${i}`, type: "l2l_angle_ll", l1_id: links[i].id, l2_id: l.id, angle: "a" })),
  ];
};

export const frame = (gcs, { a }) => gcs.set_sketch_param("a", a);

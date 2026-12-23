import { fixed, point, param, distance } from "../../sketch.js";

const RODS = [["O", "A", 15], ["B", "C", 41.5], ["A", "C", 50], ["A", "D", 61.9], ["B", "D", 39.3], ["B", "E", 40.1],
  ["C", "E", 55.8], ["D", "F", 36.7], ["E", "F", 39.4], ["D", "G", 49], ["F", "G", 65.7]];

export const sketch = ({ O, B, ...joints }) => [
  param("t", 0),
  fixed("O", O),
  fixed("B", B),
  ...Object.keys(joints).map((p) => point(p, joints[p])),
  ...RODS.map(([p, q, d]) => distance(p, q, d)),
  // the direction from O to A, against the x axis
  { id: "crank", type: "p2p_angle", p1_id: "O", p2_id: "A", angle: "t" },
];

export const frame = (gcs, { t }) => gcs.set_sketch_param("t", t);

import { fixed, point, line, param, distance } from "../../sketch.js";

export const sketch = ({ A, B, C, D }) => [
  param("t", 0),
  fixed("A", A),
  fixed("D", D),
  point("B", B),
  point("C", C),
  line("A", "D"),
  line("A", "B"),
  distance("A", "B", 10),
  distance("B", "C", 35),
  distance("D", "C", 15.005),
  { id: "crank", type: "l2l_angle_ll", l1_id: "AD", l2_id: "AB", angle: "t" },
];

export const frame = (gcs, { t }) => gcs.set_sketch_param("t", t);

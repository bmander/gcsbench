import { fixed, point, line, param, distance } from "../../sketch.js";

export const sketch = ({ O, M, P, Q, E, F }) => [
  param("t", 0),
  fixed("O", O),
  fixed("M", M),
  point("P", P),
  point("Q", Q),
  point("E", E),
  point("F", F),
  line("O", "M"),
  line("M", "P"),
  distance("M", "P", 16),
  { id: "crank", type: "l2l_angle_ll", l1_id: "OM", l2_id: "MP", angle: "t" },
  distance("O", "E", 50),
  distance("O", "F", 50),
  distance("P", "E", 20),
  distance("P", "F", 20),
  distance("Q", "E", 20),
  distance("Q", "F", 20),
];

export const frame = (gcs, { t }) => gcs.set_sketch_param("t", t);

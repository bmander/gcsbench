import { fixed, point, line, param, unknown, distance } from "../../sketch.js";

// PlaneGCS has ellipses that touch, and no rolling. Where these two touch, each is the other's mirror image, so
// the way from focus to focus is straight, and each focus is as far from there as the other gear's shaft.
export const sketch = ({ F1, F2, T }) => [
  param("t", 0),
  unknown("r", T[0]),
  unknown("100 - r", 100 - T[0]),
  fixed("O1", [0, 0]),
  fixed("O2", [100, 0]),
  point("F1", F1),
  point("F2", F2),
  point("T", T),
  line("O1", "O2"),
  line("O1", "F1"),
  { id: "driven", type: "l2l_angle_ll", l1_id: "O1O2", l2_id: "O1F1", angle: "t" },
  distance("O1", "F1", 60),
  { id: "on the shafts", type: "point_on_line_ppp", p_id: "T", lp1_id: "O1", lp2_id: "O2" },
  distance("O2", "T", "100 - r"),
  distance("F1", "T", "100 - r"),
  distance("O1", "T", "r"),
  distance("F2", "T", "r"),
  { id: "straight", type: "point_on_line_ppp", p_id: "F2", lp1_id: "F1", lp2_id: "T" },
];

export const frame = (gcs, { t }) => gcs.set_sketch_param("t", t);

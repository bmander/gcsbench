import { fixed, point, line, param, unknown, distance } from "../../sketch.js";

export const sketch = ({ O, B, C }) => {
  const from = Math.atan2(-O[1], -O[0]), to = Math.atan2(B[1] - O[1], B[0] - O[0]);
  return [
    param("cx", C[0]),
    param("cy", C[1]),
    unknown("half", 35),
    fixed("start", [0, 0]),
    point("O", O),
    point("B", B),
    point("C", C),
    line("B", "C"),
    { id: "bent", type: "arc", c_id: "O", start_id: "start", end_id: "B", radius: O[1], start_angle: from, end_angle: to },
    { id: "bent rules", type: "arc_rules", a_id: "bent" },
    { id: "along the axis", type: "vertical_pp", p1_id: "start", p2_id: "O" },
    { id: "no kink", type: "angle_via_point", crv1_id: "BC", crv2_id: "bent", p_id: "B", angle: 0 },
    { id: "bent half", type: "arc_length", a_id: "bent", dist: "half" },
    distance("B", "C", "half"),
    { id: "C across", type: "coordinate_x", p_id: "C", x: "cx" },
    { id: "C up", type: "coordinate_y", p_id: "C", y: "cy" },
  ];
};

export const frame = (gcs, { cx, cy }) => {
  gcs.set_sketch_param("cx", cx);
  gcs.set_sketch_param("cy", cy);
};

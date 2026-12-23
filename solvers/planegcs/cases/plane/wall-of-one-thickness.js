import { fixed, point, line, param, unknown, distance } from "../../sketch.js";

const OUTSIDE = [[0, 0], [90, 0], [114, 32], [70, 32], [46, 64], [24, 64], [0, 40]];

export const sketch = (start) => {
  // the thickness is one number, which every inner corner is from its sides
  const inner = (q, a, b) =>
    ({ id: `${q} in from P${a}P${b}`, type: "p2l_distance", p_id: q, l_id: `P${a}P${b}`, distance: "w" });
  return [
    param("inside", 84),
    unknown("w", 4),
    param("R", 24),
    unknown("r", 20),
    ...OUTSIDE.map((p, i) => fixed(`P${i}`, p)),
    fixed("O", [24, 40]),
    ...OUTSIDE.map((_, i) => point(`Q${i}`, start[`Q${i}`])),
    ...[[0, 1], [1, 2], [2, 3], [3, 4], [4, 5], [6, 0]].map(([a, b]) => line(`P${a}`, `P${b}`)),
    line("Q4", "Q5"),
    line("Q6", "Q0"),
    ...[[0, 1], [1, 2], [2, 3], [3, 4]].flatMap(([a, b]) => [inner(`Q${a}`, a, b), inner(`Q${b}`, a, b)]),
    inner("Q4", 4, 5),
    inner("Q0", 6, 0),
    // the inner arc, as much smaller as the wall is thick
    { id: "corner", type: "arc", c_id: "O", start_id: "Q5", end_id: "Q6", radius: 20, start_angle: Math.PI / 2, end_angle: Math.PI },
    { id: "corner rules", type: "arc_rules", a_id: "corner" },
    { id: "smaller", type: "difference", param1: "w", param2: "R", difference: "r" },
    { id: "corner radius", type: "arc_radius", a_id: "corner", radius: "r" },
    { id: "corner in", type: "angle_via_point", crv1_id: "Q4Q5", crv2_id: "corner", p_id: "Q5", angle: 0 },
    { id: "corner out", type: "angle_via_point", crv1_id: "Q6Q0", crv2_id: "corner", p_id: "Q6", angle: 0 },
    distance("Q0", "Q1", "inside"),
  ];
};

export const frame = (gcs, { inside }) => gcs.set_sketch_param("inside", inside);

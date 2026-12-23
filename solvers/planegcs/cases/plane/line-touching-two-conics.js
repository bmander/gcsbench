import { point, line, held_curve, unknown } from "../../sketch.js";

const touches = (curve, p_id, at) => [
  unknown(`${p_id} place`, at),
  { id: `${p_id} on ${curve}`, type: "point_on_bspline", p_id, b_id: curve, pointparam: `${p_id} place` },
  { id: `${p_id} touches`, type: "angle_via_point_and_param", crv1_id: curve, crv2_id: "PQ", p_id,
    cparam: `${p_id} place`, angle: 0 },
];

export const sketch = ({ P, Q }) => [
  ...held_curve("parabola", [[-20, 10], [20, -30], [60, 90]], [1, 1, 1], 2),
  ...held_curve("hyperbola", [[71.6, 9.075], [30 + 16 / 2.6, 37.875], [71.6, 66.675]], [1, 2.6, 1], 2),
  point("P", P),
  point("Q", Q),
  line("P", "Q"),
  ...touches("parabola", "P", 0.5),
  ...touches("hyperbola", "Q", 0.6),
];

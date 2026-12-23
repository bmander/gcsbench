import { fixed, point, line, param, distance } from "../../sketch.js";

export const sketch = ({ C, A, B, P, Q }) => [
  param("phi", 0),
  fixed("O", [0, 0]),
  fixed("X", [90, 0]),
  fixed("Y", [0, 90]),
  line("O", "X"),
  line("O", "Y"),
  ...Object.entries({ C, A, B, P, Q }).map(([name, at]) => point(name, at)),
  point("F", [C[0] + 40, C[1]]),
  { id: "rim", type: "ellipse", c_id: "C", focus1_id: "F", radmin: 30 },
  distance("C", "F", 40),
  distance("C", "A", 50),
  distance("C", "B", 30),
  { id: "turned", type: "p2p_angle", p1_id: "C", p2_id: "A", angle: "phi" },
  { id: "focus", type: "p2p_angle", p1_id: "C", p2_id: "F", angle: "phi" },
  { id: "square", type: "p2p_angle_incr_angle", p1_id: "C", p2_id: "B", angle: "phi", incrAngle: Math.PI / 2 },
  { id: "B on rim", type: "point_on_ellipse", p_id: "B", e_id: "rim" },
  ...[["P", "OX"], ["Q", "OY"]].flatMap(([p_id, l_id]) => [
    { id: `${p_id} on line`, type: "point_on_line_pl", p_id, l_id },
    { id: `${p_id} on rim`, type: "point_on_ellipse", p_id, e_id: "rim" },
    { id: `${p_id} touches`, type: "angle_via_point", crv1_id: l_id, crv2_id: "rim", p_id, angle: p_id === "P" ? 0 : Math.PI },
  ]),
];

export const frame = (gcs, { phi }) => gcs.set_sketch_param("phi", phi);

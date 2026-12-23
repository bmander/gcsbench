import { fixed, point, param, distance } from "../../sketch.js";

export const sketch = ({ O, U, V, T }) => [
  param("px", T[0]),
  param("py", T[1]),
  fixed("O", O),
  point("U", U),
  point("V", V),
  point("T", T),
  { id: "slot x", type: "horizontal_pp", p1_id: "O", p2_id: "U" },
  { id: "slot y", type: "vertical_pp", p1_id: "O", p2_id: "V" },
  distance("U", "V", 20),
  { id: "bar", type: "point_on_line_ppp", p_id: "T", lp1_id: "U", lp2_id: "V" },
  distance("U", "T", 15),
  { id: "drag x", type: "coordinate_x", p_id: "T", x: "px", temporary: true },
  { id: "drag y", type: "coordinate_y", p_id: "T", y: "py", temporary: true },
];

export const frame = (gcs, { px, py }) => {
  gcs.set_sketch_param("px", px);
  gcs.set_sketch_param("py", py);
};

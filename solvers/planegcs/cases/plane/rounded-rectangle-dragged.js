import { fixed, point, line, param, arc } from "../../sketch.js";

export const sketch = (start) => [
  param("px", start.M[0]),
  param("py", start.M[1]),
  fixed("K", start.K),
  ...[..."LMNABCDEFGH"].map((p) => point(p, start[p])),
  line("A", "B"),
  line("C", "D"),
  line("E", "F"),
  line("G", "H"),
  { id: "bottom", type: "horizontal_l", l_id: "AB" },
  { id: "right", type: "vertical_l", l_id: "CD" },
  { id: "top", type: "horizontal_l", l_id: "EF" },
  { id: "left", type: "vertical_l", l_id: "GH" },
  ...arc(start, "L", "B", "C", 5, "AB", "CD"),
  ...arc(start, "M", "D", "E", 5, "CD", "EF"),
  ...arc(start, "N", "F", "G", 5, "EF", "GH"),
  ...arc(start, "K", "H", "A", 5, "GH", "AB"),
  { id: "drag x", type: "coordinate_x", p_id: "M", x: "px", temporary: true },
  { id: "drag y", type: "coordinate_y", p_id: "M", y: "py", temporary: true },
];

export const frame = (gcs, { px, py }) => {
  gcs.set_sketch_param("px", px);
  gcs.set_sketch_param("py", py);
};

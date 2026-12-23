import { fixed, point, line, param, distance } from "../../sketch.js";

export const sketch = (start) => [
  param("px", start.A[0]),
  param("py", start.A[1]),
  fixed("O", [0, 0]),
  ...[..."AMCBD"].map((p) => point(p, start[p])),
  line("O", "M"),
  distance("O", "M", 40),
  distance("M", "A", 30),
  distance("O", "C", 32),
  distance("A", "C", 28),
  { id: "tips", type: "p2p_symmetric_ppl", p1_id: "A", p2_id: "B", l_id: "OM" },
  { id: "corners", type: "p2p_symmetric_ppl", p1_id: "C", p2_id: "D", l_id: "OM" },
  { id: "drag x", type: "coordinate_x", p_id: "A", x: "px", temporary: true },
  { id: "drag y", type: "coordinate_y", p_id: "A", y: "py", temporary: true },
];

export const frame = (gcs, { px, py }) => {
  gcs.set_sketch_param("px", px);
  gcs.set_sketch_param("py", py);
};

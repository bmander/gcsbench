import { fixed, point, param, distance } from "../../sketch.js";

// a temporary constraint is PlaneGCS's drag: met as far as the others let it be
export const sketch = ({ O, E, T }) => [
  param("px", T[0]),
  param("py", T[1]),
  fixed("O", O),
  point("E", E),
  point("T", T),
  distance("O", "E", 30),
  distance("E", "T", 20),
  { id: "drag x", type: "coordinate_x", p_id: "T", x: "px", temporary: true },
  { id: "drag y", type: "coordinate_y", p_id: "T", y: "py", temporary: true },
];

export const frame = (gcs, { px, py }) => {
  gcs.set_sketch_param("px", px);
  gcs.set_sketch_param("py", py);
};

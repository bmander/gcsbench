import { fixed, point, param, unknown, distance } from "../../sketch.js";

// a circular pattern of six: each tip is as far from the one before it as from the center
export const sketch = (start) => {
  const six = [0, 1, 2, 3, 4, 5];
  return [
    param("px", start.T0[0]),
    param("py", start.T0[1]),
    unknown("reach", start.T0[0]),
    fixed("O", [0, 0]),
    ...Object.keys(start).map((p) => point(p, start[p])),
    ...six.map((i) => distance("O", `T${i}`, "reach")),
    ...six.slice(1).map((i) => distance(`T${i - 1}`, `T${i}`, "reach")),
    ...six.map((i) => distance(`N${i}`, `T${i}`, 18)),
    ...six.map((i) => distance(`N${i}`, `T${(i + 1) % 6}`, 30)),
    { id: "drag x", type: "coordinate_x", p_id: "T0", x: "px", temporary: true },
    { id: "drag y", type: "coordinate_y", p_id: "T0", y: "py", temporary: true },
  ];
};

export const frame = (gcs, { px, py }) => {
  gcs.set_sketch_param("px", px);
  gcs.set_sketch_param("py", py);
};

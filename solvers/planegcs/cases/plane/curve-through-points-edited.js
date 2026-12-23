import { fixed, point, param } from "../../sketch.js";

export const sketch = (start) => {
  const poles = ["P0", "P1", "P2", "P3", "P4", "P5", "P6"];
  const through = (id, p_id, pointparam) => ({ id, type: "point_on_bspline", p_id, b_id: "road", pointparam });
  return [
    param("qx", 60),
    param("qy", 18),
    ...poles.map((p, i) => (i > 1 && i < 5 ? point : fixed)(p, start[p])),
    { id: "road", type: "bspline", pole_ids: poles, weights: poles.map(() => 1), degree: 3, periodic: false,
      knots: [0, 1, 2, 3, 4], mult: [4, 1, 1, 1, 4] },
    fixed("G", [26, 33]),
    point("Q", start.Q),
    fixed("H", [94, 27]),
    { id: "Q across", type: "coordinate_x", p_id: "Q", x: "qx" },
    { id: "Q up", type: "coordinate_y", p_id: "Q", y: "qy" },
    through("first", "G", 1),
    through("second", "Q", 2),
    through("third", "H", 3),
  ];
};

export const frame = (gcs, { qx, qy }) => {
  gcs.set_sketch_param("qx", qx);
  gcs.set_sketch_param("qy", qy);
};

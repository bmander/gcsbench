import { fixed, point, line, param } from "../../sketch.js";

// no scalable set: each other point is the corner of a triangle on AB, held by its angles at A and at B
const SHAPE = { C: [3, 4], D: [-1, 3], E: [2, 2] };
const triangle = ([p, [x, y]]) => [
  { id: `${p} from A`, type: "l2l_angle_pppp", l1p1_id: "A", l1p2_id: "B", l2p1_id: "A", l2p2_id: p,
    angle: Math.atan2(y, x) - Math.atan2(1, 4) },
  { id: `${p} from B`, type: "l2l_angle_pppp", l1p1_id: "A", l1p2_id: "B", l2p1_id: "B", l2p2_id: p,
    angle: Math.atan2(y - 1, x - 4) - Math.atan2(1, 4) },
];

export const sketch = (start) => [
  param("d", 80),
  ...[..."ABCDE"].map((p) => point(p, start[p])),
  fixed("left", [0, 90]),
  fixed("right", [100, 70]),
  line("left", "right"),
  ...Object.entries(SHAPE).flatMap(triangle),
  { id: "floor", type: "coordinate_y", p_id: "A", y: 0 },
  { id: "right wall", type: "coordinate_x", p_id: "B", x: "d" },
  { id: "ceiling", type: "point_on_line_pl", p_id: "C", l_id: "leftright" },
  { id: "left wall", type: "coordinate_x", p_id: "D", x: 0 },
];

export const frame = (gcs, { d }) => gcs.set_sketch_param("d", d);

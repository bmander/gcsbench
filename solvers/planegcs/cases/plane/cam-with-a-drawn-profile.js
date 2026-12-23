import { fixed, point, line, param, circle, held_curve, touch } from "../../sketch.js";

export const sketch = ({ T, F }) => [
  param("theta", 0),
  ...held_curve("cam",
    [[40, 0], [40, 16], [24, 36], [-10, 38], [-34, 14], [-28, -20], [4, -36], [40, -16], [40, 0]],
    [1, 1, 1, 1.5, 1, 1, 0.5, 1, 1], 3, [0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 6, 6, 6]),
  fixed("O", [0, 0]),
  point("F", F),
  point("T", T),
  line("O", "F"),
  { id: "arm", type: "p2p_angle", p1_id: "O", p2_id: "F", angle: "theta" },
  ...circle("roller", "F", 8),
  ...touch("cam", "roller", "T", 0, Math.PI),
];

export const frame = (gcs, { theta }) => gcs.set_sketch_param("theta", theta);

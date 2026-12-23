import { fixed, point, diagnosis } from "../../sketch.js";

const ON = ["CAB", "FDE", "XAE", "XDB", "YAF", "YDC", "ZBF", "ZEC", "ZXY"];

export const sketch = ({ A, B, ...free }) => [
  fixed("A", A),
  fixed("B", B),
  ...Object.keys(free).map((p) => point(p, free[p])),
  ...ON.map((id) => ({ id, type: "point_on_line_ppp", p_id: id[0], lp1_id: id[1], lp2_id: id[2] })),
];

export const diagnose = diagnosis;

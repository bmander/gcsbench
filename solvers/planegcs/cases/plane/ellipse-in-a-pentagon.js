import { fixed, point, line, distance, unknown } from "../../sketch.js";

const CORNERS = [[4, -37], [52, -1], [70, 50], [-20, 45], [-50, -40]];
const around = [0, 1, 2, 3, 4];

export const sketch = ({ C, A, B }) => [
  ...CORNERS.map((at, i) => fixed(`V${i}`, at)),
  ...around.map((i) => line(`V${i}`, `V${(i + 1) % 5}`)),
  point("C", C),
  point("A", A),
  point("B", B),
  // begun where the start's axes put it
  point("F", [42.5, 8.3]),
  { id: "rim", type: "ellipse", c_id: "C", focus1_id: "F", radmin: 25.5 },
  ...around.map((i) => ({ id: `side ${i}`, type: "tangent_le", l_id: `V${i}V${(i + 1) % 5}`, e_id: "rim" })),
  // the ends of its axes: A on the line through the foci, and B as far from a focus as A is from the center
  line("C", "A"),
  line("C", "B"),
  { id: "F on CA", type: "point_on_line_pl", p_id: "F", l_id: "CA" },
  { id: "A on rim", type: "point_on_ellipse", p_id: "A", e_id: "rim" },
  { id: "square", type: "perpendicular_ll", l1_id: "CA", l2_id: "CB" },
  { id: "B on rim", type: "point_on_ellipse", p_id: "B", e_id: "rim" },
];

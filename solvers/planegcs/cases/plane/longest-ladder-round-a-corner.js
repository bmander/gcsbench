import { fixed, point, line } from "../../sketch.js";

// As the ladder slides it turns about the point straight in from both its ends; it is shortest where the way there from
// the corner is square to it.
export const sketch = ({ A, B }) => [
  fixed("O", [0, 0]),
  fixed("K", [27, 64]),
  point("A", A),
  point("B", B),
  point("center", [A[0], B[1]]),
  { id: "floor", type: "horizontal_pp", p1_id: "O", p2_id: "A" },
  { id: "wall", type: "vertical_pp", p1_id: "O", p2_id: "B" },
  line("A", "B"),
  { id: "past", type: "point_on_line_pl", p_id: "K", l_id: "AB" },
  { id: "over A", type: "vertical_pp", p1_id: "A", p2_id: "center" },
  { id: "from B", type: "horizontal_pp", p1_id: "B", p2_id: "center" },
  line("K", "center"),
  { id: "square", type: "perpendicular_ll", l1_id: "Kcenter", l2_id: "AB" },
];

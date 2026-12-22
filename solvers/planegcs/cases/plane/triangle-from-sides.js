import { fixed, point, distance } from "../../sketch.js";

export const sketch = ({ A, B, C }) => [
  fixed("A", A),
  point("B", B),
  point("C", C),
  { id: "level", type: "horizontal_pp", p1_id: "A", p2_id: "B" },
  distance("A", "B", 14),
  distance("A", "C", 13),
  distance("B", "C", 15),
];

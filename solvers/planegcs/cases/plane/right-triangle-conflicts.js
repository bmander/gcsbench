import { fixed, point, distance, diagnosis } from "../../sketch.js";

export const sketch = ({ A, B, C }) => [
  fixed("A", A),
  point("B", B),
  point("C", C),
  { id: "level", type: "horizontal_pp", p1_id: "A", p2_id: "B" },
  distance("A", "B", 3),
  distance("B", "C", 4),
  distance("A", "C", 6),
  { id: "square", type: "perpendicular_pppp", l1p1_id: "A", l1p2_id: "B", l2p1_id: "B", l2p2_id: "C" },
];

export const diagnose = diagnosis;

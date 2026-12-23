import { fixed, point, distance, diagnosis } from "../../sketch.js";

export const sketch = ({ A, B, C, D }) => [
  fixed("A", A),
  point("B", B),
  point("C", C),
  point("D", D),
  { id: "level", type: "horizontal_pp", p1_id: "A", p2_id: "B" },
  distance("A", "B", 10),
  distance("B", "C", 10),
  distance("C", "D", 10),
  distance("D", "A", 10),
  distance("A", "C", 14.14),
  distance("B", "D", 14.14),
];

export const diagnose = diagnosis;

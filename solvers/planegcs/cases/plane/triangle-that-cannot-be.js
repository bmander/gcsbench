import { fixed, point, distance, diagnosis } from "../../sketch.js";

export const sketch = ({ A, B, C }) => [
  fixed("A", A),
  point("B", B),
  point("C", C),
  { id: "level", type: "horizontal_pp", p1_id: "A", p2_id: "B" },
  distance("A", "B", 100),
  distance("B", "C", 59),
  distance("C", "A", 40),
];

export const diagnose = diagnosis;

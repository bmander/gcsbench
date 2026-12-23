import { fixed, point, distance, diagnosis } from "../../sketch.js";

export const sketch = ({ A, B, C }) => [
  fixed("A", A),
  fixed("B", B),
  point("C", C),
  distance("A", "C", 6),
  distance("C", "B", 4),
];

export const diagnose = diagnosis;

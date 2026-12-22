import { fixed, point, distance, diagnosis } from "../../sketch.js";

export const sketch = ({ A, B, C, D }) => [
  fixed("A", A),
  fixed("D", D),
  point("B", B),
  point("C", C),
  distance("A", "B", 10),
  distance("B", "C", 35),
  distance("D", "C", 25),
];

export const diagnose = diagnosis;

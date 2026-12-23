import { point, circle, held_curve, touch } from "../../sketch.js";

export const sketch = ({ O, P, Q }) => [
  ...held_curve("low", [[0, 0], [26, 35], [55, 47], [81, 13]], [1, 3, 3, 1]),
  ...held_curve("high", [[-4.2, 25.35], [23.8, 72.35], [56.8, 61.35], [88.8, 2.35]], [1, 3, 3, 1]),
  point("O", O),
  point("P", P),
  point("Q", Q),
  ...circle("coin", "O", 12.5),
  ...touch("low", "coin", "P", 0.6, 0),
  ...touch("high", "coin", "Q", 0.6, Math.PI),
];

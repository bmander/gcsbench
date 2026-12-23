import { fixed, point, distance, param, unknown } from "../../sketch.js";

// an equation between lengths is a chain of sums of two numbers at a time
const difference = (param2, param1, difference) =>
  ({ id: `${param2}-${param1}=${difference}`, type: "difference", param1, param2, difference });

export const sketch = ({ A, B, C }) => [
  fixed("A", A),
  point("B", B),
  point("C", C),
  param("perimeter", 84),
  unknown("a", 22.8),
  unknown("b", 23.9),
  unknown("c", 24),
  unknown("a + c", 46.8),
  unknown("2b", 47.8),
  unknown("height", 20),
  { id: "level", type: "horizontal_pp", p1_id: "A", p2_id: "B" },
  distance("B", "C", "a"),
  distance("C", "A", "b"),
  distance("A", "B", "c"),
  difference("a + c", "c", "a"),
  difference("perimeter", "a + c", "b"),
  difference("2b", "b", "b"), // this build of its `proportional` takes no notice of the ratio
  difference("2b", "a", 22),
  difference("c", "height", 4),
  { id: "up", type: "coordinate_y", p_id: "C", y: "height" },
];

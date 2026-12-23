import { GROUND, O, Y } from "../../assembly.js";

export default function (s) {
  const top = s.part("top"), end = [15, 0, 0];
  for (const [lower, upper, foot, way] of [["lower1", "upper1", [10, 0, 0], Y], ["lower2", "upper2", [0, 10, 0], [-1, 0, 0]]]) {
    const [low, up] = [s.part(lower), s.part(upper)];
    s.hinge(GROUND, foot, way, low, O, Y);
    s.hinge(low, end, Y, up, O, Y);
    s.hinge(up, end, Y, top, foot, way);
  }
  s.pointer(top, O);
}

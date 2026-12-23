import { GROUND, O, X, Y, Z } from "../../assembly.js";

export default function (s) {
  const [turret, upper, fore, roll, pitch, tool] = ["turret", "upper", "fore", "roll", "pitch", "tool"].map((n) => s.part(n));
  s.hinge(GROUND, O, Z, turret, O, Z);
  s.hinge(turret, [0, 0, 40], Y, upper, O, Y);
  s.hinge(upper, [50, 0, 0], Y, fore, O, Y);
  s.hinge(fore, [50, 0, 0], X, roll, O, X);
  s.hinge(roll, O, Y, pitch, O, Y);
  s.hinge(pitch, O, X, tool, O, X);
  // the tool goes along a line, and does not turn
  const line = s.slide(GROUND, [80, 0, 44], Y, tool, O, Y, [0.8, 0, -0.6], X);
  s.drive(line, (n) => n.py);
}

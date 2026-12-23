import { GROUND, O, X, Y, Z } from "../../assembly.js";

export default function (s) {
  const fork = s.part("fork"), tube = s.part("tube");
  s.hinge(GROUND, O, Z, fork, O, Z);
  s.hinge(fork, [0, 0, 10], Y, tube, O, Y);
  for (const [way, u] of [[X, "ux"], [Y, "uy"], [Z, "uz"]]) {
    s.give(s.angle(GROUND, way, tube, X, 0), (n) => Math.acos(n[u]));
  }
}

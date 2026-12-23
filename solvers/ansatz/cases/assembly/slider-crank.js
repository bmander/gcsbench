import { GROUND, O, X, Y, Z } from "../../assembly.js";

export default function (s) {
  const [crank, rod, piston] = ["crank", "rod", "piston"].map((name) => s.part(name));
  s.drive(s.hinge(GROUND, O, Z, crank, O, Z, X, X), (n) => n.t);
  s.hinge(crank, [10, 0, 0], Z, rod, O, Z);
  s.hinge(rod, [30, 0, 0], Z, piston, O, Z);
  s.slide(GROUND, O, X, piston, O, X, Y, Y);
}

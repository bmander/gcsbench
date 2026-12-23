import { O, X } from "../../assembly.js";

export default function (s) {
  // the fifth line is the x axis of a part
  const across = s.between("P", "Q");
  for (const [name, from, to] of [["P", "A", "B"], ["Q", "C", "D"], ["R", "E", "F"], ["S", "G", "H"]]) {
    s.fixed(from);
    s.fixed(to);
    const crossing = s.along(from, to, s.point(name));
    const carriage = s.between(name, "Q", "P");
    s.sleeve(across, O, X, carriage, O, X);
    s.ball(carriage, O, crossing, O);
  }
}

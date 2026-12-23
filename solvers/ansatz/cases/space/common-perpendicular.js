import { GROUND, O, X } from "../../assembly.js";

export default function (s) {
  for (const name of ["A", "B", "C", "D"]) s.fixed(name);
  const p = s.along("A", "B", s.point("P")), q = s.along("C", "D", s.point("Q"));
  // the line PQ is the x axis of a part, and Q's place on it a carriage's
  const line = s.between("P", "Q"), carriage = s.between("P", "Q");
  s.ball(line, O, p, O);
  s.sleeve(line, O, X, carriage, O, X);
  s.ball(carriage, O, q, O);
  for (const [from, to] of [["A", "B"], ["C", "D"]]) s.angle(GROUND, s.way(from, to), line, X, Math.PI / 2);
}

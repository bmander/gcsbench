import { O } from "../../assembly.js";

export default function (s) {
  for (const name of ["A", "B", "C", "D"]) s.fixed(name);
  const p = s.along("A", "B", s.point("P")), q = s.along("C", "D", s.point("Q"));
  s.apart(p, q, 25);
  s.pointer(p, O);
}

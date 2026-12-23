import { GROUND, O, X, Y } from "../../assembly.js";

export default function (s) {
  const a = s.fixed("A"), [b, c, p] = ["B", "C", "P"].map((name) => s.point(name));
  // B slides along the x axis, C over the level plane
  s.slide(GROUND, O, X, b, O, X, Y, Y);
  const across = s.body([s.start.C[0], 0, 0]);
  s.slide(GROUND, O, X, across, O, X, Y, Y);
  s.slide(across, O, Y, c, O, Y, X, X);
  for (const [from, to, length] of [[a, b, 8], [a, c, 6], [b, c, 10], [a, p, 7], [b, p, 9], [c, p, 7]]) s.apart(from, to, length);
}

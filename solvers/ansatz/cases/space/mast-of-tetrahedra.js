import { O, X, Y } from "../../assembly.js";

export default function (s) {
  mast(s, 20);
}

/** Tetrahedra face to face, the first at a corner of the axes. */
export function mast(s, count) {
  const p = Array.from({ length: count + 3 }, (_, i) => i ? s.point(`P${i}`) : s.fixed("P0"));
  // the second slides along the x axis, the third over the level plane
  const [x, y, z] = s.start.P0, [x2, y2] = s.start.P2;
  s.slide(p[0], O, X, p[1], O, X, Y, Y);
  const across = s.body([x2, y, z]);
  s.slide(p[0], O, X, across, O, X, Y, Y);
  s.slide(across, O, Y, p[2], O, Y, X, X);
  for (let i = 0; i < count + 2; i++) {
    s.apart(p[i], p[i + 1], 10);
    if (i <= count) s.apart(p[i], p[i + 2], 10);
    if (i < count) s.give(s.apart(p[i], p[i + 3], 0), (n) => n.w);
  }
}
